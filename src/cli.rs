//! Command line arguments.

#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::ops::RangeInclusive;
use std::time::Duration;

use crate::plain::Report;

pub const USAGE_ERROR: u8 = 2;

pub const USAGE: &str = "\
Usage: belfry-agents [OPTIONS]

Shows running Claude Code and Codex processes. Read only.

Options:
  --once                  Print the table once and exit
  --by-folder             Print one line per folder once and exit
  --json                  Print agents and folder sums as JSON once and exit
  --csv                   Print agents as CSV once and exit
  --usage                 Print tokens of the last 7 days from all session files and exit
  --gui                   Open a window (needs a build with the gui feature)
  --interval <SECONDS>    Refresh interval of live view and window, 1 to 3600 (default 2)
  --warn-percent <N>      Warn when agents use N% of physical memory, 1 to 100 (default 50)
  -h, --help              Show this help
  -V, --version           Show the version

Keys of the live view:
  Up/Down or k/j select a row; q, Esc or Ctrl+C quit
  s or Left/Right sort by another column, r reverses; / searches; f shows one status

The status is a guess from file activity and CPU use.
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
    Once(Report),
    Window,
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

pub fn parse(arguments: impl IntoIterator<Item = OsString>, default_mode: Mode) -> Result<Command, String> {
    let mut arguments = arguments.into_iter();
    let mut options = Options::default();
    let mut modes = Vec::new();
    while let Some(argument) = arguments.next() {
        let argument = argument.to_string_lossy();
        let (name, attached_value) = split_value(&argument);
        let mut value = || attached_value.map(OsString::from).or_else(|| arguments.next());
        match name {
            "--interval" => {
                options.interval = Duration::from_secs(number_in(INTERVAL_SECONDS, name, value())?);
            }
            "--warn-percent" => options.warn_percent = number_in(WARN_PERCENT, name, value())?,
            "-h" | "--help" | "-V" | "--version" | "--once" | "--by-folder" | "--json" | "--csv"
            | "--usage" | "--gui"
                if attached_value.is_some() =>
            {
                return Err(format!("{name} takes no value"));
            }
            "-h" | "--help" => return Ok(Command::Help),
            "-V" | "--version" => return Ok(Command::Version),
            "--once" => modes.push(Mode::Once(Report::Agents)),
            "--by-folder" => modes.push(Mode::Once(Report::Folders)),
            "--json" => modes.push(Mode::Once(Report::Json)),
            "--csv" => modes.push(Mode::Once(Report::Csv)),
            "--usage" => modes.push(Mode::Once(Report::Usage)),
            "--gui" => modes.push(Mode::Window),
            _ => return Err(format!("unknown argument {argument:?}")),
        }
    }
    options.mode = choose_mode(modes, default_mode)?;
    Ok(Command::Watch(options))
}

/// `--once` only says how often, so it goes together with the other printed reports.
fn choose_mode(mut modes: Vec<Mode>, default_mode: Mode) -> Result<Mode, String> {
    modes.dedup();
    if modes.iter().any(|mode| matches!(mode, Mode::Once(report) if *report != Report::Agents)) {
        modes.retain(|mode| *mode != Mode::Once(Report::Agents));
    }
    match modes[..] {
        [] => Ok(default_mode),
        [mode] => Ok(mode),
        _ => {
            Err("--once, --by-folder, --json, --csv, --usage and --gui ask for different outputs".to_owned())
        }
    }
}

/// Splits `--name=value`. Without a value the next argument may hold it.
fn split_value(argument: &str) -> (&str, Option<&str>) {
    match argument.split_once('=') {
        Some((name, value)) if name.starts_with("--") => (name, Some(value)),
        _ => (argument, None),
    }
}

fn number_in(range: RangeInclusive<u64>, name: &str, value: Option<OsString>) -> Result<u64, String> {
    value
        .and_then(|value| value.to_str()?.parse().ok())
        .filter(|number| range.contains(number))
        .ok_or_else(|| format!("{name} needs a whole number from {} to {}", range.start(), range.end()))
}
