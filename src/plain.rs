//! Prints the table once, for scripts and pipes.

#[cfg(test)]
mod tests;

use std::io::{self, ErrorKind, Write};
use std::thread;
use std::time::SystemTime;

use jiff::tz::TimeZone;
use unicode_width::UnicodeWidthStr;

use crate::csv;
use crate::folder_table::{self, FolderColumn};
use crate::json;
use crate::monitor::{Monitor, Snapshot};
use crate::processes::CPU_SAMPLE_TIME;
use crate::sessions::SessionHomes;
use crate::sessions::usage::UsageReader;
use crate::settings::Settings;
use crate::table::{self, Column, Side};
use crate::usage_table;

const COLUMN_GAP: &str = "  ";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Report {
    Agents,
    Folders,
    Json,
    Csv,
    Usage,
}

/// `Report::Usage` does not describe running agents and has its own function.
pub fn print_once(
    mut monitor: Monitor,
    report: Report,
    warn_percent: u64,
    settings: &Settings,
) -> io::Result<()> {
    thread::sleep(CPU_SAMPLE_TIME);
    let snapshot = monitor.snapshot();
    print(&match report {
        Report::Agents | Report::Usage => render_agents(&snapshot, warn_percent),
        Report::Folders => render_folders(&snapshot, warn_percent),
        Report::Json => json::render(&snapshot, warn_percent)?,
        Report::Csv => csv::render(&snapshot, settings),
    })
}

pub fn print_usage(homes: SessionHomes, settings: &Settings) -> io::Result<()> {
    let usage = UsageReader::new(homes).read(SystemTime::now(), &TimeZone::system());
    print(&align(&usage_table::lines(&usage, settings), &usage_table::SIDES).join("\n"))
}

/// A reader that stops early, such as `head`, is not an error.
pub fn print(text: &str) -> io::Result<()> {
    match writeln!(io::stdout(), "{text}") {
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}

fn render_agents(snapshot: &Snapshot, warn_percent: u64) -> String {
    let sides = Column::ALL.map(Column::side);
    let lines = table::lines(snapshot).into_iter().map(Vec::from).collect();
    render(snapshot, warn_percent, lines, &sides)
}

fn render_folders(snapshot: &Snapshot, warn_percent: u64) -> String {
    let sides = FolderColumn::ALL.map(FolderColumn::side);
    render(snapshot, warn_percent, folder_table::lines(snapshot), &sides)
}

/// The first line holds the titles.
fn render(snapshot: &Snapshot, warn_percent: u64, lines: Vec<Vec<String>>, sides: &[Side]) -> String {
    let total = table::total_line(snapshot, warn_percent);
    if snapshot.rows.is_empty() {
        return format!("{}\n{total}", table::NO_AGENTS);
    }
    format!("{}\n\n{total}", align(&lines, sides).join("\n"))
}

fn align(lines: &[Vec<String>], sides: &[Side]) -> Vec<String> {
    let width_of = |column: usize| lines.iter().map(|line| line[column].width()).max().unwrap_or(0);
    let columns: Vec<(Side, usize)> = sides.iter().copied().zip((0..sides.len()).map(width_of)).collect();
    let align_line = |line: &Vec<String>| {
        let cells: Vec<String> = line.iter().zip(&columns).map(|(text, column)| pad(text, *column)).collect();
        cells.join(COLUMN_GAP).trim_end().to_owned()
    };
    lines.iter().map(align_line).collect()
}

fn pad(text: &str, (side, width): (Side, usize)) -> String {
    let padding = " ".repeat(width.saturating_sub(text.width()));
    match side {
        Side::Left => format!("{text}{padding}"),
        Side::Right => format!("{padding}{text}"),
    }
}
