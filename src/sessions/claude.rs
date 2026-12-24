//! Claude Code session lines. The format is undocumented, so anything unexpected is skipped.

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::Deserialize;

use super::ledger::{Author, TokenLedger};
use super::{LineHeader, SessionParser, TokenTotals};

#[derive(Default)]
pub struct ClaudeParser {
    folder: Option<PathBuf>,
    last_activity: Option<SystemTime>,
    /// One reply is written as several lines that repeat its usage.
    ledger: TokenLedger,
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
    message: Reply,
}

#[derive(Deserialize)]
struct Reply {
    id: String,
    usage: Usage,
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

impl SessionParser for ClaudeParser {
    fn read_line(&mut self, line: &[u8]) {
        let Ok(header) = serde_json::from_slice::<LineHeader>(line) else { return };
        self.last_activity = self.last_activity.max(header.time());
        if self.folder.is_none() {
            self.folder = serde_json::from_slice::<FolderLine>(line).ok().map(|line| line.cwd);
        }
        if header.kind == "assistant"
            && let Ok(ReplyLine { is_sidechain, message }) = serde_json::from_slice(line)
        {
            let author = if is_sidechain == Some(true) { Author::Subagent } else { Author::Main };
            self.ledger.record(message.id, author, message.usage.into());
        }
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
