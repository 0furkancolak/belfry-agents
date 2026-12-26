//! Notices when the system asks the program to end, so that it can restore the terminal first.

use std::io;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

/// The flag becomes true with the first request.
#[cfg(unix)]
pub fn watch() -> io::Result<Arc<AtomicBool>> {
    use signal_hook::consts::{SIGHUP, SIGINT, SIGQUIT, SIGTERM};

    let stop_requested = Arc::new(AtomicBool::new(false));
    for signal in [SIGTERM, SIGINT, SIGHUP, SIGQUIT] {
        signal_hook::flag::register(signal, Arc::clone(&stop_requested))?;
    }
    Ok(stop_requested)
}

/// The flag becomes true with Ctrl+C, Ctrl+Break or when the console is closed.
#[cfg(windows)]
pub fn watch() -> io::Result<Arc<AtomicBool>> {
    use std::sync::OnceLock;
    use std::sync::atomic::Ordering;

    use windows_sys::Win32::System::Console::SetConsoleCtrlHandler;
    use windows_sys::core::BOOL;

    const HANDLED: BOOL = 1;
    static STOP_REQUESTED: OnceLock<Arc<AtomicBool>> = OnceLock::new();

    /// The system calls this in a thread of its own.
    unsafe extern "system" fn request_stop(_event: u32) -> BOOL {
        if let Some(stop_requested) = STOP_REQUESTED.get() {
            stop_requested.store(true, Ordering::Relaxed);
        }
        HANDLED
    }

    let stop_requested = Arc::clone(STOP_REQUESTED.get_or_init(Arc::default));
    // SAFETY: the function has the signature the system expects and exists as long as the program.
    if unsafe { SetConsoleCtrlHandler(Some(request_stop), 1) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(stop_requested)
}
