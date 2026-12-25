//! Reads only the lines that were added to a growing file since the last read.

#[cfg(test)]
mod tests;

use std::fs::File;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom};
use std::ops::ControlFlow;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::time::SystemTime;

/// Longer lines are skipped so that one line cannot fill the memory. The lines that matter are short.
pub const MAX_LINE_BYTES: u64 = 16 * 1024 * 1024;

/// How much is compared at the start of the file and before the known position.
const FINGERPRINT_BYTES: u64 = 4096;

/// The state of the file at the last read, to tell appended lines from rewritten content.
#[derive(Debug, Clone, Copy)]
struct LastRead {
    device: u64,
    inode: u64,
    length: u64,
    modified: SystemTime,
    /// Hash instead of the bytes themselves, because they can be message text.
    fingerprint: u64,
}

impl LastRead {
    fn still_applies(&self, file: &mut File, offset: u64) -> io::Result<bool> {
        let metadata = file.metadata()?;
        let is_same_file = (self.device, self.inode) == (metadata.dev(), metadata.ino());
        let is_shorter = metadata.len() < self.length;
        let changed_without_growing = metadata.len() == self.length && metadata.modified()? != self.modified;
        if !is_same_file || is_shorter || changed_without_growing {
            return Ok(false);
        }
        Ok(fingerprint(file, offset)? == self.fingerprint)
    }
}

fn fingerprint(file: &mut File, offset: u64) -> io::Result<u64> {
    let mut hasher = DefaultHasher::new();
    let length = offset.min(FINGERPRINT_BYTES);
    for start in [0, offset - length] {
        let mut bytes = Vec::new();
        file.seek(SeekFrom::Start(start))?;
        file.by_ref().take(length).read_to_end(&mut bytes)?;
        bytes.hash(&mut hasher);
    }
    Ok(hasher.finish())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LineState {
    AtStart,
    /// Inside a line that is over the limit; everything up to its end is ignored.
    InsideOversized,
}

#[derive(Debug)]
pub struct Tail {
    last_read: Option<LastRead>,
    offset: u64,
    line_state: LineState,
}

impl Tail {
    pub fn new() -> Self {
        Self { last_read: None, offset: 0, line_state: LineState::AtStart }
    }

    /// True when the known position is meaningless because the file was cut short, swapped or rewritten.
    pub fn is_outdated(&self, file: &mut File) -> io::Result<bool> {
        match &self.last_read {
            Some(last_read) => Ok(!last_read.still_applies(file, self.offset)?),
            None => Ok(false),
        }
    }

    /// Passes on complete new lines until `on_line` breaks. An unfinished last line stays for next time.
    pub fn read_new_lines(
        &mut self,
        file: &mut File,
        on_line: impl FnMut(&[u8]) -> ControlFlow<()>,
    ) -> io::Result<()> {
        self.read_with_limit(file, MAX_LINE_BYTES, on_line)
    }

    fn read_with_limit(
        &mut self,
        file: &mut File,
        max_line_bytes: u64,
        on_line: impl FnMut(&[u8]) -> ControlFlow<()>,
    ) -> io::Result<()> {
        let metadata = file.metadata()?;
        file.seek(SeekFrom::Start(self.offset))?;
        let added = file.by_ref().take(metadata.len().saturating_sub(self.offset));
        self.read_lines(BufReader::new(added), max_line_bytes, on_line)?;
        self.last_read = Some(LastRead {
            device: metadata.dev(),
            inode: metadata.ino(),
            length: metadata.len(),
            modified: metadata.modified()?,
            fingerprint: fingerprint(file, self.offset)?,
        });
        Ok(())
    }

    fn read_lines(
        &mut self,
        mut reader: impl BufRead,
        max_line_bytes: u64,
        mut on_line: impl FnMut(&[u8]) -> ControlFlow<()>,
    ) -> io::Result<()> {
        let mut line = Vec::new();
        loop {
            line.clear();
            let length = reader.by_ref().take(max_line_bytes).read_until(b'\n', &mut line)? as u64;
            let is_complete = line.ends_with(b"\n");
            let is_oversized = self.line_state == LineState::InsideOversized;
            if !is_complete && !is_oversized && length < max_line_bytes {
                return Ok(());
            }
            self.offset += length;
            if !is_complete {
                self.line_state = LineState::InsideOversized;
                if length < max_line_bytes {
                    return Ok(());
                }
                continue;
            }
            self.line_state = LineState::AtStart;
            if !is_oversized && on_line(&line).is_break() {
                return Ok(());
            }
        }
    }
}

/// Session files are regular files. Opening anything else, such as a pipe, could block forever.
pub fn open_regular(path: &Path) -> io::Result<File> {
    if !path.metadata()?.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "not a regular file"));
    }
    File::open(path)
}
