//! Command line arguments.

#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::ops::RangeInclusive;
use std::time::Duration;

pub const USAGE_ERROR: u8 = 2;

pub const USAGE: &str = "\
Usage: belfry-agents [OPTIONS]

Shows running Claude Code and Codex processes. Read only.

Options:
  --once                  Print the table once and exit
  --interval <SECONDS>    Refresh interval of the live view, 1 to 3600 (default 2)
  --warn-percent <N>      Warn when agents use N% of physical memory, 1 to 100 (default 50)
  -h, --help              Show this help
  -V, --version           Show the version

Keys of the live view:
  Up/Down or k/j select a row; q, Esc or Ctrl+C quit

A value ending in ? belongs to a session that was guessed by its folder.

Without a terminal on standard output the table is printed once.";

const INTERVAL_SECONDS: RangeInclusive<u64> = 1..=3600;
const WARN_PERCENT: RangeInclusive<u64> = 1..=100;

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Help,
    Version,
    Watch(Options),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Live,
    Once,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    pub mode: Mode,
    pub interval: Duration,
    pub warn_percent: u64,
}

impl Default for Options {
    fn default() -> Self {
        Self { mode: Mode::Live, interval: Duration::from_secs(2), warn_percent: 50 }
    }
}

pub fn parse(arguments: impl IntoIterator<Item = OsString>) -> Result<Command, String> {
    let mut arguments = arguments.into_iter();
    let mut options = Options::default();
    while let Some(argument) = arguments.next() {
        match argument.to_string_lossy().as_ref() {
            "-h" | "--help" => return Ok(Command::Help),
            "-V" | "--version" => return Ok(Command::Version),
            "--once" => options.mode = Mode::Once,
            name @ "--interval" => {
                let seconds = number_in(INTERVAL_SECONDS, name, arguments.next())?;
                options.interval = Duration::from_secs(seconds);
            }
            name @ "--warn-percent" => {
                options.warn_percent = number_in(WARN_PERCENT, name, arguments.next())?;
            }
            unknown => return Err(format!("unknown argument {unknown:?}")),
        }
    }
    Ok(Command::Watch(options))
}

fn number_in(range: RangeInclusive<u64>, name: &str, value: Option<OsString>) -> Result<u64, String> {
    value
        .and_then(|value| value.to_str()?.parse().ok())
        .filter(|number| range.contains(number))
        .ok_or_else(|| format!("{name} needs a whole number from {} to {}", range.start(), range.end()))
}
