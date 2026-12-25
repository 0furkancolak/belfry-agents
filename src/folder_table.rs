//! Table content for one line per folder.

use std::path::Path;

use crate::format;
use crate::groups::{self, FolderGroup};
use crate::monitor::Snapshot;
use crate::sessions::TokenTotals;
use crate::table::{GUESS_MARK, Side, or_unknown};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderColumn {
    Agents,
    Memory,
    Cpu,
    Input,
    Cached,
    Output,
    /// How many of the agents the token sums include.
    Known,
    Folder,
}

impl FolderColumn {
    pub const ALL: [Self; 8] = [
        Self::Agents,
        Self::Memory,
        Self::Cpu,
        Self::Input,
        Self::Cached,
        Self::Output,
        Self::Known,
        Self::Folder,
    ];

    fn title(self) -> &'static str {
        match self {
            Self::Agents => "AGENTS",
            Self::Memory => "MEMORY",
            Self::Cpu => "CPU",
            Self::Input => "INPUT",
            Self::Cached => "CACHED",
            Self::Output => "OUTPUT",
            Self::Known => "KNOWN",
            Self::Folder => "FOLDER",
        }
    }

    pub fn side(self) -> Side {
        match self {
            Self::Folder => Side::Left,
            _ => Side::Right,
        }
    }
}

/// The titles followed by one line for each folder.
pub fn lines(snapshot: &Snapshot) -> Vec<Vec<String>> {
    let home = std::env::home_dir();
    let titles = FolderColumn::ALL.map(|column| column.title().to_owned()).to_vec();
    let groups = groups::by_folder(&snapshot.rows);
    let cells =
        |group: &FolderGroup| FolderColumn::ALL.map(|column| cell(column, group, home.as_deref())).to_vec();
    std::iter::once(titles).chain(groups.iter().map(cells)).collect()
}

fn cell(column: FolderColumn, group: &FolderGroup, home: Option<&Path>) -> String {
    match column {
        FolderColumn::Agents => group.agents.to_string(),
        FolderColumn::Memory => format::bytes(group.memory_bytes),
        FolderColumn::Cpu => format!("{:.1}%", group.cpu_percent),
        FolderColumn::Input => token_cell(group, |tokens| tokens.input),
        FolderColumn::Cached => token_cell(group, |tokens| tokens.cached),
        FolderColumn::Output => token_cell(group, |tokens| tokens.output),
        FolderColumn::Known => format!("{} of {}", group.agents_with_tokens, group.agents),
        FolderColumn::Folder => folder_name(group, home),
    }
}

pub fn folder_name(group: &FolderGroup, home: Option<&Path>) -> String {
    or_unknown(group.folder.as_deref().map(|folder| format::folder(folder, home)))
}

fn token_cell(group: &FolderGroup, part: impl Fn(TokenTotals) -> u64) -> String {
    let count = group.tokens.map(|tokens| format::token_count(part(tokens)));
    or_unknown(count.map(|text| if group.has_guess { format!("{text}{GUESS_MARK}") } else { text }))
}
