use super::*;
use crate::table::tests::snapshot;

#[test]
fn one_session_in_two_folders_counts_once() {
    let mut row = snapshot().rows.remove(0);
    row.agent.own.cpu_percent = 10.0;
    let mut other = row.clone();
    other.agent.folder = Some("/elsewhere".into());
    let mut unknown = row.clone();
    unknown.session = None;
    let session_tokens = row.session.as_ref().unwrap().tokens.unwrap().total().sum();
    let totals = Totals::of(&[row, other, unknown]);
    assert_eq!((totals.tokens, totals.agents_with_tokens), (Some(session_tokens), 2));
    assert_eq!((totals.agents(), totals.cpu_percent), (3, 30.0));
}

#[test]
fn without_agents_the_tokens_are_unknown() {
    assert_eq!(Totals::of(&[]), Totals::default());
}
