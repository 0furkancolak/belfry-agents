//! Token usage per reply, so that a reply found in several places is counted once.

#[cfg(test)]
mod tests;

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use std::time::SystemTime;

use super::{SessionTokens, TokenTotals};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Author {
    Main,
    Subagent,
}

/// Which model wrote a reply, and when.
#[derive(Debug, Clone, Default)]
pub struct Origin {
    pub model: Option<Arc<str>>,
    pub time: Option<SystemTime>,
}

#[derive(Debug, Clone)]
pub struct Reply {
    pub author: Author,
    pub tokens: TokenTotals,
    pub origin: Origin,
}

/// Everything one model used in a session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelTokens {
    /// `None` when the file does not name a model.
    pub model: Option<Arc<str>>,
    pub tokens: TokenTotals,
}

#[derive(Debug, Default)]
pub struct TokenLedger {
    replies: HashMap<String, Reply>,
}

impl TokenLedger {
    #[cfg(test)]
    pub fn record(&mut self, reply_id: String, author: Author, tokens: TokenTotals) {
        self.record_reply(reply_id, Reply { author, tokens, origin: Origin::default() });
    }

    /// A later record of the same reply replaces the earlier one.
    pub fn record_reply(&mut self, reply_id: String, reply: Reply) {
        self.replies.insert(reply_id, reply);
    }

    pub fn clear(&mut self) {
        self.replies.clear();
    }

    pub fn replies(&self) -> impl Iterator<Item = (&String, &Reply)> {
        self.replies.iter()
    }

    #[cfg(test)]
    pub fn total(&self) -> Option<TokenTotals> {
        self.replies.values().map(|reply| reply.tokens).reduce(TokenTotals::plus)
    }
}

/// Every reply of a session once. Subagent files can repeat replies of the main file. Those stay with
/// the main file.
pub fn unique_replies(main: &TokenLedger, subagents: &[&TokenLedger]) -> Vec<Reply> {
    let in_main = main.replies.iter().map(|(id, reply)| (id, reply.clone()));
    let in_subagents = subagents
        .iter()
        .flat_map(|ledger| &ledger.replies)
        .map(|(id, reply)| (id, Reply { author: Author::Subagent, ..reply.clone() }));
    let mut seen = HashSet::new();
    in_main.chain(in_subagents).filter(|(id, _)| seen.insert(*id)).map(|(_, reply)| reply).collect()
}

/// `None` when no reply is known at all.
pub fn sum_by_author(replies: &[Reply]) -> Option<SessionTokens> {
    let mut sums: Option<SessionTokens> = None;
    for reply in replies {
        let sums = sums.get_or_insert_default();
        let sum = match reply.author {
            Author::Main => &mut sums.main,
            Author::Subagent => &mut sums.subagents,
        };
        *sum = sum.plus(reply.tokens);
    }
    sums
}

/// Largest use first.
pub fn sum_by_model(replies: &[Reply]) -> Vec<ModelTokens> {
    let mut sums: BTreeMap<Option<&Arc<str>>, TokenTotals> = BTreeMap::new();
    for reply in replies.iter().filter(|reply| reply.tokens != TokenTotals::default()) {
        let sum = sums.entry(reply.origin.model.as_ref()).or_default();
        *sum = sum.plus(reply.tokens);
    }
    let named =
        |(model, tokens): (Option<&Arc<str>>, TokenTotals)| ModelTokens { model: model.cloned(), tokens };
    let mut models: Vec<ModelTokens> = sums.into_iter().map(named).collect();
    models.sort_by_key(|model| Reverse(model.tokens.sum()));
    models
}
