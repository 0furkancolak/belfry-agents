//! Table content shared by the plain and the live view.

pub mod layout;
#[cfg(test)]
pub mod tests;

use std::path::PathBuf;
use std::time::SystemTime;

use unicode_width::UnicodeWidthStr;

use crate::agents::Tool;
use crate::format::{self, UNKNOWN};
use crate::monitor::{Row, Snapshot};
use crate::sessions::{MatchKind, TokenTotals};
use crate::status::Status;

pub const NO_AGENTS: &str = "No running Claude Code or Codex process found.";

/// Follows every value from a session that was only matched by its folder.
pub const GUESS_MARK: char = '?';

/// Where the text of a column is aligned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Column {
    Agent,
    Pid,
    Memory,
    Cpu,
    Running,
    Input,
    Cached,
    Output,
    Subagents,
    Status,
    LastActivity,
    Session,
    Folder,
}

impl Column {
    /// The folder comes last because its length varies most.
    pub const ALL: [Self; 13] = [
        Self::Agent,
        Self::Pid,
        Self::Memory,
        Self::Cpu,
        Self::Running,
        Self::Input,
        Self::Cached,
        Self::Output,
        Self::Subagents,
        Self::Status,
        Self::LastActivity,
        Self::Session,
        Self::Folder,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Agent => "AGENT",
            Self::Pid => "PID",
            Self::Memory => "MEMORY",
            Self::Cpu => "CPU",
            Self::Running => "RUNNING",
            Self::Input => "INPUT",
            Self::Cached => "CACHED",
            Self::Output => "OUTPUT",
            Self::Subagents => "SUBAGENTS",
            Self::Status => "STATUS",
            Self::LastActivity => "LAST ACTIVITY",
            Self::Session => "SESSION",
            Self::Folder => "FOLDER",
        }
    }

    pub fn side(self) -> Side {
        match self {
            Self::Agent | Self::Status | Self::Session | Self::Folder => Side::Left,
            _ => Side::Right,
        }
    }
}

/// One text for each of `Column::ALL`, in that order.
pub type Cells = [String; Column::ALL.len()];

/// What is needed besides the row itself to write it as text.
struct TextContext {
    now: SystemTime,
    home: Option<PathBuf>,
}

impl TextContext {
    fn of(snapshot: &Snapshot) -> Self {
        Self { now: snapshot.taken_at, home: std::env::home_dir() }
    }
}

fn cells(row: &Row, context: &TextContext) -> Cells {
    Column::ALL.map(|column| cell(column, row, context))
}

fn cell(column: Column, row: &Row, context: &TextContext) -> String {
    let agent = &row.agent;
    match column {
        Column::Agent => tool_name(agent.tool).to_owned(),
        Column::Pid => agent.pid.to_string(),
        Column::Memory => format::bytes(agent.memory_bytes),
        Column::Cpu => format!("{:.1}%", agent.cpu_percent),
        Column::Running => format::duration(agent.running_time),
        Column::Input => token_cell(row, |tokens| tokens.input),
        Column::Cached => token_cell(row, |tokens| tokens.cached),
        Column::Output => token_cell(row, |tokens| tokens.output),
        Column::Subagents => {
            session_value(row, row.subagent_tokens().map(|tokens| format::token_count(tokens.sum())))
        }
        Column::Status => status_cell(Status::of(row, context.now), row),
        Column::LastActivity => {
            let time = row.session.as_ref().and_then(|session| session.last_activity);
            session_value(row, time.map(|time| format::time_ago(time, context.now)))
        }
        Column::Session => match_name(row.session.as_ref().map(|session| session.matched_by)).to_owned(),
        Column::Folder => {
            or_unknown(agent.folder.as_deref().map(|folder| format::folder(folder, context.home.as_deref())))
        }
    }
}

fn status_cell(status: Status, row: &Row) -> String {
    session_value(row, (status != Status::Unknown).then(|| status.name().to_owned()))
}

fn token_cell(row: &Row, part: impl Fn(TokenTotals) -> u64) -> String {
    let tokens = row.session.as_ref().and_then(|session| session.tokens);
    session_value(row, tokens.map(|tokens| format::token_count(part(tokens.total()))))
}

/// The `SESSION` column can be hidden, so the value itself says when it is a guess.
fn session_value(row: &Row, text: Option<String>) -> String {
    let marked = text.map(|text| if row.is_guessed() { format!("{text}{GUESS_MARK}") } else { text });
    or_unknown(marked)
}

pub fn has_guessed_session(snapshot: &Snapshot) -> bool {
    snapshot.rows.iter().any(Row::is_guessed)
}

pub fn or_unknown(text: Option<String>) -> String {
    text.unwrap_or_else(|| UNKNOWN.to_owned())
}

pub fn tool_name(tool: Tool) -> &'static str {
    match tool {
        Tool::Claude => "claude",
        Tool::Codex => "codex",
    }
}

fn match_name(matched_by: Option<MatchKind>) -> &'static str {
    match matched_by {
        Some(MatchKind::Exact) => "exact",
        Some(MatchKind::Folder) => "by folder",
        None => UNKNOWN,
    }
}

/// The titles followed by one line for each agent.
pub fn lines(snapshot: &Snapshot) -> Vec<Cells> {
    let context = TextContext::of(snapshot);
    let titles = Column::ALL.map(|column| column.title().to_owned());
    std::iter::once(titles).chain(snapshot.rows.iter().map(|row| cells(row, &context))).collect()
}

/// Counted in terminal cells, because some characters take two.
pub fn column_widths(lines: &[Cells]) -> [usize; Column::ALL.len()] {
    std::array::from_fn(|column| lines.iter().map(|line| line[column].width()).max().unwrap_or(0))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryLevel {
    Normal,
    Warning,
}

pub fn memory_level(snapshot: &Snapshot, warn_percent: u64) -> MemoryLevel {
    let used = u128::from(snapshot.agent_memory_bytes) * 100;
    let limit = u128::from(snapshot.physical_memory_bytes) * u128::from(warn_percent);
    if used > 0 && used >= limit { MemoryLevel::Warning } else { MemoryLevel::Normal }
}

pub fn total_line(snapshot: &Snapshot, warn_percent: u64) -> String {
    let used = snapshot.agent_memory_bytes;
    let physical = snapshot.physical_memory_bytes;
    let percent = used as f64 * 100.0 / physical.max(1) as f64;
    let total = format!("Total {} of {} ({percent:.1}%)", format::bytes(used), format::bytes(physical));
    match memory_level(snapshot, warn_percent) {
        MemoryLevel::Normal => total,
        MemoryLevel::Warning => format!("WARNING: {total} is at or above the {warn_percent}% threshold"),
    }
}
