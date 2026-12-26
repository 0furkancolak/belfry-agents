use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::Instant;

use super::*;

const TIMEOUT: Duration = Duration::from_secs(10);

struct Stopped(Child);

impl Drop for Stopped {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn cpu_of(sampler: &mut ProcessSampler, pid: u32) -> f32 {
    thread::sleep(CPU_SAMPLE_TIME);
    sampler.sample().iter().find(|process| process.pid == pid).unwrap().cpu_percent
}

/// A program that keeps a core busy.
#[cfg(unix)]
fn busy_command() -> Command {
    Command::new("yes")
}

#[cfg(windows)]
fn busy_command() -> Command {
    let mut command = Command::new("cmd");
    command.args(["/D", "/C", "for /L %i in (0,0,1) do @rem"]);
    command
}

#[test]
fn a_busy_process_uses_cpu_until_it_stops_working() {
    let busy = Stopped(busy_command().stdout(Stdio::null()).spawn().unwrap());
    let pid = busy.0.id();
    let mut sampler = ProcessSampler::new().unwrap();
    // A process that has just started has no earlier CPU time to compare with.
    let deadline = Instant::now() + TIMEOUT;
    while cpu_of(&mut sampler, pid) < 1.0 {
        assert!(Instant::now() < deadline, "a busy process seems to use no CPU");
    }
    // Windows cannot stop a process without ending it.
    #[cfg(unix)]
    {
        use nix::sys::signal::{Signal, kill};

        kill(nix::unistd::Pid::from_raw(pid as i32), Signal::SIGSTOP).unwrap();
        // The first reading still covers a moment of work.
        cpu_of(&mut sampler, pid);
        assert_eq!(cpu_of(&mut sampler, pid), 0.0);
    }
}
