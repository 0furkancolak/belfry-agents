use super::*;
use crate::sessions::tests::claude_agent;

const PROCESS_START: u64 = 1_000;

fn recorded(content: &str) -> Option<String> {
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir(home.path().join("sessions")).unwrap();
    std::fs::write(home.path().join("sessions/42.json"), content).unwrap();
    let agent = claude_agent(42, "/work", PROCESS_START);
    recorded_sessions(home.path(), &[&agent]).remove(&42)
}

#[test]
fn reads_the_session_of_a_process() {
    let record = r#"{"pid":42,"sessionId":"abc","startedAt":1001000,"status":"busy"}"#;
    assert_eq!(recorded(record).as_deref(), Some("abc"));
}

#[test]
fn ignores_a_record_left_by_an_earlier_process() {
    assert_eq!(recorded(r#"{"pid":42,"sessionId":"abc","startedAt":900000}"#), None);
    assert_eq!(recorded(r#"{"pid":41,"sessionId":"abc","startedAt":1001000}"#), None);
}

#[test]
fn ignores_broken_or_oversized_records() {
    assert_eq!(recorded(r#"{"pid":42,"sessionId":"#), None);
    let padding = "x".repeat(MAX_RECORD_BYTES as usize);
    let oversized = format!(r#"{{"pid":42,"sessionId":"abc","startedAt":1001000,"name":"{padding}"}}"#);
    assert_eq!(recorded(&oversized), None);
}

#[test]
fn missing_folder_means_no_records() {
    let agent = claude_agent(42, "/work", PROCESS_START);
    assert!(recorded_sessions(Path::new("/does/not/exist"), &[&agent]).is_empty());
}
