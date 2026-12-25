use super::*;

fn parse(lines: &[&str]) -> ClaudeParser {
    let mut parser = ClaudeParser::default();
    lines.iter().for_each(|line| parser.read_line(line.as_bytes()));
    parser
}

const FIRST_REPLY: &str = r#"{"type":"assistant","timestamp":"2026-01-02T03:04:05.000Z","cwd":"/work/app",
    "message":{"id":"m1","content":[{"type":"text","text":"invented"}],"usage":{"input_tokens":10,
    "cache_creation_input_tokens":100,"cache_read_input_tokens":1000,"output_tokens":5}}}"#;
const SECOND_REPLY: &str = r#"{"type":"assistant","timestamp":"2026-01-02T03:05:00Z",
    "message":{"id":"m2","usage":{"input_tokens":1,"output_tokens":2}}}"#;

#[test]
fn adds_up_replies() {
    let parser = parse(&[FIRST_REPLY, SECOND_REPLY]);
    assert_eq!(parser.ledger().total(), Some(TokenTotals { input: 111, cached: 1000, output: 7 }));
    assert_eq!(parser.folder(), Some(Path::new("/work/app")));
}

#[test]
fn counts_a_repeated_reply_once_with_its_latest_usage() {
    let updated = FIRST_REPLY.replace("\"output_tokens\":5", "\"output_tokens\":50");
    let parser = parse(&[FIRST_REPLY, FIRST_REPLY, &updated]);
    assert_eq!(parser.ledger().total(), Some(TokenTotals { input: 110, cached: 1000, output: 50 }));
}

#[test]
fn last_activity_is_the_latest_time_in_any_order() {
    let parser = parse(&[SECOND_REPLY, FIRST_REPLY]);
    assert_eq!(parser.last_activity(), humantime::parse_rfc3339("2026-01-02T03:05:00Z").ok());
}

#[test]
fn skips_unknown_and_broken_lines() {
    let parser = parse(&[
        "",
        "not json",
        "[1, 2]",
        r#"{"type":"assistant","message":{"id":"m1""#,
        r#"{"type":"assistant","message":"text"}"#,
        r#"{"type":"assistant","message":{"id":"m1","usage":{"input_tokens":-1,"output_tokens":"many"}}}"#,
        r#"{"type":"user","message":{"id":"m1","usage":{"input_tokens":1,"output_tokens":1}}}"#,
        r#"{"type":"from-the-future","timestamp":"yesterday","cwd":7}"#,
    ]);
    assert_eq!(parser.ledger().total(), None);
    assert_eq!(parser.folder(), None);
    assert_eq!(parser.last_activity(), None);
}

#[test]
fn huge_numbers_do_not_overflow() {
    let huge = |id: &str| {
        format!(
            r#"{{"type":"assistant","message":{{"id":"{id}","usage":{{"input_tokens":{0},"output_tokens":{0}}}}}}}"#,
            u64::MAX
        )
    };
    let parser = parse(&[&huge("a"), &huge("b")]);
    assert_eq!(parser.ledger().total(), Some(TokenTotals { input: u64::MAX, cached: 0, output: u64::MAX }));
}

fn reply(stop_reason: &str) -> String {
    format!(
        r#"{{"type":"assistant","message":{{"id":"m","model":"claude-invented-1","stop_reason":{stop_reason},
        "usage":{{"input_tokens":1,"output_tokens":2}}}}}}"#
    )
}

#[test]
fn stop_reason_and_prompts_decide_whose_turn_it_is() {
    let prompt = r#"{"type":"user","message":{"content":"invented"}}"#;
    let note = r#"{"type":"user","isMeta":true}"#;
    assert_eq!(parse(&[]).activity().turn(), None);
    assert_eq!(parse(&[prompt]).activity().turn(), Some(Turn::Agent));
    assert_eq!(parse(&[&reply(r#""tool_use""#)]).activity().turn(), Some(Turn::Agent));
    assert_eq!(parse(&[&reply(r#""end_turn""#), note]).activity().turn(), Some(Turn::User));
}

#[test]
fn model_is_read_and_changed_extra_fields_do_not_hide_the_usage() {
    let named = parse(&[&reply("null")]);
    let (_, first) = named.ledger().replies().next().unwrap();
    assert_eq!(first.origin.model.as_deref(), Some("claude-invented-1"));
    let changed = reply("7").replace(r#""claude-invented-1""#, r#"{"name":"x"}"#);
    let unnamed = parse(&[&changed]);
    let (_, first) = unnamed.ledger().replies().next().unwrap();
    assert_eq!((first.origin.model.as_deref(), first.tokens.output), (None, 2));
}

#[test]
fn strange_model_names_are_not_accepted() {
    assert!(model_name("some text\u{1b}[31m").is_none());
    assert!(model_name("<synthetic>").is_none());
    assert!(model_name(&"x".repeat(81)).is_none());
    assert_eq!(model_name("eu.vendor/model-1:0").as_deref(), Some("eu.vendor/model-1:0"));
}
