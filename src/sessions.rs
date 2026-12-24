//! Token totals and last activity, read from the session files the agents write themselves.

mod claude;
mod codex;
mod files;
mod log;
mod matching;
mod registry;
mod tail;
#[cfg(test)]
pub mod tests;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::Deserialize;

use crate::agents::{Agent, Tool};
use files::SessionFile;
use log::SessionLog;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TokenTotals {
    /// Input that did not come from the cache.
    pub input: u64,
    pub cached: u64,
    pub output: u64,
}

impl TokenTotals {
    fn plus(self, other: Self) -> Self {
        Self {
            input: self.input.saturating_add(other.input),
            cached: self.cached.saturating_add(other.cached),
            output: self.output.saturating_add(other.output),
        }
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
    pub matched_by: MatchKind,
    pub tokens: Option<TokenTotals>,
    pub last_activity: Option<SystemTime>,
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
    fn tokens(&self) -> Option<TokenTotals>;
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
        self.forget_missing_files(tool, files);
        let folder_of = |path: &Path| self.log(tool, path).folder();
        let matches = matching::match_sessions(agents, files, recorded, folder_of);
        matches
            .into_iter()
            .map(|(pid, found)| (pid, self.log(tool, &found.path).session(found.matched_by)))
            .collect()
    }

    fn log(&mut self, tool: Tool, path: &Path) -> &mut SessionLog {
        self.logs.entry(path.to_owned()).or_insert_with(|| SessionLog::new(tool, path.to_owned()))
    }

    fn forget_missing_files(&mut self, tool: Tool, files: &[SessionFile]) {
        let present: HashSet<&Path> = files.iter().map(|file| file.path.as_path()).collect();
        self.logs.retain(|path, log| log.tool() != tool || present.contains(path.as_path()));
    }
}

fn agents_of(tool: Tool, agents: &[Agent]) -> Vec<&Agent> {
    agents.iter().filter(|agent| agent.tool == tool).collect()
}
