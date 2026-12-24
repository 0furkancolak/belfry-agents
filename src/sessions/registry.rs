//! Claude Code's own list of running processes: `sessions/<pid>.json` in its folder.
//!
//! Newer versions write it; it is as undocumented as the session files. Other files in that
//! folder can hold keys and are never opened.

#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::io::Read;
use std::path::Path;
use std::time::Duration;

use serde::Deserialize;

use super::tail::open_regular;
use crate::agents::Agent;

const MAX_RECORD_BYTES: u64 = 64 * 1024;
/// The operating system reports process start times in whole seconds.
const CLOCK_TOLERANCE: Duration = Duration::from_secs(2);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProcessRecord {
    pid: u32,
    session_id: String,
    /// Milliseconds since the Unix epoch.
    started_at: u64,
}

/// Session IDs by process ID.
pub fn recorded_sessions(claude_home: &Path, agents: &[&Agent]) -> HashMap<u32, String> {
    let folder = claude_home.join("sessions");
    agents
        .iter()
        .filter_map(|agent| {
            let record = read_record(&folder.join(format!("{}.json", agent.pid)))?;
            belongs_to(&record, agent).then_some((agent.pid, record.session_id))
        })
        .collect()
}

fn read_record(path: &Path) -> Option<ProcessRecord> {
    let mut content = Vec::new();
    open_regular(path).ok()?.take(MAX_RECORD_BYTES).read_to_end(&mut content).ok()?;
    serde_json::from_slice(&content).ok()
}

/// A crash leaves the record behind, and the system may give the same ID to a later process.
fn belongs_to(record: &ProcessRecord, agent: &Agent) -> bool {
    let recorded_start = Duration::from_millis(record.started_at);
    record.pid == agent.pid && recorded_start + CLOCK_TOLERANCE >= agent.started_at
}
