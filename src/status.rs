//! Whether an agent works or waits. This is a guess from file activity and CPU use.

#[cfg(test)]
mod tests;

use std::time::{Duration, SystemTime};

use crate::monitor::Row;
use crate::sessions::Turn;

/// An agent that wrote a line this recently is still at it.
const FRESH: Duration = Duration::from_secs(60);
/// A tool or a build can run long without any new line.
const BUSY_CPU_PERCENT: f32 = 10.0;
pub const IDLE_AFTER: Duration = Duration::from_secs(15 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    /// It is probably the user's turn, or a permission is asked for.
    Waiting,
    Working,
    /// Waiting for a long time.
    Idle,
    Unknown,
}

impl Status {
    pub const ALL: [Self; 4] = [Self::Waiting, Self::Working, Self::Idle, Self::Unknown];

    pub fn name(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Working => "working",
            Self::Idle => "idle",
            Self::Unknown => "unknown",
        }
    }

    /// The next filter: all, then each status, then all again.
    pub fn after(shown: Option<Self>) -> Option<Self> {
        let Some(shown) = shown else { return Some(Self::ALL[0]) };
        let position = Self::ALL.iter().position(|status| *status == shown)?;
        Self::ALL.get(position + 1).copied()
    }

    pub fn of(row: &Row, now: SystemTime) -> Self {
        let Some(silence) = silence(row, now) else { return Self::Unknown };
        let turn = row.session.as_ref().and_then(|session| session.activity.turn);
        let is_busy = silence <= FRESH || row.agent.cpu_percent >= BUSY_CPU_PERCENT;
        match turn {
            Some(Turn::Agent) | None if is_busy => Self::Working,
            _ if silence >= IDLE_AFTER => Self::Idle,
            _ => Self::Waiting,
        }
    }
}

/// Time since the last line of the session.
pub fn silence(row: &Row, now: SystemTime) -> Option<Duration> {
    let last_activity = row.session.as_ref()?.last_activity?;
    Some(now.duration_since(last_activity).unwrap_or_default())
}
