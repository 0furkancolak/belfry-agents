//! Token totals and last activity, read from the session files the agents write themselves.

pub mod activity;
mod claude;
mod codex;
mod file_identity;
mod files;
mod ledger;
mod log;
mod matching;
mod registry;
mod tail;
#[cfg(test)]
pub mod tests;
pub mod usage;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::agents::{Agent, Tool};
use activity::ActivityLog;
pub use activity::{Activity, Turn};
use files::SessionFile;
pub use ledger::ModelTokens;
use ledger::{Reply, TokenLedger};
use log::SessionLog;
use matching::MatchedFile;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct TokenTotals {
    /// Input that did not come from the cache.
    pub input: u64,
    pub cached: u64,
    pub output: u64,
}

impl TokenTotals {
    pub fn sum(self) -> u64 {
        self.input.saturating_add(self.cached).saturating_add(self.output)
    }

    /// `None` when any part would become negative.
    fn minus(self, other: Self) -> Option<Self> {
        Some(Self {
            input: self.input.checked_sub(other.input)?,
            cached: self.cached.checked_sub(other.cached)?,
            output: self.output.checked_sub(other.output)?,
        })
    }

    pub fn plus(self, other: Self) -> Self {
        Self {
            input: self.input.saturating_add(other.input),
            cached: self.cached.saturating_add(other.cached),
            output: self.output.saturating_add(other.output),
        }
    }
}

/// Everything a session used, split by who used it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SessionTokens {
    pub main: TokenTotals,
    pub subagents: TokenTotals,
}

impl SessionTokens {
    pub fn total(self) -> TokenTotals {
        self.main.plus(self.subagents)
    }
}

/// How certain it is that a session file belongs to a process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchKind {
    /// Claude Code's own process record names the session.
    Exact,
    /// The only active session file in the same folder.
    Folder,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    /// Name of the session file. Two processes can continue the same session.
    pub id: String,
    pub matched_by: MatchKind,
    pub tokens: Option<SessionTokens>,
    pub last_activity: Option<SystemTime>,
    pub activity: Activity,
    pub models: Vec<ModelTokens>,
}

/// Folders where the agents keep their files. `None` when it cannot be determined.
#[derive(Debug, Clone, Default)]
pub struct SessionHomes {
    pub claude: Option<PathBuf>,
    pub codex: Option<PathBuf>,
}

impl SessionHomes {
    pub fn from_environment() -> Self {
        Self { claude: home_of("CLAUDE_CONFIG_DIR", ".claude"), codex: home_of("CODEX_HOME", ".codex") }
    }
}

fn home_of(variable: &str, default_name: &str) -> Option<PathBuf> {
    let configured = std::env::var_os(variable).filter(|value| !value.is_empty());
    configured.map(PathBuf::from).or_else(|| Some(std::env::home_dir()?.join(default_name)))
}

/// What a log reveals about its session. Message text is never part of it.
trait SessionParser: Send {
    fn read_line(&mut self, line: &[u8]);
    fn folder(&self) -> Option<&Path>;
    fn ledger(&self) -> &TokenLedger;
    fn activity(&self) -> &ActivityLog;
    fn last_activity(&self) -> Option<SystemTime>;
}

/// Fields that both formats have on nearly every line.
#[derive(Deserialize)]
struct LineHeader {
    #[serde(rename = "type")]
    kind: String,
    timestamp: Option<String>,
}

impl LineHeader {
    fn time(&self) -> Option<SystemTime> {
        humantime::parse_rfc3339(self.timestamp.as_deref()?).ok()
    }
}

/// Model names come from files, so only short and plain ones are accepted.
fn model_name(name: &str) -> Option<Arc<str>> {
    const MAX_LENGTH: usize = 80;
    let is_plain = |character: char| character.is_ascii_alphanumeric() || "-._:/@[]".contains(character);
    let is_accepted = !name.is_empty() && name.len() <= MAX_LENGTH && name.chars().all(is_plain);
    is_accepted.then(|| name.into())
}

pub struct SessionStore {
    homes: SessionHomes,
    logs: HashMap<PathBuf, SessionLog>,
}

impl SessionStore {
    pub fn new(homes: SessionHomes) -> Self {
        Self { homes, logs: HashMap::new() }
    }

