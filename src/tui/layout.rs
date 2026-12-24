//! Fits the table into the terminal width. A number is shown whole or not at all.

#[cfg(test)]
mod tests;

use unicode_width::UnicodeWidthStr;

use crate::table::Column;

pub const COLUMN_GAP: usize = 1;
const SHORTEST_FOLDER: usize = 12;
const ELLIPSIS: char = '\u{2026}';

/// Columns further back are hidden first when the terminal is narrow.
const BY_IMPORTANCE: [Column; Column::ALL.len()] = [
    Column::Agent,
    Column::Pid,
    Column::Memory,
    Column::Cpu,
    Column::Running,
    Column::Folder,
    Column::Input,
    Column::Output,
    Column::LastActivity,
    Column::Cached,
    Column::Session,
    Column::Subagents,
];

#[derive(Debug, PartialEq, Eq)]
pub struct VisibleColumn {
    pub column: Column,
    /// Position in `Column::ALL`, and so in a line of cells.
    pub index: usize,
    pub width: usize,
}

/// Returns the columns that fit, in display order. Only the folder may be narrower than its content.
pub fn fit_columns(content_widths: &[usize; Column::ALL.len()], available: usize) -> Vec<VisibleColumn> {
    let mut visible = Vec::new();
    let mut remaining = available + COLUMN_GAP;
    for column in BY_IMPORTANCE {
        let Some(index) = Column::ALL.iter().position(|other| *other == column) else { continue };
        let width = needed_width(column, content_widths[index]);
        if width + COLUMN_GAP > remaining {
            break;
        }
        remaining -= width + COLUMN_GAP;
        visible.push(VisibleColumn { column, index, width });
    }
    if let Some(folder) = visible.iter_mut().find(|visible| visible.column == Column::Folder) {
        folder.width += remaining;
    }
    visible.sort_by_key(|visible| visible.index);
    visible
}

fn needed_width(column: Column, content_width: usize) -> usize {
    match column {
        Column::Folder => content_width.min(SHORTEST_FOLDER),
        _ => content_width,
    }
}

/// Keeps the end, which tells folders apart.
pub fn shorten_start(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_owned();
    }
    let mut endings = text.char_indices().map(|(start, _)| &text[start..]);
    let longest_fitting = endings.find(|ending| ending.width() < width).unwrap_or_default();
    format!("{ELLIPSIS}{longest_fitting}")
}

/// Drops whole words, so that no number is cut in half.
pub fn shorten_end(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_owned();
    }
    let mut word_ends = text.rmatch_indices(' ').map(|(end, _)| &text[..=end]);
    let longest_fitting = word_ends.find(|beginning| beginning.width() < width).unwrap_or_default();
    format!("{longest_fitting}{ELLIPSIS}")
}
