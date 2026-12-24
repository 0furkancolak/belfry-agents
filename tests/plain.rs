//! Runs the program in plain mode against invented session files.

mod common;

use std::process::{Output, Stdio};

use common::{FakeAgent, Home, SECRET_MESSAGE};

fn claude_session(home: &Home) -> String {
    let folder = home.work_folder();
    let folder = folder.display();
    format!(
        r#"{{"type":"user","cwd":"{folder}","timestamp":"2026-01-02T03:04:05Z","message":{{"content":"{SECRET_MESSAGE}"}}}}
broken line {SECRET_MESSAGE}
{{"type":"assistant","timestamp":"2026-01-02T03:04:06Z","message":{{"id":"m","content":"{SECRET_MESSAGE}","usage":{{"input_tokens":1500,"output_tokens":321}}}}}}
{{"type":"assistant","message":{{"id":"unfinished","#
    )
}

fn codex_session(home: &Home) -> String {
    let folder = home.work_folder();
    let folder = folder.display();
    format!(
        r#"{{"type":"session_meta","timestamp":"2026-01-02T03:04:05Z","payload":{{"cwd":"{folder}"}}}}
{{"type":"event_msg","timestamp":"2026-01-02T03:04:06Z","payload":{{"type":"token_count","info":{{"total_token_usage":{{"input_tokens":5000,"cached_input_tokens":3000,"output_tokens":654}}}}}}}}
"#
    )
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn print_once(home: &Home) -> Output {
    let output = home.monitor().arg("--once").output().unwrap();
    assert!(output.status.success(), "{}", text(&output.stderr));
    output
}

/// Other agents may be running on the same machine, so the row is found by its process ID.
fn row_of(agent: &FakeAgent, output: &Output) -> String {
    let pid = agent.pid().to_string();
    let output = text(&output.stdout);
    let row = output.lines().find(|line| line.split_whitespace().nth(1) == Some(&pid));
    row.unwrap_or_else(|| panic!("no row for {pid} in:\n{output}")).to_owned()
}

fn assert_contains_all(row: &str, parts: &[&str]) {
    for part in parts {
        assert!(row.contains(part), "{part:?} is missing in {row:?}");
    }
}

#[test]
fn shows_tokens_of_both_tools_but_no_message_text() {
    let home = Home::new();
    let claude = FakeAgent::start("claude", &home);
    let codex = FakeAgent::start("codex", &home);
    home.write("claude/projects/-work/session.jsonl", &claude_session(&home));
    home.write("codex/sessions/2026/01/02/rollout-x.jsonl", &codex_session(&home));
    let output = print_once(&home);
    let folder = home.work_folder();
    let folder = folder.to_str().unwrap();
    assert_contains_all(&row_of(&claude, &output), &["claude", "1.5k?", "321?", "by folder", folder]);
    assert_contains_all(&row_of(&codex, &output), &["codex", "2.0k?", "3.0k?", "654?", "by folder", folder]);
    assert!(text(&output.stdout).contains("Total "));
    assert!(!text(&output.stdout).contains(SECRET_MESSAGE));
    assert!(output.stderr.is_empty());
}

#[test]
fn shows_unknown_without_session_files() {
    let home = Home::new();
    let agent = FakeAgent::start("claude", &home);
    assert_contains_all(&row_of(&agent, &print_once(&home)), &["claude", "unknown"]);
}

#[test]
fn leaves_the_session_folder_unchanged() {
    let home = Home::new();
    let _agent = FakeAgent::start("claude", &home);
    let content = claude_session(&home);
    home.write("claude/projects/-work/session.jsonl", &content);
    print_once(&home);
    let project = home.work_folder().parent().unwrap().join("claude/projects/-work");
    assert_eq!(std::fs::read_dir(&project).unwrap().count(), 1);
    assert_eq!(std::fs::read_to_string(project.join("session.jsonl")).unwrap(), content);
}

#[test]
fn prints_once_when_the_output_is_not_a_terminal() {
    let output = Home::new().monitor().output().unwrap();
    assert!(output.status.success());
    assert!(text(&output.stdout).contains("Total "));
}

#[test]
fn a_reader_that_stops_early_is_not_an_error() {
    let mut child =
        Home::new().monitor().arg("--once").stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    drop(child.stdout.take());
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
}

#[test]
fn explains_wrong_arguments() {
    let output = Home::new().monitor().args(["--interval", "0"]).output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(text(&output.stderr).contains("--interval needs a whole number from 1 to 3600"));
    assert!(output.stdout.is_empty());
}

#[test]
fn keeps_argument_errors_to_one_line() {
    for arguments in [["--colour", "--once"], ["--interval", "soon"]] {
        let output = Home::new().monitor().args(arguments).output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        let message = text(&output.stderr);
        assert_eq!(message.lines().count(), 1, "{message}");
        assert!(message.contains(arguments[0]) && message.contains("see --help"), "{message}");
    }
}

#[test]
fn json_names_the_share_of_subagents_without_message_text() {
    let home = Home::new();
    let agent = FakeAgent::start("claude", &home);
    home.write("claude/projects/-work/session.jsonl", &claude_session(&home));
    let subagent = claude_session(&home).replace("\"id\":\"m\"", "\"id\":\"other\"");
    home.write("claude/projects/-work/session/subagents/agent-1.jsonl", &subagent);
    let output = home.monitor().arg("--json").output().unwrap();
    assert!(output.status.success());
    assert!(!text(&output.stdout).contains(SECRET_MESSAGE));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let agents = report["agents"].as_array().unwrap();
    let agent = agents.iter().find(|row| row["pid"] == agent.pid()).unwrap();
    let tokens = &agent["session"]["tokens"];
    assert_eq!((&tokens["main"]["output"], &tokens["subagents"]["output"]), (&321.into(), &321.into()));
    assert_eq!(tokens["total"]["output"], 642);
    assert_eq!(agent["session"]["matched_by"], "folder_guess");
}

#[test]
fn adds_up_agents_in_one_folder() {
    let home = Home::new();
    let _agents = [FakeAgent::start("claude", &home), FakeAgent::start("codex", &home)];
    home.write("codex/sessions/2026/01/02/rollout-x.jsonl", &codex_session(&home));
    let output = text(&home.monitor().arg("--by-folder").output().unwrap().stdout);
    let folder = home.work_folder();
    let row = output.lines().find(|line| line.ends_with(folder.to_str().unwrap())).unwrap();
    assert_eq!(row.split_whitespace().next(), Some("2"));
    assert_contains_all(row, &["2.0k?", "3.0k?", "654?", "1 of 2"]);
}

#[cfg(not(feature = "gui"))]
#[test]
fn explains_how_to_get_the_window() {
    let output = Home::new().monitor().arg("--gui").output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("--features gui"));
}

#[cfg(all(feature = "gui", target_os = "linux"))]
#[test]
fn window_needs_a_display() {
    let mut command = Home::new().monitor();
    let output = command.arg("--gui").env_remove("DISPLAY").env_remove("WAYLAND_DISPLAY").output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("cannot open a window"));
}
