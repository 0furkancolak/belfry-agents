mod agents;
mod alerts;
mod bundle;
mod cli;
mod cost;
mod csv;
mod filter;
mod folder_table;
mod format;
mod groups;
#[cfg(feature = "gui")]
mod gui;
mod json;
mod monitor;
mod plain;
mod processes;
mod selection;
mod sessions;
mod settings;
mod sort;
mod status;
mod stop_request;
mod table;
mod tui;
#[cfg(feature = "gui")]
mod update;
mod usage_table;

use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;

use cli::{Command, Mode, Options};
use monitor::Monitor;
use plain::Report;
use sessions::SessionHomes;
use settings::Settings;

fn main() -> ExitCode {
    let command = match cli::parse(std::env::args_os().skip(1), default_mode()) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("belfry-agents: {message}, see --help");
            return ExitCode::from(cli::USAGE_ERROR);
        }
    };
    match run(command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // Unlike `eprintln!`, this does not panic when the terminal is gone.
            let _ = writeln!(io::stderr(), "belfry-agents: {error}");
            ExitCode::FAILURE
        }
    }
}

/// What happens without an argument that chooses the output.
fn default_mode() -> Mode {
    match std::env::current_exe() {
        Ok(program) if bundle::contains(&program) => Mode::Window,
        _ => Mode::Live,
    }
}

fn run(command: Command) -> io::Result<()> {
    match command {
        Command::Help => plain::print(cli::USAGE),
        Command::Version => plain::print(concat!("belfry-agents ", env!("CARGO_PKG_VERSION"))),
        Command::Watch(options) => watch(&options),
    }
}

fn watch(options: &Options) -> io::Result<()> {
    match options.mode {
        Mode::Once(Report::Usage) => plain::print_usage(SessionHomes::from_environment(), &Settings::load()?),
        Mode::Once(report) => {
            plain::print_once(new_monitor()?, report, options.warn_percent, &Settings::load()?)
        }
        Mode::Window => open_window(options),
        Mode::Live if io::stdout().is_terminal() => tui::run(new_monitor()?, options, Settings::load()?),
        Mode::Live => {
            plain::print_once(new_monitor()?, Report::Agents, options.warn_percent, &Settings::default())
        }
    }
}

fn new_monitor() -> io::Result<Monitor> {
    Monitor::new(SessionHomes::from_environment())
}

#[cfg(feature = "gui")]
fn open_window(options: &Options) -> io::Result<()> {
    gui::run(new_monitor()?, options, Settings::load())
}

#[cfg(not(feature = "gui"))]
fn open_window(_options: &Options) -> io::Result<()> {
    Err(io::Error::other(
        "this build has no window, install it with: cargo install --path . --locked --features gui",
    ))
}
