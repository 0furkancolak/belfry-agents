//! Sums over all agents, for the readouts at the top.

#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::time::SystemTime;

use crate::agents::Tool;
use crate::groups;
use crate::monitor::Row;
use crate::sessions::activity::RATE_TIME;
use crate::sessions::{ModelTokens, Session};

#[derive(Debug, Default, PartialEq)]
pub struct Totals {
    pub claude_agents: usize,
    pub codex_agents: usize,
    pub cpu_percent: f32,
    /// Sum of the known sessions, `None` without any.
    pub tokens: Option<u64>,
    pub agents_with_tokens: usize,
    pub has_guess: bool,
    /// By model, over all known sessions.
    pub models: Vec<ModelTokens>,
    pub new_tokens_per_minute: f64,
}

impl Totals {
    /// Every process and every session counts once.
    pub fn of(rows: &[Row], now: SystemTime) -> Self {
        let count = |tool: Tool| rows.iter().filter(|row| row.agent.tool == tool).count();
        let mut totals =
            Self { claude_agents: count(Tool::Claude), codex_agents: count(Tool::Codex), ..Self::default() };
        for group in groups::by_folder(rows) {
            totals.cpu_percent += group.cpu_percent;
            totals.agents_with_tokens += group.agents_with_tokens;
            totals.has_guess |= group.has_guess;
            if let Some(tokens) = group.tokens {
                *totals.tokens.get_or_insert_default() += tokens.sum();
            }
        }
        for session in unique_sessions(rows) {
            totals.models.extend(session.models.iter().cloned());
            totals.new_tokens_per_minute += session.activity.token_rate(now, RATE_TIME);
        }
        totals
    }

    pub fn agents(&self) -> usize {
        self.claude_agents + self.codex_agents
    }
}

fn unique_sessions(rows: &[Row]) -> Vec<&Session> {
    let mut seen = HashSet::new();
    let sessions = rows.iter().filter_map(|row| row.session.as_ref());
    sessions.filter(|session| seen.insert(&session.id)).collect()
}
