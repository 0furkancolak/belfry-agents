//! Runs the live view in a pseudo terminal and checks that it leaves the terminal usable.
#![cfg(unix)]

mod common;

use std::fs::File;
use std::io::{Read, Write};
use std::process::{Child, ExitStatus};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use common::{FakeAgent, Home, SECRET_MESSAGE};
use nix::pty::{Winsize, openpty};
use nix::sys::signal::{Signal, kill};
use nix::sys::termios::{LocalFlags, tcgetattr};
use nix::unistd::Pid;

const TIMEOUT: Duration = Duration::from_secs(20);
const LEAVE_ALTERNATE_SCREEN: &str = "\u{1b}[?1049l";

struct LiveView {
    child: Child,
    agent: FakeAgent,
    keyboard: File,
    /// Kept open so that the terminal settings can be read after the program has ended.
    terminal: File,
    output: Receiver<Vec<u8>>,
    seen: String,
}

impl LiveView {
    fn start() -> Self {
        let home = Home::new();
        let agent = FakeAgent::start("claude", &home);
        home.write("claude/projects/-work/session.jsonl", &format!("{SECRET_MESSAGE}\n"));
        let size = Winsize { ws_row: 24, ws_col: 140, ws_xpixel: 0, ws_ypixel: 0 };
        let pty = openpty(&size, None).unwrap();
        let terminal = File::from(pty.slave);
        // Unlike the original, a clone is not inherited by the program, which would keep its own
        // terminal open.
        let keyboard = File::from(pty.master).try_clone().unwrap();
        let child = home
            .monitor()
            .args(["--interval", "1"])
            .stdin(terminal.try_clone().unwrap())
            .stdout(terminal.try_clone().unwrap())
            .stderr(terminal.try_clone().unwrap())
            .spawn()
            .unwrap();
        let output = forward_output(keyboard.try_clone().unwrap());
        Self { child, agent, keyboard, terminal, output, seen: String::new() }
    }

    fn wait_for(&mut self, text: &str) {
        let deadline = Instant::now() + TIMEOUT;
        while !self.seen.contains(text) {
            let remaining = deadline.saturating_duration_since(Instant::now());
            let bytes =
                self.output.recv_timeout(remaining).unwrap_or_else(|_| panic!("{text:?} did not appear"));
            self.seen.push_str(&String::from_utf8_lossy(&bytes));
        }
    }

    fn wait_for_agent(&mut self) {
        let pid = self.agent.pid().to_string();
        self.wait_for("Total");
        self.wait_for(&pid);
    }

    fn wait_for_exit(&mut self) -> ExitStatus {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status;
            }
            assert!(Instant::now() < deadline, "the program did not end");
            thread::sleep(Duration::from_millis(20));
        }
    }

    fn assert_ends_cleanly(&mut self) {
        assert!(self.wait_for_exit().success());
        self.wait_for(LEAVE_ALTERNATE_SCREEN);
        let flags = tcgetattr(&self.terminal).unwrap().local_flags;
        assert!(flags.contains(LocalFlags::ECHO | LocalFlags::ICANON), "the terminal is still in raw mode");
        assert!(!self.seen.contains(SECRET_MESSAGE));
    }
}

impl Drop for LiveView {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn forward_output(mut screen: File) -> Receiver<Vec<u8>> {
    let (sender, receiver) = channel();
    thread::spawn(move || {
        let mut buffer = [0; 4096];
        while let Ok(length @ 1..) = screen.read(&mut buffer) {
            if sender.send(buffer[..length].to_vec()).is_err() {
                break;
            }
        }
    });
    receiver
}

#[test]
fn quits_on_key() {
    let mut view = LiveView::start();
    view.wait_for_agent();
    view.keyboard.write_all(b"q").unwrap();
    view.assert_ends_cleanly();
}

#[test]
fn restores_the_terminal_on_signals() {
    for signal in [Signal::SIGTERM, Signal::SIGHUP, Signal::SIGINT, Signal::SIGQUIT] {
        let mut view = LiveView::start();
        view.wait_for_agent();
        kill(Pid::from_raw(view.child.id() as i32), signal).unwrap();
        view.assert_ends_cleanly();
    }
}

/// The other end is gone without a signal, as after a terminal application was killed.
#[test]
fn ends_when_the_terminal_is_gone() {
    let mut view = LiveView::start();
    view.wait_for_agent();
    // The thread that forwards the output closes its copy of the terminal when nobody listens.
    view.output = channel().1;
    view.keyboard = File::open("/dev/null").unwrap();
    let status = view.wait_for_exit();
    assert!(status.code().is_some(), "the program crashed: {status}");
}
