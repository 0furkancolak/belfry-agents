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
