//! The snapshot as JSON, for other programs. Unknown values are `null`.

#[cfg(test)]
mod tests;

use std::path::Path;
use std::time::SystemTime;

use serde::Serialize;

use crate::groups::{self, FolderGroup};
use crate::monitor::{Row, Snapshot};
use crate::sessions::activity::RATE_TIME;
use crate::sessions::{MatchKind, Session, TokenTotals};
use crate::status::Status;
use crate::table::{self, MemoryLevel};

/// Changes when a field is renamed, removed or gets another meaning.
const FORMAT_VERSION: u32 = 1;

#[derive(Serialize)]
struct Report {
    version: u32,
    taken_at: String,
    memory: MemoryReport,
    agents: Vec<AgentReport>,
    folders: Vec<FolderReport>,
}

#[derive(Serialize)]
struct MemoryReport {
    agents_bytes: u64,
    physical_bytes: u64,
    warn_percent: u64,
    is_warning: bool,
}

#[derive(Serialize)]
struct AgentReport {
    tool: &'static str,
    pid: u32,
    folder: Option<String>,
    /// Including child processes and agents inside this one.
    memory_bytes: u64,
    cpu_percent: f64,
    running_seconds: u64,
    /// A guess: `working`, `waiting`, `idle` or `unknown`.
    status: &'static str,
    session: Option<SessionReport>,
}

#[derive(Serialize)]
struct SessionReport {
    id: String,
    matched_by: &'static str,
    last_activity: Option<String>,
    /// Input that was not cached and output, over the last five minutes.
    new_tokens_per_minute: f64,
    tokens: Option<TokensReport>,
    models: Vec<ModelReport>,
}

#[derive(Serialize)]
struct ModelReport {
    model: Option<String>,
    tokens: TokenTotals,
}

#[derive(Serialize)]
struct TokensReport {
    total: TokenTotals,
    main: TokenTotals,
    subagents: Option<TokenTotals>,
}

#[derive(Serialize)]
struct FolderReport {
    folder: Option<String>,
    agents: usize,
    agents_with_tokens: usize,
    memory_bytes: u64,
    cpu_percent: f64,
    tokens: Option<TokenTotals>,
}

pub fn render(snapshot: &Snapshot, warn_percent: u64) -> serde_json::Result<String> {
    serde_json::to_string_pretty(&Report {
        version: FORMAT_VERSION,
        taken_at: timestamp(snapshot.taken_at),
        memory: MemoryReport {
            agents_bytes: snapshot.agent_memory_bytes,
            physical_bytes: snapshot.physical_memory_bytes,
            warn_percent,
            is_warning: table::memory_level(snapshot, warn_percent) == MemoryLevel::Warning,
        },
        agents: snapshot.rows.iter().map(|row| describe_agent(row, snapshot.taken_at)).collect(),
        folders: groups::by_folder(&snapshot.rows).iter().map(describe_folder).collect(),
    })
}

fn describe_agent(row: &Row, now: SystemTime) -> AgentReport {
    let agent = &row.agent;
    AgentReport {
        tool: table::tool_name(agent.tool),
        pid: agent.pid,
        folder: agent.folder.as_deref().map(path_text),
        memory_bytes: agent.memory_bytes,
        cpu_percent: one_decimal(agent.cpu_percent),
        running_seconds: agent.running_time.as_secs(),
        status: Status::of(row, now).name(),
        session: row.session.as_ref().map(|session| describe_session(session, row, now)),
    }
}

fn describe_session(session: &Session, row: &Row, now: SystemTime) -> SessionReport {
    SessionReport {
        id: session.id.clone(),
        matched_by: match session.matched_by {
            MatchKind::Exact => "process_record",
            MatchKind::Folder => "folder_guess",
        },
        last_activity: session.last_activity.map(timestamp),
        new_tokens_per_minute: session.activity.token_rate(now, RATE_TIME).round(),
        tokens: session.tokens.map(|tokens| TokensReport {
            total: tokens.total(),
            main: tokens.main,
            subagents: row.subagent_tokens(),
        }),
        models: session
            .models
            .iter()
            .map(|used| ModelReport {
                model: used.model.as_ref().map(|name| name.to_string()),
                tokens: used.tokens,
            })
            .collect(),
    }
}

fn describe_folder(group: &FolderGroup) -> FolderReport {
    FolderReport {
        folder: group.folder.as_deref().map(path_text),
        agents: group.agents,
        agents_with_tokens: group.agents_with_tokens,
        memory_bytes: group.memory_bytes,
        cpu_percent: one_decimal(group.cpu_percent),
        tokens: group.tokens,
    }
}

fn path_text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn one_decimal(percent: f32) -> f64 {
    (f64::from(percent) * 10.0).round() / 10.0
}

fn timestamp(time: SystemTime) -> String {
    humantime::format_rfc3339_seconds(time).to_string()
}
