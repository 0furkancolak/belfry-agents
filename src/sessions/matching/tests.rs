use std::time::Duration;

use super::*;
use crate::sessions::tests::claude_agent;

const START: u64 = 1_000;

fn file(path: &str, modified: u64) -> SessionFile {
    SessionFile { path: path.into(), modified: Duration::from_secs(modified) }
}

/// In these tests the session ran in the folder that contains its file.
fn matches(agents: &[Agent], files: &[SessionFile], recorded: &[(u32, &str)]) -> HashMap<u32, MatchedFile> {
    let agents: Vec<&Agent> = agents.iter().collect();
    let recorded = recorded.iter().map(|(pid, id)| (*pid, (*id).to_owned())).collect();
    match_sessions(&agents, files, &recorded, |path| path.parent().map(Into::into))
}

fn found(path: &str, matched_by: MatchKind) -> Option<MatchedFile> {
    Some(MatchedFile { path: path.into(), matched_by })
}

#[test]
fn record_wins_even_when_the_file_is_old() {
    let files = [file("/a/one.jsonl", START - 500), file("/a/two.jsonl", START + 5)];
    let result = matches(&[claude_agent(1, "/a", START)], &files, &[(1, "one")]);
    assert_eq!(result.get(&1).cloned(), found("/a/one.jsonl", MatchKind::Exact));
}

#[test]
fn recorded_session_without_file_is_not_replaced_by_another() {
    let result = matches(&[claude_agent(1, "/a", START)], &[file("/a/two.jsonl", START + 5)], &[(1, "one")]);
    assert!(result.is_empty());
}

#[test]
fn single_active_file_in_the_folder_matches() {
    let files =
        [file("/a/old.jsonl", START - 1), file("/a/new.jsonl", START + 5), file("/b/new.jsonl", START + 5)];
    let result = matches(&[claude_agent(1, "/a", START)], &files, &[]);
    assert_eq!(result.get(&1).cloned(), found("/a/new.jsonl", MatchKind::Folder));
}

#[test]
fn several_active_files_are_ambiguous() {
    let files = [file("/a/one.jsonl", START + 1), file("/a/two.jsonl", START + 5)];
    assert!(matches(&[claude_agent(1, "/a", START)], &files, &[]).is_empty());
}

#[test]
fn several_processes_in_one_folder_are_ambiguous() {
    let agents = [claude_agent(1, "/a", START), claude_agent(2, "/a", START)];
    assert!(matches(&agents, &[file("/a/one.jsonl", START + 1)], &[]).is_empty());
}

#[test]
fn file_of_a_recorded_process_is_not_given_to_its_neighbour() {
    let agents = [claude_agent(1, "/a", START), claude_agent(2, "/a", START)];
    let files = [file("/a/one.jsonl", START + 1), file("/a/two.jsonl", START + 1)];
    let result = matches(&agents, &files, &[(1, "one")]);
    assert_eq!(result.get(&2).cloned(), found("/a/two.jsonl", MatchKind::Folder));
}

#[test]
fn process_without_known_folder_stays_unmatched() {
    let agent = Agent { folder: None, ..claude_agent(1, "/a", START) };
    assert!(matches(&[agent], &[file("/a/one.jsonl", START + 1)], &[]).is_empty());
}
