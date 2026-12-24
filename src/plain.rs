//! Prints the table once, for scripts and pipes.

#[cfg(test)]
mod tests;

use std::io::{self, ErrorKind, Write};
use std::thread;

use crate::monitor::{Monitor, Snapshot};
use crate::processes::CPU_SAMPLE_TIME;
use crate::table::{self, Column, TextContext};

const COLUMN_GAP: &str = "  ";

pub fn print_once(mut monitor: Monitor, warn_percent: u64) -> io::Result<()> {
    thread::sleep(CPU_SAMPLE_TIME);
    print(&render(&monitor.snapshot(), warn_percent))
}

/// A reader that stops early, such as `head`, is not an error.
pub fn print(text: &str) -> io::Result<()> {
    match writeln!(io::stdout(), "{text}") {
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}

fn render(snapshot: &Snapshot, warn_percent: u64) -> String {
    let total = table::total_line(snapshot, warn_percent);
    if snapshot.rows.is_empty() {
        return format!("{}\n{total}", table::NO_AGENTS);
    }
    let context = TextContext::of(snapshot);
    let mut lines = vec![Column::ALL.map(|column| column.title().to_owned())];
    lines.extend(snapshot.rows.iter().map(|row| table::cells(row, &context)));
    let widths = column_widths(&lines);
    let table: Vec<String> = lines.iter().map(|line| align(line, &widths)).collect();
    format!("{}\n\n{total}", table.join("\n"))
}

fn column_widths(lines: &[[String; Column::ALL.len()]]) -> [usize; Column::ALL.len()] {
    std::array::from_fn(|column| lines.iter().map(|line| line[column].chars().count()).max().unwrap_or(0))
}

fn align(line: &[String], widths: &[usize]) -> String {
    let cells = Column::ALL.iter().zip(line).zip(widths).map(|((column, text), &width)| {
        if column.is_right_aligned() { format!("{text:>width$}") } else { format!("{text:<width$}") }
    });
    cells.collect::<Vec<_>>().join(COLUMN_GAP).trim_end().to_owned()
}
