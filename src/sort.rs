//! Order of the table rows.

#[cfg(test)]
mod tests;

use std::cmp::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::monitor::Row;
use crate::sessions::{MatchKind, TokenTotals};
use crate::status::Status;
use crate::table::{Column, tool_name};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Ascending,
    Descending,
}

impl Direction {
    fn reversed(self) -> Self {
        match self {
            Self::Ascending => Self::Descending,
            Self::Descending => Self::Ascending,
        }
    }

    fn apply(self, order: Ordering) -> Ordering {
        match self {
            Self::Ascending => order,
            Self::Descending => order.reverse(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortOrder {
    pub column: Column,
    pub direction: Direction,
}

impl Default for SortOrder {
    fn default() -> Self {
        Self::starting_with(Column::Memory)
    }
}

impl SortOrder {
    /// Large numbers are interesting first, names are read from A to Z.
    fn starting_with(column: Column) -> Self {
        let direction = match column {
            Column::Agent | Column::Folder | Column::Session | Column::Pid | Column::Status => {
                Direction::Ascending
            }
            _ => Direction::Descending,
        };
        Self { column, direction }
    }

    /// The order after a click on a column title.
    pub fn after_choosing(self, column: Column) -> Self {
        if column == self.column {
            return Self { column, direction: self.direction.reversed() };
        }
        Self::starting_with(column)
    }

    /// Rows with unknown values stay at the end in both directions.
    pub fn sort(self, rows: &mut [Row], now: SystemTime) {
        let value = |row: &Row| sort_value(self.column, row, now);
        if self.column == Column::Status {
            // Many rows share a status. They must not change places whenever their memory does.
            rows.sort_by_key(|row| row.agent.pid);
        }
        rows.sort_by(|one, other| match (value(one), value(other)) {
            (Some(one), Some(other)) => self.direction.apply(one.cmp(&other)),
            (one, other) => other.is_some().cmp(&one.is_some()),
        });
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum SortValue {
    Number(u64),
    Text(String),
}

fn sort_value(column: Column, row: &Row, now: SystemTime) -> Option<SortValue> {
    let agent = &row.agent;
    let session = row.session.as_ref();
    let tokens = |part: fn(TokenTotals) -> u64| Some(part(session?.tokens?.total()));
    let number = match column {
        Column::Agent => return Some(SortValue::Text(tool_name(agent.tool).to_owned())),
        Column::Folder => {
            return Some(SortValue::Text(agent.folder.as_ref()?.to_string_lossy().into_owned()));
        }
        Column::Status => {
            Some(Status::of(row, now)).filter(|status| *status != Status::Unknown).map(|status| status as u64)
        }
        Column::Pid => Some(agent.pid.into()),
        Column::Memory => Some(agent.memory_bytes),
        Column::Cpu => Some((agent.cpu_percent * 1000.0) as u64),
        Column::Running => Some(agent.running_time.as_secs()),
        Column::Input => tokens(|tokens| tokens.input),
        Column::Cached => tokens(|tokens| tokens.cached),
        Column::Output => tokens(|tokens| tokens.output),
        Column::Subagents => row.subagent_tokens().map(TokenTotals::sum),
        Column::LastActivity => Some(session?.last_activity?.duration_since(UNIX_EPOCH).ok()?.as_secs()),
        Column::Session => session.map(|session| match session.matched_by {
            MatchKind::Exact => 0,
            MatchKind::Folder => 1,
        }),
    };
    number.map(SortValue::Number)
}
