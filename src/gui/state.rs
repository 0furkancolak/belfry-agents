//! What the window shows and how it reacts, without any drawing.

#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::time::Duration;

use super::history::{History, Sample};
use super::timeline::{Axis, TimeRange};
use crate::agents::Tool;
use crate::filter::Filter;
use crate::groups::{self, FolderGroup};
use crate::monitor::{Row, Snapshot};
use crate::selection::{self, Step};
use crate::sessions::usage::Usage;
use crate::settings::Settings;
use crate::sort::SortOrder;
use crate::status::Status;
use crate::table::{Column, MemoryLevel, memory_level};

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

    pub fn name(self) -> &'static str {
        match self {
            Self::Automatic => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

/// Whether the details of the selected agent are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expansion {
    Closed,
    Open,
}

/// One line of the list.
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
    filter: Filter,
    pub range: TimeRange,
    pub expansion: Expansion,
    pub settings: Settings,
    /// Why the settings file could not be used.
    pub settings_problem: Option<String>,
    /// `None` until the first reading is done.
    pub usage: Option<Usage>,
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
            filter: Filter::default(),
            range: TimeRange::TwoHours,
            expansion: Expansion::Open,
            settings: Settings::default(),
            settings_problem: None,
            usage: None,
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

    /// Searches: shows only the agents whose name, folder or process ID contains the text.
    pub fn set_filter(&mut self, text: &str) {
        self.filter.set_text(text);
        self.select_a_shown_agent();
    }

    pub fn filter(&self) -> &Filter {
        &self.filter
    }

    pub fn change_filter(&mut self, change: impl FnOnce(&mut Filter)) {
        change(&mut self.filter);
        self.select_a_shown_agent();
    }

    /// Choosing the same status again shows every agent.
    pub fn toggle_status(&mut self, status: Status) {
        self.change_filter(|filter| filter.status = (filter.status != Some(status)).then_some(status));
    }

    pub fn show_next_status(&mut self) {
        self.change_filter(|filter| filter.status = Status::after(filter.status));
    }

    pub fn show_next_tool(&mut self) {
        self.change_filter(|filter| {
            filter.tool = match filter.tool {
                None => Some(Tool::Claude),
                Some(Tool::Claude) => Some(Tool::Codex),
                Some(Tool::Codex) => None,
            }
        });
    }

    /// Shows only the folder of the selected agent, or every folder again.
    pub fn toggle_folder(&mut self) {
        let folder = self.selected_row().and_then(|row| row.agent.folder.clone());
        self.change_filter(|filter| filter.folder = if filter.folder.is_some() { None } else { folder });
    }

    /// Shows the details of an agent, or hides them when they are shown already.
    pub fn activate(&mut self, index: usize) {
        if self.selected == Some(index) {
            self.toggle_expansion();
        } else {
            self.select(index);
            self.expansion = Expansion::Open;
        }
    }

    pub fn toggle_expansion(&mut self) {
        self.expansion = match self.expansion {
            Expansion::Closed => Expansion::Open,
            Expansion::Open => Expansion::Closed,
        };
    }

    pub fn status_of(&self, row: &Row) -> Status {
        self.snapshot.as_ref().map_or(Status::Unknown, |snapshot| Status::of(row, snapshot.taken_at))
    }

    /// Over all agents, whatever the filter.
    pub fn count(&self, status: Status) -> usize {
        self.rows().iter().filter(|row| self.status_of(row) == status).count()
    }

    pub fn axis(&self) -> Option<Axis> {
        Some(Axis { range: self.range, now: self.snapshot.as_ref()?.taken_at })
    }

    /// With only the agents that the filter lets through.
    pub fn shown_snapshot(&self) -> Option<Snapshot> {
        Some(Snapshot { rows: self.shown_rows(), ..self.snapshot.clone()? })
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
        self.snapshot.as_ref().is_some_and(|snapshot| self.filter.matches(row, snapshot.taken_at))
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
        self.order.sort(&mut snapshot.rows, snapshot.taken_at);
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
