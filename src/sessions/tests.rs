use std::fs::{self, OpenOptions};
use std::io::Write;
use std::time::Duration;

use tempfile::TempDir;

use super::*;

const LONG_AGO: u64 = 1_000;

pub fn claude_agent(pid: u32, folder: &str, started_at_seconds: u64) -> Agent {
    Agent {
        tool: Tool::Claude,
        pid,
        folder: Some(folder.into()),
        memory_bytes: 0,
        cpu_percent: 0.0,
        own: Default::default(),
        started_at: Duration::from_secs(started_at_seconds),
        running_time: Duration::ZERO,
    }
}

fn codex_agent(pid: u32, folder: &str) -> Agent {
    Agent { tool: Tool::Codex, ..claude_agent(pid, folder, LONG_AGO) }
}

fn write(home: &TempDir, relative_path: &str, content: &str) -> PathBuf {
    let path = home.path().join(relative_path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, content).unwrap();
    path
}

fn claude_reply(id: &str, output: u64) -> String {
    format!(
        "{{\"type\":\"assistant\",\"timestamp\":\"2026-01-02T03:04:05Z\",\"cwd\":\"/work\",\
         \"message\":{{\"id\":\"{id}\",\"usage\":{{\"input_tokens\":1,\"output_tokens\":{output}}}}}}}\n"
    )
}

fn store(home: &TempDir) -> SessionStore {
    let path = Some(home.path().to_owned());
    SessionStore::new(SessionHomes { claude: path.clone(), codex: path })
}

fn output_tokens(store: &mut SessionStore, agent: &Agent) -> Option<u64> {
    let session = store.sessions_of(std::slice::from_ref(agent)).remove(&agent.pid)?;
    session.tokens.map(|tokens| tokens.total().output)
}

#[test]
fn follows_a_growing_claude_session() {
    let home = tempfile::tempdir().unwrap();
    let path = write(&home, "projects/-work/s.jsonl", &claude_reply("a", 5));
    let agent = claude_agent(1, "/work", LONG_AGO);
    let mut store = store(&home);
    assert_eq!(output_tokens(&mut store, &agent), Some(5));

    let mut file = OpenOptions::new().append(true).open(&path).unwrap();
    file.write_all(claude_reply("b", 7).as_bytes()).unwrap();
    assert_eq!(output_tokens(&mut store, &agent), Some(12));
}

#[test]
fn starts_over_when_the_file_is_rewritten() {
    let home = tempfile::tempdir().unwrap();
    let path = write(&home, "projects/-work/s.jsonl", &(claude_reply("a", 5) + &claude_reply("b", 7)));
    let agent = claude_agent(1, "/work", LONG_AGO);
    let mut store = store(&home);
    assert_eq!(output_tokens(&mut store, &agent), Some(12));
    fs::write(&path, claude_reply("c", 1)).unwrap();
    assert_eq!(output_tokens(&mut store, &agent), Some(1));
    fs::write(&path, claude_reply("c", 2)).unwrap();
    assert_eq!(output_tokens(&mut store, &agent), Some(2));
    fs::write(&path, claude_reply("d", 3) + &claude_reply("e", 4)).unwrap();
    assert_eq!(output_tokens(&mut store, &agent), Some(7));
}

#[test]
fn forgets_a_deleted_file() {
    let home = tempfile::tempdir().unwrap();
    let path = write(&home, "projects/-work/s.jsonl", &claude_reply("a", 5));
    let agent = claude_agent(1, "/work", LONG_AGO);
    let mut store = store(&home);
    assert_eq!(output_tokens(&mut store, &agent), Some(5));
    fs::remove_file(path).unwrap();
    assert_eq!(output_tokens(&mut store, &agent), None);
    assert!(store.logs.is_empty());
}

