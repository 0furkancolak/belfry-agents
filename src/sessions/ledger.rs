//! Token usage per reply, so that a reply found in several places is counted once.

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};

use super::{SessionTokens, TokenTotals};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Author {
    Main,
    Subagent,
}

#[derive(Debug, Default)]
pub struct TokenLedger {
    replies: HashMap<String, (Author, TokenTotals)>,
}

impl TokenLedger {
    /// A later record of the same reply replaces the earlier one.
    pub fn record(&mut self, reply_id: String, author: Author, tokens: TokenTotals) {
        self.replies.insert(reply_id, (author, tokens));
    }

    #[cfg(test)]
    pub fn total(&self) -> Option<TokenTotals> {
        self.replies.values().map(|(_, tokens)| *tokens).reduce(TokenTotals::plus)
    }
}

/// Subagent files can repeat replies of the main file. Those stay with the main file.
/// `None` when no reply is known at all.
pub fn combine(main: &TokenLedger, subagents: &[&TokenLedger]) -> Option<SessionTokens> {
    let in_main = main.replies.iter().map(|(id, (author, tokens))| (id, *author, *tokens));
    let in_subagents = subagents.iter().flat_map(|ledger| &ledger.replies);
    let replies = in_main.chain(in_subagents.map(|(id, (_, tokens))| (id, Author::Subagent, *tokens)));
    let mut seen = HashSet::new();
    let mut combined = None;
    for (_, author, tokens) in replies.filter(|(id, ..)| seen.insert(*id)) {
        let sums: &mut SessionTokens = combined.get_or_insert_default();
        let sum = match author {
            Author::Main => &mut sums.main,
            Author::Subagent => &mut sums.subagents,
        };
        *sum = sum.plus(tokens);
    }
    combined
}
