//! Tells whether two open files are the same one, even when the path was given to another file.

use std::fs::File;
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileIdentity {
    volume: u64,
    number: u64,
}

impl FileIdentity {
    #[cfg(unix)]
    pub fn of(file: &File) -> io::Result<Self> {
        use std::os::unix::fs::MetadataExt;

        let metadata = file.metadata()?;
        Ok(Self { volume: metadata.dev(), number: metadata.ino() })
    }

    #[cfg(windows)]
    pub fn of(file: &File) -> io::Result<Self> {
        let information = winapi_util::file::information(file)?;
        Ok(Self { volume: information.volume_serial_number(), number: information.file_index() })
    }
}
