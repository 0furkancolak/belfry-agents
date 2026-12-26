//! Reads the operating system's process list. `sysinfo` covers Linux, macOS and Windows.

#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::ffi::OsStr;
use std::io;
use std::time::Duration;

use sysinfo::{Pid, Process, ProcessRefreshKind, ProcessStatus, ProcessesToUpdate, System, UpdateKind};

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
        let earlier_cpu_times = self.cpu_times();
        self.refresh();
        let live = self.system.processes().values().filter(|process| is_live_process(process));
        live.map(|process| describe(process, earlier_cpu_times.get(&process.pid()).copied())).collect()
    }

    fn cpu_times(&self) -> HashMap<Pid, u64> {
        let processes = self.system.processes().iter();
        processes.map(|(pid, process)| (*pid, process.accumulated_cpu_time())).collect()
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

/// On macOS, `sysinfo` repeats the last value for a process that used no CPU since the last reading.
fn cpu_percent(process: &Process, earlier_cpu_time: Option<u64>) -> f32 {
    if earlier_cpu_time == Some(process.accumulated_cpu_time()) { 0.0 } else { process.cpu_usage() }
}

/// The command line can hold a prompt, so it is only used to identify the program and never kept.
fn describe(process: &Process, earlier_cpu_time: Option<u64>) -> ProcessInfo {
    let arguments: Vec<&OsStr> = process.cmd().iter().map(AsRef::as_ref).collect();
    let command = CommandLine { name: process.name(), executable: process.exe(), arguments: &arguments };
    ProcessInfo {
        pid: process.pid().as_u32(),
        parent: process.parent().map(|parent| parent.as_u32()),
        program: identify(&command),
        // Windows reports a folder with a separator at its end, which is not a part of its own.
        folder: process.cwd().map(|folder| folder.components().collect()),
        memory_bytes: process.memory(),
        cpu_percent: cpu_percent(process, earlier_cpu_time),
        started_at: Duration::from_secs(process.start_time()),
        running_time: Duration::from_secs(process.run_time()),
    }
}
