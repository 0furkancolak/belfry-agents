//! When a session was active, judged only by the times and kinds of its lines.

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// A model or a tool can work this long without writing a line.
const LONGEST_SILENCE_AT_WORK: Duration = Duration::from_secs(5 * 60);
/// Bookkeeping lines follow the end of a turn within this time.
const AFTERMATH: Duration = Duration::from_secs(10);
/// Older spans are dropped, so memory use stays bounded.
const MAX_SPANS: usize = 5000;
/// Long enough to bridge the pauses between replies.
pub const RATE_TIME: Duration = Duration::from_secs(5 * 60);
/// How far back the views can look.
pub const VISIBLE_PAST: Duration = Duration::from_secs(24 * 60 * 60);
pub const MINUTE: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: SystemTime,
    pub end: SystemTime,
}

/// Whose move it is, as far as the last line tells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turn {
    Agent,
    User,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenMinute {
    pub start: SystemTime,
    /// Input that was not cached, and output.
    pub new_tokens: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Activity {
    /// In order and without overlaps.
    pub spans: Vec<Span>,
    pub token_minutes: Vec<TokenMinute>,
    pub turn: Option<Turn>,
}

impl Activity {
    /// New tokens per minute over the given time before now.
    pub fn token_rate(&self, now: SystemTime, over: Duration) -> f64 {
        let start = now.checked_sub(over).unwrap_or(UNIX_EPOCH);
        let recent = self.token_minutes.iter().rev().take_while(|minute| minute.start >= start);
        let sum: u64 = recent.map(|minute| minute.new_tokens).fold(0, u64::saturating_add);
        sum as f64 / (over.as_secs_f64() / MINUTE.as_secs_f64())
    }
}

/// Collects the lines of one file.
#[derive(Debug, Default)]
pub struct ActivityLog {
    spans: Vec<Span>,
    turn: Option<Turn>,
}

impl ActivityLog {
    /// A long pause belongs to the work only while it was the agent's turn.
    pub fn saw_line(&mut self, time: SystemTime) {
        let longest_pause = match self.turn {
            Some(Turn::Agent) => LONGEST_SILENCE_AT_WORK,
            Some(Turn::User) | None => AFTERMATH,
        };
        if let Some(last) = self.spans.last_mut() {
            let is_connected = match time.duration_since(last.end) {
                Ok(pause) => pause <= longest_pause,
                Err(_) => true,
            };
            if is_connected {
                last.end = last.end.max(time);
                return;
            }
        }
        if self.spans.len() == MAX_SPANS {
            self.spans.remove(0);
        }
        self.spans.push(Span { start: time, end: time });
    }

    pub fn set_turn(&mut self, turn: Turn) {
        self.turn = Some(turn);
    }

    pub fn turn(&self) -> Option<Turn> {
        self.turn
    }
}

/// Joins the spans of a session and its subagents and drops what no view shows.
pub fn join_spans<'a>(logs: impl Iterator<Item = &'a ActivityLog>) -> Vec<Span> {
    let mut spans: Vec<Span> = logs.flat_map(|log| &log.spans).copied().collect();
    spans.sort_by_key(|span| span.start);
    let mut joined: Vec<Span> = Vec::new();
    for span in spans {
        match joined.last_mut() {
            Some(last) if span.start <= last.end => last.end = last.end.max(span.end),
            _ => joined.push(span),
        }
    }
    let oldest = joined.last().and_then(|last| last.end.checked_sub(VISIBLE_PAST));
    joined.retain(|span| oldest.is_none_or(|oldest| span.end >= oldest));
    joined
}

pub fn token_minutes(replies: impl Iterator<Item = (SystemTime, u64)>) -> Vec<TokenMinute> {
    let mut minutes: BTreeMap<u64, u64> = BTreeMap::new();
    for (time, new_tokens) in replies {
        let Ok(since_epoch) = time.duration_since(UNIX_EPOCH) else { continue };
        let sum = minutes.entry(since_epoch.as_secs() / MINUTE.as_secs()).or_default();
        *sum = sum.saturating_add(new_tokens);
    }
    let past = VISIBLE_PAST.as_secs() / MINUTE.as_secs();
    let oldest = minutes.last_key_value().map_or(0, |(latest, _)| latest.saturating_sub(past));
    let recent = minutes.split_off(&oldest);
    let start_of = |minute: u64| UNIX_EPOCH + Duration::from_secs(minute * MINUTE.as_secs());
    recent
        .into_iter()
        .map(|(minute, new_tokens)| TokenMinute { start: start_of(minute), new_tokens })
        .collect()
}