    /// Reads what was added since the last call and returns the sessions by process ID.
    pub fn sessions_of(&mut self, agents: &[Agent]) -> HashMap<u32, Session> {
        let mut sessions = self.claude_sessions(agents);
        sessions.extend(self.codex_sessions(agents));
        sessions
    }

    fn claude_sessions(&mut self, agents: &[Agent]) -> HashMap<u32, Session> {
        let agents = agents_of(Tool::Claude, agents);
        let Some(home) = self.homes.claude.as_deref().filter(|_| !agents.is_empty()) else {
            return HashMap::new();
        };
        let recorded = registry::recorded_sessions(home, &agents);
        let files = files::claude_sessions(home);
        self.match_and_read(Tool::Claude, &agents, &files, &recorded)
    }

    /// Codex keeps no process record that could name the session.
    fn codex_sessions(&mut self, agents: &[Agent]) -> HashMap<u32, Session> {
        let agents = agents_of(Tool::Codex, agents);
        let Some(home) = self.homes.codex.as_deref().filter(|_| !agents.is_empty()) else {
            return HashMap::new();
        };
        let files = files::codex_sessions(home);
        self.match_and_read(Tool::Codex, &agents, &files, &HashMap::new())
    }

    fn match_and_read(
        &mut self,
        tool: Tool,
        agents: &[&Agent],
        files: &[SessionFile],
        recorded: &HashMap<u32, String>,
    ) -> HashMap<u32, Session> {
        let folder_of = |path: &Path| self.log(tool, path).folder();
        let matches = matching::match_sessions(agents, files, recorded, folder_of);
        let mut in_use: HashSet<PathBuf> = files.iter().map(|file| file.path.clone()).collect();
        let mut sessions = HashMap::new();
        for (pid, found) in matches {
            let subagent_files = subagent_files_of(tool, &found.path);
            sessions.insert(pid, self.read_session(tool, &found, &subagent_files));
            in_use.extend(subagent_files);
        }
        self.logs.retain(|path, log| log.tool() != tool || in_use.contains(path));
        sessions
    }

    fn read_session(&mut self, tool: Tool, found: &MatchedFile, subagent_files: &[PathBuf]) -> Session {
        self.log(tool, &found.path).read_to_end();
        subagent_files.iter().for_each(|path| self.log(tool, path).read_to_end());
        let main = self.logs.get(&found.path);
        let subagents: Vec<&SessionLog> =
            subagent_files.iter().filter_map(|path| self.logs.get(path)).collect();
        let subagent_ledgers: Vec<&TokenLedger> = subagents.iter().map(|log| log.ledger()).collect();
        let replies =
            main.map(|main| ledger::unique_replies(main.ledger(), &subagent_ledgers)).unwrap_or_default();
        let logs = || main.into_iter().chain(subagents.iter().copied());
        Session {
            id: found.path.file_stem().unwrap_or_default().to_string_lossy().into_owned(),
            matched_by: found.matched_by,
            tokens: ledger::sum_by_author(&replies),
            last_activity: logs().filter_map(SessionLog::last_activity).max(),
            activity: Activity {
                spans: activity::join_spans(logs().map(SessionLog::activity)),
                token_minutes: activity::token_minutes(replies.iter().filter_map(new_tokens)),
                turn: main.and_then(|main| main.activity().turn()),
            },
            models: ledger::sum_by_model(&replies),
        }
    }

    fn log(&mut self, tool: Tool, path: &Path) -> &mut SessionLog {
        self.logs.entry(path.to_owned()).or_insert_with(|| SessionLog::new(tool, path.to_owned()))
    }
}

fn new_tokens(reply: &Reply) -> Option<(SystemTime, u64)> {
    Some((reply.origin.time?, reply.tokens.input.saturating_add(reply.tokens.output)))
}

/// Codex writes its subagents as ordinary sessions that do not name their parent.
fn subagent_files_of(tool: Tool, session_file: &Path) -> Vec<PathBuf> {
    match tool {
        Tool::Claude => files::claude_subagents(session_file),
        Tool::Codex => Vec::new(),
    }
}

fn agents_of(tool: Tool, agents: &[Agent]) -> Vec<&Agent> {
    agents.iter().filter(|agent| agent.tool == tool).collect()
}
