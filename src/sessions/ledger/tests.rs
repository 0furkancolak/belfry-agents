use super::*;

fn output(output: u64) -> TokenTotals {
    TokenTotals { input: 0, cached: 0, output }
}

fn ledger(replies: &[(&str, Author, u64)]) -> TokenLedger {
    let mut ledger = TokenLedger::default();
    replies.iter().for_each(|(id, author, tokens)| ledger.record((*id).to_owned(), *author, output(*tokens)));
    ledger
}

#[test]
fn keeps_the_two_sources_apart() {
    let main = ledger(&[("a", Author::Main, 1), ("b", Author::Subagent, 10)]);
    let subagent = ledger(&[("c", Author::Main, 100)]);
    let expected = SessionTokens { main: output(1), subagents: output(110) };
    assert_eq!(combine(&main, &[&subagent]), Some(expected));
    assert_eq!(expected.total(), output(111));
}

#[test]
fn counts_a_reply_found_in_several_files_once() {
    let main = ledger(&[("a", Author::Main, 1)]);
    let one = ledger(&[("a", Author::Subagent, 1), ("b", Author::Subagent, 10)]);
    let other = ledger(&[("b", Author::Subagent, 10)]);
    let expected = SessionTokens { main: output(1), subagents: output(10) };
    assert_eq!(combine(&main, &[&one, &other]), Some(expected));
}

#[test]
fn nothing_known_is_not_zero() {
    assert_eq!(combine(&TokenLedger::default(), &[&TokenLedger::default()]), None);
}
