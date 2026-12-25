use super::*;
use crate::agents::OwnUsage;
use crate::table::tests::snapshot;

/// A row with a session, in the given folder and with the given memory.
fn row(folder: &str, session_id: &str, memory_bytes: u64) -> Row {
    let mut row = snapshot().rows.remove(0);
    row.agent.folder = Some(folder.into());
    row.agent.own = OwnUsage { memory_bytes, cpu_percent: 1.5 };
    row.session.as_mut().unwrap().id = session_id.to_owned();
    row
}

#[test]
fn adds_up_each_folder_and_puts_the_largest_first() {
    let groups = by_folder(&[row("/a", "one", 10), row("/b", "two", 50), row("/a", "three", 20)]);
    assert_eq!(groups.len(), 2);
    assert_eq!((groups[0].folder.as_deref(), groups[0].agents), (Some("/b".as_ref()), 1));
    assert_eq!((groups[1].agents, groups[1].memory_bytes, groups[1].cpu_percent), (2, 30, 3.0));
    let single = row("/a", "one", 0).session.unwrap().tokens.unwrap().total();
    assert_eq!(groups[1].tokens, Some(single.plus(single)));
}

#[test]
fn counts_a_session_shared_by_two_processes_once() {
    let groups = by_folder(&[row("/a", "same", 1), row("/a", "same", 1)]);
    let single = row("/a", "same", 1).session.unwrap().tokens.unwrap().total();
    assert_eq!(groups[0].tokens, Some(single));
    assert_eq!(groups[0].agents_with_tokens, 2);
}

#[test]
fn shows_that_a_sum_is_incomplete() {
    let without_session = Row { session: None, ..row("/a", "", 1) };
    let groups = by_folder(&[row("/a", "one", 1), without_session.clone()]);
    assert_eq!((groups[0].agents_with_tokens, groups[0].agents), (1, 2));
    assert_eq!(by_folder(&[without_session])[0].tokens, None);
}

#[test]
fn collects_agents_without_a_known_folder() {
    let mut unknown = row("/a", "one", 1);
    unknown.agent.folder = None;
    assert_eq!(by_folder(&[unknown])[0].folder, None);
}
