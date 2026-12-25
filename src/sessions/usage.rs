//! Tokens per day from all recent session files, including sessions that have ended.

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan};

use super::files::{self, SessionFile};
use super::ledger::{self, ModelTokens, Reply};
use super::log::SessionLog;
use super::{SessionHomes, TokenTotals};
use crate::agents::Tool;

pub const DAYS: usize = 7;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayUsage {
    /// In the time zone of the system.
    pub date: Date,
    pub claude: TokenTotals,
    pub codex: TokenTotals,
    pub models: Vec<ModelTokens>,
}

impl DayUsage {
    pub fn total(&self) -> TokenTotals {
        self.claude.plus(self.codex)
    }
}

/// Oldest day first, today last.
pub type Usage = Vec<DayUsage>;

pub struct UsageReader {
    homes: SessionHomes,
    logs: HashMap<PathBuf, SessionLog>,
}

impl UsageReader {
    pub fn new(homes: SessionHomes) -> Self {
        Self { homes, logs: HashMap::new() }
    }

    pub fn read(&mut self, now: SystemTime, zone: &TimeZone) -> Usage {
        let today = date_of(now, zone).unwrap_or_default();
        let dates: Vec<Date> = (0..DAYS as i64).rev().map(|days| today.saturating_sub(days.days())).collect();
        let start = start_of(dates[0], zone);
        let claude = self.claude_files(start);
        let codex = self.codex_files(start);
        self.logs.retain(|path, _| claude.contains(path) || codex.contains(path));
        let claude = self.claude_replies(&claude);
        let codex = self.codex_replies(&codex);
        dates.into_iter().map(|date| day_usage(date, &claude, &codex, zone)).collect()
    }

    fn claude_files(&self, start: Duration) -> Vec<PathBuf> {
        let Some(home) = &self.homes.claude else { return Vec::new() };
        let sessions = files::claude_sessions(home).into_iter().filter(|file| file.modified >= start);
        let with_subagents = |file: SessionFile| {
            let subagents = files::claude_subagents(&file.path);
            std::iter::once(file.path).chain(subagents)
        };
        sessions.flat_map(with_subagents).collect()
    }

    fn codex_files(&self, start: Duration) -> Vec<PathBuf> {
        let Some(home) = &self.homes.codex else { return Vec::new() };
        let recent = files::codex_sessions(home).into_iter().filter(|file| file.modified >= start);
        recent.map(|file| file.path).collect()
    }

    /// A continued session can repeat the replies of the earlier one, so each ID counts once.
    fn claude_replies(&mut self, paths: &[PathBuf]) -> Vec<Reply> {
        paths.iter().for_each(|path| self.read_log(Tool::Claude, path));
        let logs = paths.iter().filter_map(|path| self.logs.get(path));
        let mut seen = HashSet::new();
        let replies = logs.flat_map(|log| log.ledger().replies());
        replies.filter(|(id, _)| seen.insert(*id)).map(|(_, reply)| reply.clone()).collect()
    }

    fn codex_replies(&mut self, paths: &[PathBuf]) -> Vec<Reply> {
        paths.iter().for_each(|path| self.read_log(Tool::Codex, path));
        let logs = paths.iter().filter_map(|path| self.logs.get(path));
        logs.flat_map(|log| log.ledger().replies()).map(|(_, reply)| reply.clone()).collect()
    }

    fn read_log(&mut self, tool: Tool, path: &Path) {
        self.logs
            .entry(path.to_owned())
            .or_insert_with(|| SessionLog::new(tool, path.to_owned()))
            .read_to_end();
    }
}

fn date_of(time: SystemTime, zone: &TimeZone) -> Option<Date> {
    Some(Timestamp::try_from(time).ok()?.to_zoned(zone.clone()).date())
}

/// Since the Unix epoch, like the change times of the files.
fn start_of(date: Date, zone: &TimeZone) -> Duration {
    let start = date.to_zoned(zone.clone()).ok().map(|start| SystemTime::from(start.timestamp()));
    start.and_then(|start| start.duration_since(UNIX_EPOCH).ok()).unwrap_or_default()
}

fn day_usage(date: Date, claude: &[Reply], codex: &[Reply], zone: &TimeZone) -> DayUsage {
    let of_this_day = |replies: &[Reply]| -> Vec<Reply> {
        let is_this_day =
            |reply: &&Reply| reply.origin.time.and_then(|time| date_of(time, zone)) == Some(date);
        replies.iter().filter(is_this_day).cloned().collect()
    };
    let (claude, codex) = (of_this_day(claude), of_this_day(codex));
    let sum = |replies: &[Reply]| {
        replies.iter().map(|reply| reply.tokens).fold(TokenTotals::default(), TokenTotals::plus)
    };
    DayUsage {
        date,
        claude: sum(&claude),
        codex: sum(&codex),
        models: ledger::sum_by_model(&[claude, codex].concat()),
    }
}
