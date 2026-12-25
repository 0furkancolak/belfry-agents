//! An invented home folder and a stand-in agent process.

use std::fs;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command};

use tempfile::TempDir;

pub const SECRET_MESSAGE: &str = "invented-secret-message";

pub struct Home {
    folder: TempDir,
}

impl Home {
    pub fn new() -> Self {
        let home = Self { folder: tempfile::tempdir().unwrap() };
        fs::create_dir(home.work_folder()).unwrap();
        home
    }

    /// Canonical, because the operating system reports it that way (macOS links its temporary folder).
    pub fn work_folder(&self) -> PathBuf {
        self.folder.path().canonicalize().unwrap().join("work")
    }

    pub fn write(&self, relative_path: &str, content: &str) {
        let path = self.folder.path().join(relative_path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    pub fn monitor(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_belfry-agents"));
        command
            .env("CLAUDE_CONFIG_DIR", self.folder.path().join("claude"))
            .env("CODEX_HOME", self.folder.path().join("codex"))
            .env("XDG_CONFIG_HOME", self.folder.path().join("config"));
        command
    }
}

/// `sleep` that calls itself like an agent. Dropping it stops the process.
pub struct FakeAgent(Child);

impl FakeAgent {
    pub fn start(name: &str, home: &Home) -> Self {
        let child =
            Command::new("sleep").arg0(name).arg("60").current_dir(home.work_folder()).spawn().unwrap();
        Self(child)
    }

    pub fn pid(&self) -> u32 {
        self.0.id()
    }
}

impl Drop for FakeAgent {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
