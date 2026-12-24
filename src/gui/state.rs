//! What the window shows and how it reacts, without any drawing.

#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::time::Duration;

use super::columns::Column;
use super::history::{History, Sample};
use super::sort::SortOrder;
use crate::format;
use crate::groups::{self, FolderGroup};
use crate::monitor::{Row, Snapshot};
use crate::selection;
use crate::table::{MemoryLevel, memory_level, tool_name};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grouping {
    None,
    ByFolder,
}

/// `Automatic` follows the system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeChoice {
    Automatic,
    Light,
    Dark,
}

impl ThemeChoice {
    pub fn next(self) -> Self {
        match self {
            Self::Automatic => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::Automatic,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Previous,
    Next,
}

/// One line of the table body.
#[derive(Debug, PartialEq)]
pub enum Line<'a> {
    Folder(FolderGroup),
    Agent { index: usize, row: &'a Row },
}

pub struct WindowState {
    pub warn_percent: u64,
    pub interval: Duration,
    pub theme: ThemeChoice,
    snapshot: Option<Snapshot>,
    history: History,
    order: SortOrder,
    grouping: Grouping,
    /// Lower case. Empty shows every agent.
    filter: String,
    /// Position in the rows of the snapshot, which are kept in display order.
    selected: Option<usize>,
}

impl WindowState {
    pub fn new(warn_percent: u64, interval: Duration) -> Self {
        Self {
            warn_percent,
            interval,
            theme: ThemeChoice::Automatic,
            snapshot: None,
            history: History::default(),
            order: SortOrder::default(),
            grouping: Grouping::None,
            filter: String::new(),
            selected: None,
        }
    }

    pub fn show(&mut self, snapshot: Snapshot) {
        self.history.record(&snapshot);
        self.replace_rows(snapshot);
    }

    pub fn snapshot(&self) -> Option<&Snapshot> {
        self.snapshot.as_ref()
    }

    pub fn order(&self) -> SortOrder {
        self.order
    }

    pub fn grouping(&self) -> Grouping {
        self.grouping
    }

    pub fn selected_index(&self) -> Option<usize> {
        self.selected
    }

    pub fn selected_row(&self) -> Option<&Row> {
        self.snapshot.as_ref()?.rows.get(self.selected?)
    }

    pub fn selected_history(&self) -> Vec<Sample> {
        self.selected_row().map(|row| self.history.of(&row.agent)).unwrap_or_default()
    }

    pub fn is_warning(&self) -> bool {
        let level = self.snapshot.as_ref().map(|snapshot| memory_level(snapshot, self.warn_percent));
        level == Some(MemoryLevel::Warning)
    }

    pub fn select(&mut self, index: usize) {
        if index < self.rows().len() {
            self.selected = Some(index);
        }
    }

    pub fn move_selection(&mut self, step: Step) {
        let shown = self.shown_indices();
        let Some(last) = shown.len().checked_sub(1) else { return };
        let position = shown.iter().position(|index| Some(*index) == self.selected);
        let next = match (position, step) {
            (None, _) => 0,
            (Some(position), Step::Previous) => position.saturating_sub(1),
            (Some(position), Step::Next) => (position + 1).min(last),
        };
        self.selected = Some(shown[next]);
    }

    /// Shows only the agents whose name, folder or process ID contains the text.
    pub fn set_filter(&mut self, text: &str) {
        self.filter = text.trim().to_lowercase();
        self.select_a_shown_agent();
    }

    pub fn sort_by(&mut self, column: Column) {
        self.order = self.order.after_choosing(column);
        self.arrange_again();
    }

    /// Moves to the neighbouring one of the columns on screen.
    pub fn move_sort_column(&mut self, visible: &[Column], step: Step) {
        let position = visible.iter().position(|column| *column == self.order.column);
        let next = match (position, step) {
            (None, _) => Some(0),
            (Some(position), Step::Previous) => position.checked_sub(1),
            (Some(position), Step::Next) => Some(position + 1),
        };
        if let Some(column) = next.and_then(|next| visible.get(next)) {
            self.sort_by(*column);
        }
    }

    pub fn toggle_grouping(&mut self) {
        self.grouping = match self.grouping {
            Grouping::None => Grouping::ByFolder,
            Grouping::ByFolder => Grouping::None,
        };
        self.arrange_again();
    }

    pub fn lines(&self) -> Vec<Line<'_>> {
        let rows = self.rows();
        let mut groups = match self.grouping {
            Grouping::None => Vec::new(),
            Grouping::ByFolder => groups::by_folder(&self.shown_rows()),
        };
        let mut lines = Vec::new();
        for (index, row) in rows.iter().enumerate().filter(|(_, row)| self.is_shown(row)) {
            let starts_here = groups.iter().position(|group| group.folder == row.agent.folder);
            lines.extend(starts_here.map(|group| Line::Folder(groups.swap_remove(group))));
            lines.push(Line::Agent { index, row });
        }
        lines
    }

    fn rows(&self) -> &[Row] {
        self.snapshot.as_ref().map_or(&[], |snapshot| &snapshot.rows)
    }

    fn is_shown(&self, row: &Row) -> bool {
        let agent = &row.agent;
        let home = std::env::home_dir();
        let folder = agent.folder.as_ref().map(|path| format::folder(path, home.as_deref()).to_lowercase());
        tool_name(agent.tool).contains(&self.filter)
            || agent.pid.to_string().contains(&self.filter)
            || folder.is_some_and(|folder| folder.contains(&self.filter))
    }

    fn shown_indices(&self) -> Vec<usize> {
        self.rows().iter().enumerate().filter(|(_, row)| self.is_shown(row)).map(|(index, _)| index).collect()
    }

    fn shown_rows(&self) -> Vec<Row> {
        self.rows().iter().filter(|row| self.is_shown(row)).cloned().collect()
    }

    /// The details never describe an agent that is not in the list.
    fn select_a_shown_agent(&mut self) {
        let shown = self.shown_indices();
        let is_selection_shown = self.selected.is_some_and(|selected| shown.contains(&selected));
        if !is_selection_shown {
            self.selected = shown.first().copied();
        }
    }

    fn arrange_again(&mut self) {
        if let Some(snapshot) = self.snapshot.clone() {
            self.replace_rows(snapshot);
        }
    }

    /// The selection stays on its process. The first agent is selected until the user chooses one.
    fn replace_rows(&mut self, mut snapshot: Snapshot) {
        self.order.sort(&mut snapshot.rows);
        if self.grouping == Grouping::ByFolder {
            snapshot.rows = keep_folders_together(snapshot.rows);
        }
        self.selected = selection::follow(self.rows(), self.selected.unwrap_or(0), &snapshot.rows);
        self.snapshot = Some(snapshot);
        self.select_a_shown_agent();
    }
}

/// A folder comes where its first row is, so the chosen order also decides between folders.
fn keep_folders_together(rows: Vec<Row>) -> Vec<Row> {
    let mut folders: Vec<(Option<PathBuf>, Vec<Row>)> = Vec::new();
    for row in rows {
        match folders.iter_mut().find(|(folder, _)| *folder == row.agent.folder) {
            Some((_, members)) => members.push(row),
            None => folders.push((row.agent.folder.clone(), vec![row])),
        }
    }
    folders.into_iter().flat_map(|(_, members)| members).collect()
}
