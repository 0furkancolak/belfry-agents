use serde_json::{Value, json};

use super::*;
use crate::table::tests::snapshot;

fn report(snapshot: &Snapshot) -> Value {
    serde_json::from_str(&render(snapshot, 50).unwrap()).unwrap()
}

#[test]
fn describes_a_known_session() {
    let report = report(&snapshot());
    assert_eq!(report["version"], 1);
    assert_eq!(report["taken_at"], "1970-01-01T02:46:40Z");
    assert_eq!(report["memory"]["is_warning"], true);
    let expected = json!({
        "tool": "claude", "pid": 42, "folder": "/work/app", "memory_bytes": 419_430_400,
        "cpu_percent": 12.3, "running_seconds": 1000, "status": "working",
        "session": {
            "id": "session-one", "matched_by": "process_record", "last_activity": "1970-01-01T02:46:10Z",
            "new_tokens_per_minute": 0.0, "models": [],
            "tokens": {
                "total": {"input": 1200, "cached": 3_400_000, "output": 56},
                "main": {"input": 1000, "cached": 3_000_000, "output": 50},
                "subagents": {"input": 200, "cached": 400_000, "output": 6}
            }
        }
    });
    assert_eq!(report["agents"][0], expected);
}

#[test]
fn unknown_values_are_null() {
    let report = report(&snapshot());
    assert_eq!(report["agents"][1]["folder"], Value::Null);
    assert_eq!(report["agents"][1]["session"], Value::Null);
    let unknown_folder = report["folders"].as_array().unwrap().iter().find(|group| group["folder"].is_null());
    assert_eq!(unknown_folder.unwrap()["tokens"], Value::Null);
}

#[test]
fn subagents_of_codex_are_unknown_instead_of_zero() {
    let mut snapshot = snapshot();
    snapshot.rows[1].session = snapshot.rows[0].session.clone();
    assert_eq!(report(&snapshot)["agents"][1]["session"]["tokens"]["subagents"], Value::Null);
}

#[test]
fn stays_valid_without_agents() {
    let report = report(&Snapshot { rows: Vec::new(), agent_memory_bytes: 0, ..snapshot() });
    assert_eq!((&report["agents"], &report["folders"]), (&json!([]), &json!([])));
}

#[test]
fn lists_the_models_of_a_session() {
    let mut snapshot = snapshot();
    let tokens = TokenTotals { input: 1, cached: 2, output: 3 };
    let session = snapshot.rows[0].session.as_mut().unwrap();
    session.models = vec![crate::sessions::ModelTokens { model: Some("invented-1".into()), tokens }];
    let expected = json!([{"model": "invented-1", "tokens": {"input": 1, "cached": 2, "output": 3}}]);
    assert_eq!(report(&snapshot)["agents"][0]["session"]["models"], expected);
}
