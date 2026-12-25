use std::time::Duration;

use super::*;
use crate::agents::{Agent, OwnUsage};
use crate::sessions::{Activity, Session, SessionTokens};

const MEBIBYTE: u64 = 1024 * 1024;

pub fn snapshot() -> Snapshot {
    let taken_at = SystemTime::UNIX_EPOCH + Duration::from_secs(10_000);
    let agent = Agent {
        tool: Tool::Claude,
        pid: 42,
        folder: Some("/work/app".into()),
        memory_bytes: 400 * MEBIBYTE,
        cpu_percent: 12.34,
        own: OwnUsage { memory_bytes: 400 * MEBIBYTE, cpu_percent: 12.34 },
        started_at: Duration::from_secs(9_000),
        running_time: Duration::from_secs(1_000),
    };
    let session = Session {
        id: "session-one".to_owned(),
        matched_by: MatchKind::Exact,
        tokens: Some(SessionTokens {
            main: TokenTotals { input: 1_000, cached: 3_000_000, output: 50 },
            subagents: TokenTotals { input: 200, cached: 400_000, output: 6 },
        }),
        last_activity: Some(taken_at - Duration::from_secs(30)),
        activity: Activity::default(),
        models: Vec::new(),
    };
    let unmatched = Agent { tool: Tool::Codex, pid: 43, folder: None, ..agent.clone() };
    Snapshot {
        taken_at,
        rows: vec![Row { agent, session: Some(session) }, Row { agent: unmatched, session: None }],
        agent_memory_bytes: 800 * MEBIBYTE,
        physical_memory_bytes: 1_600 * MEBIBYTE,
    }
}

fn cells_of_row(index: usize) -> [String; Column::ALL.len()] {
    let snapshot = snapshot();
    cells(&snapshot.rows[index], &TextContext { now: snapshot.taken_at, home: None })
}

#[test]
fn writes_known_values() {
    let expected = [
        "claude",
        "42",
        "400 MiB",
        "12.3%",
        "16m 40s",
        "1.2k",
        "3.4M",
        "56",
        "400.2k",
        "working",
        "30s ago",
        "exact",
        "/work/app",
    ];
    assert_eq!(cells_of_row(0), expected);
}

#[test]
fn writes_unknown_instead_of_zero() {
    let expected = [
        "codex", "43", "400 MiB", "12.3%", "16m 40s", UNKNOWN, UNKNOWN, UNKNOWN, UNKNOWN, UNKNOWN, UNKNOWN,
        UNKNOWN, UNKNOWN,
    ];
    assert_eq!(cells_of_row(1), expected);
}

#[test]
fn warns_from_the_threshold_on() {
    let snapshot = snapshot();
    assert_eq!(memory_level(&snapshot, 51), MemoryLevel::Normal);
    assert_eq!(memory_level(&snapshot, 50), MemoryLevel::Warning);
    assert_eq!(total_line(&snapshot, 51), "Total 800 MiB of 1.6 GiB (50.0%)");
    assert!(total_line(&snapshot, 50).starts_with("WARNING: Total 800 MiB"));
}

#[test]
fn does_not_warn_without_agents() {
    let idle = Snapshot { agent_memory_bytes: 0, physical_memory_bytes: 0, ..snapshot() };
    assert_eq!(memory_level(&idle, 50), MemoryLevel::Normal);
}
