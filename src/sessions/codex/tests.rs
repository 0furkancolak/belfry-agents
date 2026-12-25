use super::*;

const META: &str = r#"{"timestamp":"2026-01-02T03:04:05.000Z","type":"session_meta","payload":{"id":"s","cwd":"/work/app"}}"#;
const EMPTY_COUNT: &str =
    r#"{"timestamp":"2026-01-02T03:04:06Z","type":"event_msg","payload":{"type":"token_count","info":null}}"#;

fn count(input: u64, cached: u64, output: u64) -> String {
    format!(
        r#"{{"timestamp":"2026-01-02T03:05:00Z","type":"event_msg","payload":{{"type":"token_count","info":{{
        "total_token_usage":{{"input_tokens":{input},"cached_input_tokens":{cached},"output_tokens":{output}}},
        "last_token_usage":{{"input_tokens":1,"cached_input_tokens":1,"output_tokens":1}}}}}}}}"#
    )
}

fn parse(lines: &[&str]) -> CodexParser {
    let mut parser = CodexParser::default();
    lines.iter().for_each(|line| parser.read_line(line.as_bytes()));
    parser
}

#[test]
fn takes_the_latest_running_total() {
    let parser = parse(&[META, &count(100, 60, 5), &count(300, 200, 9)]);
    assert_eq!(parser.ledger().total(), Some(TokenTotals { input: 100, cached: 200, output: 9 }));
    assert_eq!(parser.folder(), Some(Path::new("/work/app")));
    assert_eq!(parser.last_activity(), humantime::parse_rfc3339("2026-01-02T03:05:00Z").ok());
}

#[test]
fn tokens_are_unknown_until_the_first_count() {
    assert_eq!(parse(&[META, EMPTY_COUNT]).ledger().total(), None);
}

#[test]
fn later_empty_count_keeps_the_known_total() {
    let parser = parse(&[&count(10, 0, 5), EMPTY_COUNT]);
    assert_eq!(parser.ledger().total(), Some(TokenTotals { input: 10, cached: 0, output: 5 }));
}

#[test]
fn keeps_the_first_folder_of_a_forked_session() {
    let original = META.replace("/work/app", "/work/original");
    assert_eq!(parse(&[META, &original]).folder(), Some(Path::new("/work/app")));
}

#[test]
fn skips_unknown_and_broken_lines() {
    let parser = parse(&[
        "{",
        "null",
        r#"{"type":"event_msg","payload":{"type":"agent_message","message":"invented"}}"#,
        r#"{"type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"tokens":5}}}}"#,
        r#"{"type":"session_meta","payload":"changed"}"#,
        r#"{"type":"response_item"}"#,
    ]);
    assert_eq!(parser.ledger().total(), None);
    assert_eq!(parser.folder(), None);
}

#[test]
fn additions_are_booked_on_the_model_of_the_turn() {
    let context =
        |model: &str| format!(r#"{{"type":"turn_context","payload":{{"cwd":"/w","model":"{model}"}}}}"#);
    let parser = parse(&[&context("one"), &count(100, 60, 5), &context("two"), &count(300, 200, 9)]);
    let output_of = |model: &str| -> u64 {
        let replies = parser.ledger().replies().map(|(_, reply)| reply);
        replies.filter(|reply| reply.origin.model.as_deref() == Some(model)).map(|r| r.tokens.output).sum()
    };
    assert_eq!((output_of("one"), output_of("two")), (5, 4));
}

#[test]
fn a_total_that_starts_over_replaces_the_old_one() {
    let parser = parse(&[&count(300, 200, 9), &count(10, 0, 1)]);
    assert_eq!(parser.ledger().total(), Some(TokenTotals { input: 10, cached: 0, output: 1 }));
}

#[test]
fn events_decide_whose_turn_it_is() {
    let event = |kind: &str| format!(r#"{{"type":"event_msg","payload":{{"type":"{kind}"}}}}"#);
    assert_eq!(parse(&[&event("task_started")]).activity().turn(), Some(Turn::Agent));
    let finished = parse(&[&event("task_started"), &event("task_complete")]);
    assert_eq!(finished.activity().turn(), Some(Turn::User));
}
