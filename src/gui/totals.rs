//! Sums over all agents, for the cards at the top.

#[cfg(test)]
mod tests;

use crate::agents::Tool;
use crate::groups;
use crate::monitor::Row;

#[derive(Debug, Default, PartialEq)]
pub struct Totals {
    pub claude_agents: usize,
    pub codex_agents: usize,
    pub cpu_percent: f32,
    /// Sum of the known sessions, `None` without any.
    pub tokens: Option<u64>,
    pub agents_with_tokens: usize,
    pub has_guess: bool,
}

impl Totals {
    /// Every process and every session counts once.
    pub fn of(rows: &[Row]) -> Self {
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
        totals
    }

    pub fn agents(&self) -> usize {
        self.claude_agents + self.codex_agents
    }
}
