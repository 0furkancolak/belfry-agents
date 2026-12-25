use std::fs;

use super::*;

fn time(text: &str) -> SystemTime {
    humantime::parse_rfc3339(text).unwrap()
}

fn reply(id: &str, time: &str, output: u64) -> String {
    format!(
        "{{\"type\":\"assistant\",\"timestamp\":\"{time}\",\"message\":{{\"id\":\"{id}\",\"model\":\"m\",\
         \"usage\":{{\"input_tokens\":0,\"output_tokens\":{output}}}}}}}\n"
    )
}

fn outputs(usage: &Usage) -> Vec<u64> {
    usage.iter().map(|day| day.claude.output).collect()
}

#[test]
fn sorts_replies_into_days_and_counts_repeated_ones_once() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("projects/p");
    fs::create_dir_all(folder.join("one/subagents")).unwrap();
    let old = reply("old", "2026-05-01T12:00:00Z", 1000);
    let yesterday = reply("y", "2026-06-09T12:00:00Z", 10);
    fs::write(folder.join("one.jsonl"), old + &yesterday).unwrap();
    fs::write(folder.join("one/subagents/a.jsonl"), reply("s", "2026-06-10T08:00:00Z", 5)).unwrap();
    fs::write(folder.join("two.jsonl"), yesterday + &reply("t", "2026-06-10T09:00:00Z", 1)).unwrap();
    let mut reader = UsageReader::new(SessionHomes { claude: Some(home.path().into()), codex: None });
    let usage = reader.read(time("2026-06-10T10:00:00Z"), &TimeZone::UTC);
    assert_eq!(outputs(&usage), [0, 0, 0, 0, 0, 10, 6]);
    assert_eq!((usage[6].date.to_string(), usage[6].models.len()), ("2026-06-10".to_owned(), 1));
}

#[test]
fn a_day_begins_at_local_midnight() {
    let zone = TimeZone::fixed(jiff::tz::offset(3));
    let late = Reply {
        author: super::super::ledger::Author::Main,
        tokens: TokenTotals { input: 0, cached: 0, output: 7 },
        origin: ledger::Origin { model: None, time: Some(time("2026-06-09T22:00:00Z")) },
    };
    let usage = day_usage("2026-06-10".parse().unwrap(), &[], &[late], &zone);
    assert_eq!(usage.total().output, 7);
}

#[test]
fn files_from_before_the_week_are_not_opened() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("sessions/2020/01/01");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("old.jsonl"), "").unwrap();
    let reader = UsageReader::new(SessionHomes { claude: None, codex: Some(home.path().into()) });
    let far_future = Duration::from_secs(1 << 40);
    assert_eq!((reader.codex_files(far_future).len(), reader.codex_files(Duration::ZERO).len()), (0, 1));
}
