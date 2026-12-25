//! Codex session ("rollout") lines. The format is undocumented, so anything unexpected is skipped.

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use serde::Deserialize;

use super::activity::{ActivityLog, Turn};
use super::ledger::{Author, Origin, Reply, TokenLedger};
use super::{LineHeader, SessionParser, TokenTotals, model_name};

#[derive(Default)]
pub struct CodexParser {
    folder: Option<PathBuf>,
    last_activity: Option<SystemTime>,
    /// Codex reports a running total. Each entry is what was added since the previous one.
    ledger: TokenLedger,
    running_total: TokenTotals,
    reports: usize,
    model: Option<Arc<str>>,
    activity: ActivityLog,
}

#[derive(Deserialize)]
struct Line<Payload> {
    payload: Payload,
}

#[derive(Deserialize)]
struct SessionMeta {
    cwd: PathBuf,
}

/// Written at the start of every turn.
#[derive(Deserialize)]
struct TurnContext {
    model: String,
}

#[derive(Deserialize)]
struct Event {
    #[serde(rename = "type")]
    kind: String,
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

impl CodexParser {
    fn read_event(&mut self, line: &[u8], time: Option<SystemTime>) {
        match payload::<Event>(line).as_ref().map(|event| event.kind.as_str()) {
            Some("task_started" | "user_message") => self.activity.set_turn(Turn::Agent),
            Some("task_complete" | "turn_aborted") => self.activity.set_turn(Turn::User),
            _ => {}
        }
        // Only token counts have this shape; other events fail to parse.
        if let Some(count) = payload::<TokenCount>(line) {
            self.record_total(count.info.total_token_usage.into(), time);
        }
    }

    fn record_total(&mut self, total: TokenTotals, time: Option<SystemTime>) {
        let added = total.minus(self.running_total).unwrap_or_else(|| {
            // The total went down, so the count started over and only the new one is right.
            self.ledger.clear();
            total
        });
        let origin = Origin { model: self.model.clone(), time };
        self.reports += 1;
        self.running_total = total;
        self.ledger
            .record_reply(self.reports.to_string(), Reply { author: Author::Main, tokens: added, origin });
    }
}

impl SessionParser for CodexParser {
    fn read_line(&mut self, line: &[u8]) {
        let Ok(header) = serde_json::from_slice::<LineHeader>(line) else { return };
        let time = header.time();
        self.last_activity = self.last_activity.max(time);
        if let Some(time) = time {
            self.activity.saw_line(time);
        }
        match header.kind.as_str() {
            // A forked session repeats the header of the original after its own.
            "session_meta" if self.folder.is_none() => {
                self.folder = payload::<SessionMeta>(line).map(|meta| meta.cwd);
            }
            "turn_context" => {
                if let Some(context) = payload::<TurnContext>(line) {
                    self.model = model_name(&context.model);
                }
            }
            "event_msg" => self.read_event(line, time),
            _ => {}
        }
    }

    fn folder(&self) -> Option<&Path> {
        self.folder.as_deref()
    }

    fn ledger(&self) -> &TokenLedger {
        &self.ledger
    }

    fn activity(&self) -> &ActivityLog {
        &self.activity
    }

    fn last_activity(&self) -> Option<SystemTime> {
        self.last_activity
    }
}

fn payload<'a, Payload: Deserialize<'a>>(line: &'a [u8]) -> Option<Payload> {
    serde_json::from_slice::<Line<Payload>>(line).ok().map(|line| line.payload)
}
