//! Codex session ("rollout") lines. The format is undocumented, so anything unexpected is skipped.

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::Deserialize;

use super::ledger::{Author, TokenLedger};
use super::{LineHeader, SessionParser, TokenTotals};

/// Codex reports one running total. Recording it under one name replaces the previous one.
const RUNNING_TOTAL: &str = "total";

#[derive(Default)]
pub struct CodexParser {
    folder: Option<PathBuf>,
    last_activity: Option<SystemTime>,
    ledger: TokenLedger,
}

#[derive(Deserialize)]
struct Line<Payload> {
    payload: Payload,
}

#[derive(Deserialize)]
struct SessionMeta {
    cwd: PathBuf,
}

#[derive(Deserialize)]
struct TokenCount {
    info: TokenInfo,
}

#[derive(Deserialize)]
struct TokenInfo {
    /// Running total of the session, not of one reply.
    total_token_usage: Usage,
}

#[derive(Deserialize)]
struct Usage {
    /// Includes the cached part.
    input_tokens: u64,
    cached_input_tokens: Option<u64>,
    output_tokens: u64,
}

impl From<Usage> for TokenTotals {
    fn from(usage: Usage) -> Self {
        let cached = usage.cached_input_tokens.unwrap_or(0);
        Self { input: usage.input_tokens.saturating_sub(cached), cached, output: usage.output_tokens }
    }
}

impl SessionParser for CodexParser {
    fn read_line(&mut self, line: &[u8]) {
        let Ok(header) = serde_json::from_slice::<LineHeader>(line) else { return };
        self.last_activity = self.last_activity.max(header.time());
        match header.kind.as_str() {
            // A forked session repeats the header of the original after its own.
            "session_meta" if self.folder.is_none() => {
                self.folder = payload::<SessionMeta>(line).map(|meta| meta.cwd);
            }
            // Only token counts have this shape; other events fail to parse.
            "event_msg" => {
                if let Some(count) = payload::<TokenCount>(line) {
                    let total = count.info.total_token_usage.into();
                    self.ledger.record(RUNNING_TOTAL.to_owned(), Author::Main, total);
                }
            }
            _ => {}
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

fn payload<'a, Payload: Deserialize<'a>>(line: &'a [u8]) -> Option<Payload> {
    serde_json::from_slice::<Line<Payload>>(line).ok().map(|line| line.payload)
}
