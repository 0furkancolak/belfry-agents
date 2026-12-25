//! Reads the operating system's process list. `sysinfo` covers both Linux and macOS.

use std::ffi::OsStr;
use std::io;
use std::time::Duration;

use sysinfo::{Process, ProcessRefreshKind, ProcessStatus, ProcessesToUpdate, System, UpdateKind};

use crate::agents::{CommandLine, ProcessInfo, identify};

/// CPU usage is a difference between two readings, so they need some distance.
pub const CPU_SAMPLE_TIME: Duration = Duration::from_millis(500);

pub struct ProcessSampler {
    system: System,
}

impl ProcessSampler {
    /// Takes the first reading. CPU usage is meaningful from the next one on.
    pub fn new() -> io::Result<Self> {
        let system = System::new().map_err(io::Error::other)?;
        let mut sampler = Self { system };
        sampler.system.refresh_memory();
        sampler.refresh();
        Ok(sampler)
    }

    pub fn physical_memory(&self) -> u64 {
        self.system.total_memory()
    }

    pub fn sample(&mut self) -> Vec<ProcessInfo> {
        self.refresh();
        self.system.processes().values().filter(|process| is_live_process(process)).map(describe).collect()
    }

    fn refresh(&mut self) {
        let wanted = ProcessRefreshKind::nothing()
            .with_memory()
            .with_cpu()
            .with_cwd(UpdateKind::Always)
            .with_cmd(UpdateKind::Always)
            .with_exe(UpdateKind::OnlyIfNotSet)
            .without_tasks();
        self.system.refresh_processes_specifics(ProcessesToUpdate::All, true, wanted);
    }
}

fn is_live_process(process: &Process) -> bool {
    process.thread_kind().is_none() && process.status() != ProcessStatus::Zombie
}

/// The command line can hold a prompt, so it is only used to identify the program and never kept.
fn describe(process: &Process) -> ProcessInfo {
    let arguments: Vec<&OsStr> = process.cmd().iter().map(AsRef::as_ref).collect();
    let command = CommandLine { name: process.name(), executable: process.exe(), arguments: &arguments };
    ProcessInfo {
        pid: process.pid().as_u32(),
        parent: process.parent().map(|parent| parent.as_u32()),
        program: identify(&command),
        folder: process.cwd().map(Into::into),
        memory_bytes: process.memory(),
        cpu_percent: process.cpu_usage(),
        started_at: Duration::from_secs(process.start_time()),
        running_time: Duration::from_secs(process.run_time()),
    }
}
