//! Claude Code session lines. The format is undocumented, so anything unexpected is skipped.

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::Deserialize;
use serde_json::Value;

use super::activity::{ActivityLog, Turn};
use super::ledger::{Author, Origin, Reply, TokenLedger};
use super::{LineHeader, SessionParser, TokenTotals, model_name};

#[derive(Default)]
pub struct ClaudeParser {
    folder: Option<PathBuf>,
    last_activity: Option<SystemTime>,
    /// One reply is written as several lines that repeat its usage.
    ledger: TokenLedger,
    activity: ActivityLog,
}

#[derive(Deserialize)]
struct FolderLine {
    cwd: PathBuf,
}

#[derive(Deserialize)]
struct ReplyLine {
    /// Older versions write subagents into the main file and mark their lines.
    #[serde(rename = "isSidechain")]
    is_sidechain: Option<bool>,
    message: Message,
}

#[derive(Deserialize)]
struct Message {
    id: String,
    usage: Usage,
    /// Of any type, so that a change here cannot hide the usage.
    #[serde(default)]
    model: Value,
    #[serde(default)]
    stop_reason: Value,
}

impl Message {
    /// Without one of these reasons the agent goes on with a tool or with more text.
    fn ends_the_turn(&self) -> bool {
        matches!(self.stop_reason.as_str(), Some("end_turn" | "stop_sequence" | "max_tokens" | "refusal"))
    }
}

/// A prompt or the result of a tool. Its text is not read.
#[derive(Deserialize)]
struct UserLine {
    #[serde(rename = "isSidechain")]
    is_sidechain: Option<bool>,
    #[serde(rename = "isMeta")]
    is_meta: Option<bool>,
}

#[derive(Deserialize)]
struct Usage {
    input_tokens: u64,
    output_tokens: u64,
    cache_creation_input_tokens: Option<u64>,
    cache_read_input_tokens: Option<u64>,
}

impl From<Usage> for TokenTotals {
    fn from(usage: Usage) -> Self {
        Self {
            input: usage.input_tokens.saturating_add(usage.cache_creation_input_tokens.unwrap_or(0)),
            cached: usage.cache_read_input_tokens.unwrap_or(0),
            output: usage.output_tokens,
        }
    }
}

impl ClaudeParser {
    fn read_reply(&mut self, line: &[u8], time: Option<SystemTime>) {
        let Ok(ReplyLine { is_sidechain, message }) = serde_json::from_slice(line) else { return };
        let author = if is_sidechain == Some(true) { Author::Subagent } else { Author::Main };
        if author == Author::Main {
            self.activity.set_turn(if message.ends_the_turn() { Turn::User } else { Turn::Agent });
        }
        let origin = Origin { model: message.model.as_str().and_then(model_name), time };
        self.ledger.record_reply(message.id, Reply { author, tokens: message.usage.into(), origin });
    }

    fn read_user_line(&mut self, line: &[u8]) {
        let Ok(line) = serde_json::from_slice::<UserLine>(line) else { return };
        if line.is_sidechain != Some(true) && line.is_meta != Some(true) {
            self.activity.set_turn(Turn::Agent);
        }
    }
}

impl SessionParser for ClaudeParser {
    fn read_line(&mut self, line: &[u8]) {
        let Ok(header) = serde_json::from_slice::<LineHeader>(line) else { return };
        let time = header.time();
        self.last_activity = self.last_activity.max(time);
        if let Some(time) = time {
            self.activity.saw_line(time);
        }
        if self.folder.is_none() {
            self.folder = serde_json::from_slice::<FolderLine>(line).ok().map(|line| line.cwd);
        }
        match header.kind.as_str() {
            "assistant" => self.read_reply(line, time),
            "user" => self.read_user_line(line),
            _ => {}
        }
    }

    fn activity(&self) -> &ActivityLog {
        &self.activity
    }

    fn folder(&self) -> Option<&Path> {
        self.folder.as_deref()
    }

    fn ledger(&self) -> &TokenLedger {
        &self.ledger
    }

    fn last_activity(&self) -> Option<SystemTime> {
        self.last_activity
    }
}
