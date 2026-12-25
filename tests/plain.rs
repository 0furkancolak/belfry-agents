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

/// Asks for a window in an environment without a display.
#[cfg(all(feature = "gui", target_os = "linux"))]
fn window_without_display(home: &Home) -> std::process::Command {
    let mut command = home.monitor();
    command.arg("--gui").env_remove("DISPLAY").env_remove("WAYLAND_DISPLAY");
    command
}

#[cfg(all(feature = "gui", target_os = "linux"))]
#[test]
fn a_window_without_a_display_is_an_error() {
    let output = window_without_display(&Home::new()).output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("there is no display"), "{}", text(&output.stderr));
}

#[cfg(all(feature = "gui", target_os = "linux"))]
#[test]
fn an_unreachable_display_is_an_error() {
    let home = Home::new();
    let folder = home.work_folder();
    let mut command = window_without_display(&home);
    command.env("WAYLAND_DISPLAY", folder.join("no-such-socket")).env("XDG_RUNTIME_DIR", &folder);
    let output = command.output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("cannot open a window"), "{}", text(&output.stderr));
}

#[test]
fn csv_has_one_line_per_agent_and_no_message_text() {
    let home = Home::new();
    let agent = FakeAgent::start("claude", &home);
    home.write("claude/projects/-work/session.jsonl", &claude_session(&home));
    let output = home.monitor().arg("--csv").output().unwrap();
    let csv = text(&output.stdout);
    let row = csv.lines().find(|line| line.starts_with(&format!("claude,{},", agent.pid()))).unwrap();
    assert_contains_all(row, &[",idle,", ",true,1500,0,321,"]);
    assert!(csv.starts_with("tool,pid,status,") && !csv.contains(SECRET_MESSAGE));
}

#[test]
fn usage_adds_up_sessions_of_today_with_the_prices_of_the_user() {
    let home = Home::new();
    let now = humantime::format_rfc3339_seconds(std::time::SystemTime::now());
    let session = claude_session(&home).replace("2026-01-02T03:04:06Z", &now.to_string());
    let session = session.replace(r#""id":"m","#, r#""id":"m","model":"invented-1","#);
    home.write("claude/projects/-work/ended.jsonl", &session);
    let prices =
        r#"{"currency":"EUR","prices_per_million_tokens":{"invented":{"input":1000,"cached":0,"output":0}}}"#;
    home.write("config/belfry-agents/settings.json", prices);
    let output = home.monitor().arg("--usage").output().unwrap();
    let report = text(&output.stdout);
    assert_eq!(report.lines().count(), 9, "{report}");
    assert_contains_all(report.lines().last().unwrap(), &["7 days", "1.5k", "321", "1.50 EUR"]);
    assert!(!report.contains(SECRET_MESSAGE));
}

#[test]
fn explains_mistakes_in_the_settings() {
    let home = Home::new();
    home.write("config/belfry-agents/settings.json", r#"{"prises":{}}"#);
    let output = home.monitor().arg("--usage").output().unwrap();
    let message = text(&output.stderr);
    assert!(!output.status.success() && message.contains("settings.json") && message.contains("prises"));
    assert_eq!(message.lines().count(), 1);
}

/// The surroundings of a double click on macOS. Without a display the window reports an error at once.
#[cfg(target_os = "linux")]
#[test]
fn a_bundle_opens_the_window_without_arguments() {
    let program = std::path::Path::new(env!("CARGO_BIN_EXE_belfry-agents"));
    let folder = tempfile::tempdir_in(program.parent().unwrap()).unwrap();
    let program_folder = folder.path().join("belfry-agents.app/Contents/MacOS");
    std::fs::create_dir_all(&program_folder).unwrap();
    let bundled = program_folder.join("belfry-agents");
    // A copy could still be open for writing in a process that another test starts just now.
    std::fs::hard_link(program, &bundled).unwrap();
    let run = |arguments: &[&str]| {
        let mut command = std::process::Command::new(&bundled);
        command.args(arguments).env_clear().env("PATH", "/usr/bin:/bin").env("HOME", folder.path());
        command.current_dir("/").stdin(Stdio::null()).output().unwrap()
    };
    let output = run(&[]);
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("window"), "{}", text(&output.stderr));
    assert!(run(&["--once"]).status.success());
}
