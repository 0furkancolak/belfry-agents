//! Limits the user set, and which agents are over them.

#[cfg(test)]
mod tests;

use std::time::Duration;

use crate::format;
use crate::monitor::{Row, Snapshot};
use crate::settings::AlertSettings;
use crate::status::{Status, silence};
use crate::table::{self, MemoryLevel};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AlertKind {
    Memory,
    Idle,
    SessionTokens,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alert {
    pub kind: AlertKind,
    /// `None` when all agents together caused it.
    pub process: Option<(u32, Duration)>,
    pub text: String,
}

impl Alert {
    fn about(kind: AlertKind, row: &Row, text: &str) -> Self {
        let folder = row.agent.folder.as_deref().map(|folder| format::folder(folder, None));
        let name = folder.as_deref().map_or(table::tool_name(row.agent.tool), format::last_part);
        Self {
            kind,
            process: Some((row.agent.pid, row.agent.started_at)),
            text: format!("{name} ({}): {text}", row.agent.pid),
        }
    }
}

pub fn active(snapshot: &Snapshot, warn_percent: u64, settings: &AlertSettings) -> Vec<Alert> {
    let mut alerts = Vec::new();
    if table::memory_level(snapshot, warn_percent) == MemoryLevel::Warning {
        let used = format::bytes(snapshot.agent_memory_bytes);
        let text = format!("Agents use {used}, at or above {warn_percent}% of the memory");
        alerts.push(Alert { kind: AlertKind::Memory, process: None, text });
    }
    for row in &snapshot.rows {
        alerts.extend(idle_alert(row, snapshot, settings));
        alerts.extend(token_alert(row, settings));
    }
    alerts
}

fn idle_alert(row: &Row, snapshot: &Snapshot, settings: &AlertSettings) -> Option<Alert> {
    let silence = silence(row, snapshot.taken_at)?;
    let is_idle =
        Status::of(row, snapshot.taken_at) != Status::Working && silence >= settings.idle_after()?;
    is_idle.then(|| Alert::about(AlertKind::Idle, row, &format!("idle for {}", format::duration(silence))))
}

fn token_alert(row: &Row, settings: &AlertSettings) -> Option<Alert> {
    let limit = settings.session_tokens?;
    let used = row.session.as_ref()?.tokens?.total().sum();
    let text = format!("{} tokens, the limit is {}", format::token_count(used), format::token_count(limit));
    (used >= limit).then(|| Alert::about(AlertKind::SessionTokens, row, &text))
}
