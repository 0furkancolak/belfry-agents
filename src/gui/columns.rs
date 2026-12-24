//! Columns of the agent list, and which of them fit into the window.

#[cfg(test)]
mod tests;

use crate::table;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Column {
    Agent,
    Folder,
    Memory,
    Cpu,
    Running,
    Tokens,
    Input,
    Cached,
    Output,
    Subagents,
    LastActivity,
    Pid,
    Session,
}

pub const GAP: f32 = 12.0;
/// Room for a readable path. The less important columns only appear next to a folder this wide.
const COMFORTABLE_FOLDER_WIDTH: f32 = 210.0;

impl Column {
    /// In the order on screen.
    pub const ALL: [Self; 13] = [
        Self::Agent,
        Self::Folder,
        Self::Memory,
        Self::Cpu,
        Self::Running,
        Self::Tokens,
        Self::Input,
        Self::Cached,
        Self::Output,
        Self::Subagents,
        Self::LastActivity,
        Self::Pid,
        Self::Session,
    ];

    /// The last ones are the first to disappear in a narrow window.
    const MOST_IMPORTANT_FIRST: [Self; 13] = [
        Self::Folder,
        Self::Memory,
        Self::Agent,
        Self::Cpu,
        Self::LastActivity,
        Self::Tokens,
        Self::Running,
        Self::Output,
        Self::Input,
        Self::Cached,
        Self::Subagents,
        Self::Pid,
        Self::Session,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Agent => "Agent",
            Self::Folder => "Folder",
            Self::Memory => "Memory",
            Self::Cpu => "CPU",
            Self::Running => "Running",
            Self::Tokens => "Tokens",
            Self::Input => "Input",
            Self::Cached => "Cached",
            Self::Output => "Output",
            Self::Subagents => "Subagents",
            Self::LastActivity => "Last activity",
            Self::Pid => "PID",
            Self::Session => "Session",
        }
    }

    pub fn explanation(self) -> &'static str {
        match self {
            Self::Agent => "Program of the agent",
            Self::Folder => "Folder the agent works in",
            Self::Memory => "Memory with all child processes. The bar compares it with the largest agent.",
            Self::Cpu => "CPU with all child processes. A full bar is one core.",
            Self::Running => "Time since the process started",
            Self::Tokens => "All tokens of the session: input, cached and output",
            Self::Input => "Input tokens that did not come from the cache",
            Self::Cached => "Input tokens read from the cache",
            Self::Output => "Output tokens",
            Self::Subagents => "Tokens used by subagents, included in the total",
            Self::LastActivity => "Time since the last entry of the session",
            Self::Pid => "Process ID",
            Self::Session => "How the session was found",
        }
    }

    /// In pixels. The folder gets the remaining room, but never less than this.
    pub fn width(self) -> f32 {
        match self {
            Self::Folder => 120.0,
            Self::Memory => 108.0,
            Self::Cpu => 98.0,
            Self::LastActivity => 100.0,
            Self::Session | Self::Subagents => 88.0,
            Self::Pid => 60.0,
            Self::Agent | Self::Running | Self::Tokens | Self::Input | Self::Cached | Self::Output => 72.0,
        }
    }

    /// Width of the folder when this column is the last one that fits.
    fn folder_width_beside(self) -> f32 {
        match self {
            Self::Folder | Self::Memory | Self::Agent | Self::Cpu | Self::LastActivity | Self::Tokens => {
                Self::Folder.width()
            }
            _ => COMFORTABLE_FOLDER_WIDTH,
        }
    }

    /// The column of the terminal views with the same text.
    pub fn terminal_column(self) -> Option<table::Column> {
        Some(match self {
            Self::Tokens => return None,
            Self::Agent => table::Column::Agent,
            Self::Folder => table::Column::Folder,
            Self::Memory => table::Column::Memory,
            Self::Cpu => table::Column::Cpu,
            Self::Running => table::Column::Running,
            Self::Input => table::Column::Input,
            Self::Cached => table::Column::Cached,
            Self::Output => table::Column::Output,
            Self::Subagents => table::Column::Subagents,
            Self::LastActivity => table::Column::LastActivity,
            Self::Pid => table::Column::Pid,
            Self::Session => table::Column::Session,
        })
    }
}

/// The most important columns that fit, in the order on screen.
pub fn fit(available: f32) -> Vec<Column> {
    let mut others = 0.0;
    let fits = |column: &Column| {
        if *column != Column::Folder {
            others += GAP + column.width();
        }
        others + column.folder_width_beside() <= available
    };
    let kept: Vec<Column> = Column::MOST_IMPORTANT_FIRST.into_iter().take_while(fits).collect();
    Column::ALL.into_iter().filter(|column| kept.contains(column)).collect()
}
