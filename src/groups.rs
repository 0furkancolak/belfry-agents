//! Adds up the agents that work in the same folder.

#[cfg(test)]
mod tests;

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;

use crate::monitor::Row;
use crate::sessions::TokenTotals;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FolderGroup {
    /// `None` collects the agents whose folder could not be read.
    pub folder: Option<PathBuf>,
    pub agents: usize,
    pub memory_bytes: u64,
    pub cpu_percent: f32,
    /// Sum of the known sessions, `None` without any.
    pub tokens: Option<TokenTotals>,
    /// How many agents have known tokens. The sum is incomplete when this is below `agents`.
    pub agents_with_tokens: usize,
    pub has_guess: bool,
}

/// Largest memory first. Every process and every session counts once.
pub fn by_folder(rows: &[Row]) -> Vec<FolderGroup> {
    let mut groups: BTreeMap<Option<PathBuf>, FolderGroup> = BTreeMap::new();
    let mut counted_sessions = HashSet::new();
    for row in rows {
        let folder = row.agent.folder.clone();
        let group =
            groups.entry(folder.clone()).or_insert_with(|| FolderGroup { folder, ..FolderGroup::default() });
        group.agents += 1;
        group.memory_bytes += row.agent.own.memory_bytes;
        group.cpu_percent += row.agent.own.cpu_percent;
        add_tokens(group, row, &mut counted_sessions);
    }
    let mut groups: Vec<FolderGroup> = groups.into_values().collect();
    groups.sort_by_key(|group| Reverse(group.memory_bytes));
    groups
}

fn add_tokens<'a>(group: &mut FolderGroup, row: &'a Row, counted_sessions: &mut HashSet<&'a str>) {
    let Some(session) = &row.session else { return };
    let Some(tokens) = session.tokens else { return };
    group.agents_with_tokens += 1;
    group.has_guess |= row.is_guessed();
    let sum = group.tokens.get_or_insert_default();
    if counted_sessions.insert(&session.id) {
        *sum = sum.plus(tokens.total());
    }
}
