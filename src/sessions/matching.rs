//! Decides which session file belongs to which process, and refuses to choose when it is ambiguous.

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use super::MatchKind;
use super::files::SessionFile;
use crate::agents::Agent;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchedFile {
    pub path: PathBuf,
    pub matched_by: MatchKind,
}

/// `recorded` holds the session IDs of processes whose session is known for certain.
pub fn match_sessions(
    agents: &[&Agent],
    files: &[SessionFile],
    recorded: &HashMap<u32, String>,
    mut folder_of: impl FnMut(&Path) -> Option<PathBuf>,
) -> HashMap<u32, MatchedFile> {
    let mut matches = match_recorded(files, recorded);
    let taken: HashSet<PathBuf> = matches.values().map(|found| found.path.clone()).collect();
    let free_files: Vec<&SessionFile> = files.iter().filter(|file| !taken.contains(&file.path)).collect();
    for (folder, agent) in agents_alone_in_folder(agents, recorded) {
        let is_candidate = |file: &&&SessionFile| {
            file.modified >= agent.started_at && folder_of(&file.path).as_deref() == Some(folder)
        };
        if let Some(file) = only_item(free_files.iter().filter(is_candidate)) {
            let found = MatchedFile { path: file.path.clone(), matched_by: MatchKind::Folder };
            matches.insert(agent.pid, found);
        }
    }
    matches
}

fn match_recorded(files: &[SessionFile], recorded: &HashMap<u32, String>) -> HashMap<u32, MatchedFile> {
    let file_of = |session_id: &str| {
        files.iter().find(|file| file.path.file_stem().is_some_and(|stem| stem == session_id))
    };
    recorded
        .iter()
        .filter_map(|(pid, session_id)| {
            let path = file_of(session_id)?.path.clone();
            Some((*pid, MatchedFile { path, matched_by: MatchKind::Exact }))
        })
        .collect()
}

fn agents_alone_in_folder<'a>(
    agents: &[&'a Agent],
    recorded: &HashMap<u32, String>,
) -> impl Iterator<Item = (&'a Path, &'a Agent)> {
    let mut by_folder: HashMap<&Path, Vec<&Agent>> = HashMap::new();
    for agent in agents.iter().filter(|agent| !recorded.contains_key(&agent.pid)) {
        if let Some(folder) = &agent.folder {
            by_folder.entry(folder).or_default().push(agent);
        }
    }
    by_folder.into_iter().filter_map(|(folder, agents)| Some((folder, only_item(agents.into_iter())?)))
}

fn only_item<Item>(mut items: impl Iterator<Item = Item>) -> Option<Item> {
    let first = items.next()?;
    items.next().is_none().then_some(first)
}
