mod agents;
mod cli;
mod format;
mod monitor;
mod plain;
mod processes;
mod sessions;
mod table;
mod tui;

use std::io::IsTerminal;
use std::process::ExitCode;

use cli::{Command, Mode, Options};
use monitor::Monitor;
use sessions::SessionHomes;

fn main() -> ExitCode {
    let command = match cli::parse(std::env::args_os().skip(1)) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("agent-monitor: {message}\n\n{}", cli::USAGE);
            return ExitCode::from(cli::USAGE_ERROR);
        }
    };
    match run(command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("agent-monitor: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(command: Command) -> std::io::Result<()> {
    match command {
        Command::Help => plain::print(cli::USAGE),
        Command::Version => plain::print(concat!("agent-monitor ", env!("CARGO_PKG_VERSION"))),
        Command::Watch(options) => watch(&options),
    }
}

fn watch(options: &Options) -> std::io::Result<()> {
    let monitor = Monitor::new(SessionHomes::from_environment())?;
    if options.mode == Mode::Once || !std::io::stdout().is_terminal() {
        plain::print_once(monitor, options.warn_percent)
    } else {
        tui::run(monitor, options)
    }
}
