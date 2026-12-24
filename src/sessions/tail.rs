//! Reads only the lines that were added to a growing file since the last read.

#[cfg(test)]
mod tests;

use std::fs::{File, Metadata};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom};
use std::ops::ControlFlow;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// Longer lines are skipped so that one line cannot fill the memory. The lines that matter are short.
pub const MAX_LINE_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FileIdentity {
    device: u64,
    inode: u64,
}

impl FileIdentity {
    fn of(metadata: &Metadata) -> Self {
        Self { device: metadata.dev(), inode: metadata.ino() }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LineState {
    AtStart,
    /// Inside a line that is over the limit; everything up to its end is ignored.
    InsideOversized,
}

#[derive(Debug)]
pub struct Tail {
    identity: Option<FileIdentity>,
    offset: u64,
    line_state: LineState,
}

impl Tail {
    pub fn new() -> Self {
        Self { identity: None, offset: 0, line_state: LineState::AtStart }
    }

    /// True when the known position is meaningless because the file was cut short or swapped.
    pub fn is_outdated(&self, metadata: &Metadata) -> bool {
        let is_other_file = self.identity.is_some_and(|known| known != FileIdentity::of(metadata));
        is_other_file || metadata.len() < self.offset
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
        mut on_line: impl FnMut(&[u8]) -> ControlFlow<()>,
    ) -> io::Result<()> {
        let metadata = file.metadata()?;
        self.identity = Some(FileIdentity::of(&metadata));
        file.seek(SeekFrom::Start(self.offset))?;
        let mut reader = BufReader::new(file.take(metadata.len().saturating_sub(self.offset)));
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