#[test]
fn process_record_selects_between_sessions_in_one_folder() {
    let home = tempfile::tempdir().unwrap();
    write(&home, "projects/-work/one.jsonl", &claude_reply("a", 5));
    write(&home, "projects/-work/two.jsonl", &claude_reply("b", 7));
    write(&home, "sessions/1.json", r#"{"pid":1,"sessionId":"two","startedAt":1000000}"#);
    let session = store(&home).sessions_of(&[claude_agent(1, "/work", LONG_AGO)]).remove(&1).unwrap();
    assert_eq!(session.matched_by, MatchKind::Exact);
    assert_eq!(session.tokens.unwrap().total().output, 7);
}

#[test]
fn finds_codex_sessions_in_dated_folders() {
    let home = tempfile::tempdir().unwrap();
    let content = concat!(
        r#"{"type":"session_meta","payload":{"cwd":"/work"}}"#,
        "\n",
        r#"{"type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":3,"output_tokens":4}}}}"#,
        "\n"
    );
    write(&home, "sessions/2026/01/02/rollout-x.jsonl", content);
    write(&home, "sessions/2026/01/02/notes.txt", content);
    let session = store(&home).sessions_of(&[codex_agent(1, "/work")]).remove(&1).unwrap();
    assert_eq!(session.matched_by, MatchKind::Folder);
    assert_eq!(session.tokens.unwrap().total(), TokenTotals { input: 3, cached: 0, output: 4 });
}

#[test]
fn matched_file_with_only_unknown_lines_has_unknown_values() {
    let home = tempfile::tempdir().unwrap();
    write(&home, "projects/-work/s.jsonl", "{\"type\":\"new\",\"cwd\":\"/work\"}\n\u{0}garbage\n");
    let session = store(&home).sessions_of(&[claude_agent(1, "/work", LONG_AGO)]).remove(&1).unwrap();
    assert_eq!((session.tokens, session.last_activity), (None, None));
}

#[test]
fn unknown_homes_give_no_sessions() {
    let mut store = SessionStore::new(SessionHomes::default());
    assert!(store.sessions_of(&[claude_agent(1, "/work", LONG_AGO), codex_agent(2, "/work")]).is_empty());
}

#[test]
fn adds_subagent_files_and_names_their_share() {
    let home = tempfile::tempdir().unwrap();
    write(&home, "projects/-work/s.jsonl", &claude_reply("a", 5));
    write(&home, "projects/-work/s/subagents/agent-1.jsonl", &(claude_reply("a", 5) + &claude_reply("b", 7)));
    write(&home, "projects/-work/s/subagents/deeper/agent-2.jsonl", &claude_reply("c", 100));
    write(&home, "projects/-work/s/subagents/agent-1.meta.json", "{}");
    write(&home, "projects/-work/other/subagents/agent-3.jsonl", &claude_reply("d", 1000));
    let agent = claude_agent(1, "/work", LONG_AGO);
    let mut store = store(&home);
    let tokens = |store: &mut SessionStore| {
        store.sessions_of(std::slice::from_ref(&agent)).remove(&1).unwrap().tokens.unwrap()
    };
    assert_eq!((tokens(&mut store).main.output, tokens(&mut store).subagents.output), (5, 107));

    fs::remove_file(home.path().join("projects/-work/s/subagents/deeper/agent-2.jsonl")).unwrap();
    assert_eq!(tokens(&mut store).subagents.output, 7);
    assert_eq!(store.logs.len(), 2);
}

#[test]
fn separates_subagent_lines_inside_the_main_file() {
    let home = tempfile::tempdir().unwrap();
    let marked = claude_reply("b", 7).replace("\"cwd\"", "\"isSidechain\":true,\"cwd\"");
    write(&home, "projects/-work/s.jsonl", &(claude_reply("a", 5) + &marked));
    let session = store(&home).sessions_of(&[claude_agent(1, "/work", LONG_AGO)]).remove(&1).unwrap();
    let tokens = session.tokens.unwrap();
    assert_eq!((tokens.main.output, tokens.subagents.output), (5, 7));
}
