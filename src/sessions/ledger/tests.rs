use super::*;

fn output(output: u64) -> TokenTotals {
    TokenTotals { input: 0, cached: 0, output }
}

fn ledger(replies: &[(&str, Author, u64)]) -> TokenLedger {
    let mut ledger = TokenLedger::default();
    replies.iter().for_each(|(id, author, tokens)| ledger.record((*id).to_owned(), *author, output(*tokens)));
    ledger
}

fn combine(main: &TokenLedger, subagents: &[&TokenLedger]) -> Option<SessionTokens> {
    sum_by_author(&unique_replies(main, subagents))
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

#[test]
fn sums_tokens_by_model() {
    let reply = |model: Option<&str>, tokens| Reply {
        author: Author::Main,
        tokens: output(tokens),
        origin: Origin { model: model.map(Arc::from), time: None },
    };
    let replies = [reply(Some("small"), 1), reply(Some("large"), 5), reply(Some("small"), 2), reply(None, 0)];
    let models: Vec<(Option<String>, TokenTotals)> = sum_by_model(&replies)
        .into_iter()
        .map(|used| (used.model.map(|model| model.to_string()), used.tokens))
        .collect();
    assert_eq!(models, [(Some("large".to_owned()), output(5)), (Some("small".to_owned()), output(3))]);
}
