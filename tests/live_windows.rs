//! Runs the live view in the console of the tests and checks that it leaves the console usable.
#![cfg(windows)]

#[allow(dead_code, reason = "this test needs only the home folder")]
mod common;

use std::fs::File;
use std::os::windows::process::CommandExt;
use std::process::{Child, ExitStatus};
use std::thread;
use std::time::{Duration, Instant};

use common::Home;
use winapi_util::{HandleRef, console};
use windows_sys::Win32::System::Console::{
    AllocConsole, CTRL_BREAK_EVENT, ENABLE_LINE_INPUT, GenerateConsoleCtrlEvent,
};

const TIMEOUT: Duration = Duration::from_secs(20);
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

fn open_console(name: &str) -> File {
    File::options().read(true).write(true).open(name).unwrap()
}

/// In raw mode, which the live view uses, a program receives single keys instead of lines.
fn receives_lines(keyboard: &File) -> bool {
    console::mode(HandleRef::from_file(keyboard)).unwrap() & ENABLE_LINE_INPUT != 0
}

fn wait_until(what: &str, mut is_reached: impl FnMut() -> bool) {
    let deadline = Instant::now() + TIMEOUT;
    while !is_reached() {
        assert!(Instant::now() < deadline, "{what}");
        thread::sleep(Duration::from_millis(20));
    }
}

fn wait_for_exit(child: &mut Child) -> ExitStatus {
    let mut status = None;
    wait_until("the program did not end", || {
        status = child.try_wait().unwrap();
        status.is_some()
    });
    status.unwrap()
}

#[test]
fn ctrl_break_ends_the_live_view_and_restores_the_console() {
    // SAFETY: the function takes no arguments. It fails when there is a console already.
    unsafe { AllocConsole() };
    let keyboard = open_console("CONIN$");
    assert!(receives_lines(&keyboard));

    let mut child = Home::new()
        .monitor()
        .stdin(keyboard.try_clone().unwrap())
        .stdout(open_console("CONOUT$"))
        // Ctrl+Break is sent to a process group, which must not contain the tests.
        .creation_flags(CREATE_NEW_PROCESS_GROUP)
        .spawn()
        .unwrap();
    wait_until("the live view did not start", || !receives_lines(&keyboard));
    // SAFETY: the function takes no pointers, and the child leads a process group of its own.
    assert_ne!(unsafe { GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, child.id()) }, 0);

    assert!(wait_for_exit(&mut child).success());
    assert!(receives_lines(&keyboard), "the console is still in raw mode");
}
