use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::Instant;

use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;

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

#[test]
fn a_process_that_stops_working_uses_no_cpu() {
    let busy = Stopped(Command::new("yes").stdout(Stdio::null()).spawn().unwrap());
    let pid = busy.0.id();
    let mut sampler = ProcessSampler::new().unwrap();
    // A process that has just started has no earlier CPU time to compare with.
    let deadline = Instant::now() + TIMEOUT;
    while cpu_of(&mut sampler, pid) < 1.0 {
        assert!(Instant::now() < deadline, "a busy process seems to use no CPU");
    }
    kill(Pid::from_raw(pid as i32), Signal::SIGSTOP).unwrap();
    // The first reading still covers a moment of work.
    cpu_of(&mut sampler, pid);
    assert_eq!(cpu_of(&mut sampler, pid), 0.0);
}
