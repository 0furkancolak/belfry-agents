use super::*;

const MEGABYTE: u64 = 1024 * 1024;

fn identify_words(executable: &str, line: &str) -> Option<Program> {
    let arguments: Vec<&OsStr> = line.split_whitespace().map(OsStr::new).collect();
    let executable = Path::new(executable);
    let name = executable.file_name().unwrap();
    identify(&CommandLine { name, executable: Some(executable), arguments: &arguments })
}

fn process(pid: u32, parent: u32, program: Option<Program>) -> ProcessInfo {
    ProcessInfo {
        pid,
        parent: Some(parent),
        program,
        folder: Some("/work".into()),
        memory_bytes: 10 * MEGABYTE,
        cpu_percent: 5.0,
        started_at: Duration::from_secs(100),
        running_time: Duration::from_secs(60),
    }
}

const CLAUDE: Option<Program> = Some(Program::Native(Tool::Claude));
const CLAUDE_WRAPPER: Option<Program> = Some(Program::ShellWrapper(Tool::Claude));
const CLAUDE_SCRIPT: Option<Program> = Some(Program::JavaScript(Tool::Claude));
const CODEX: Option<Program> = Some(Program::Native(Tool::Codex));
const CODEX_SCRIPT: Option<Program> = Some(Program::JavaScript(Tool::Codex));

/// Counts every process once.
fn own_memory(agents: &[Agent]) -> u64 {
    agents.iter().map(|agent| agent.own.memory_bytes).sum()
}

#[test]
fn identifies_native_programs() {
    assert_eq!(identify_words("/opt/bin/claude", "claude --resume"), CLAUDE);
    assert_eq!(identify_words("/opt/bin/codex", "/opt/bin/codex exec"), CODEX);
}

#[test]
fn identifies_versioned_executable_by_the_name_it_was_called_with() {
    assert_eq!(identify_words("/home/u/.local/share/claude/versions/2.1.0", "claude"), CLAUDE);
}

#[test]
fn identifies_scripts_behind_an_interpreter() {
    let package = "node --no-warnings /lib/node_modules/@anthropic-ai/claude-code/cli.js";
    assert_eq!(identify_words("/usr/bin/node", package), CLAUDE_SCRIPT);
    assert_eq!(identify_words("/usr/bin/node", "node /usr/bin/codex exec"), CODEX_SCRIPT);
    assert_eq!(identify_words("/usr/bin/node", "node /lib/codex/bin/codex.js"), CODEX_SCRIPT);
    assert_eq!(identify_words("/bin/bash", "bash /home/u/bin/claude"), CLAUDE_WRAPPER);
}

#[test]
fn ignores_other_programs() {
    assert_eq!(identify_words("/Applications/Claude.app/Contents/MacOS/Claude", "Claude"), None);
    assert_eq!(identify_words("/usr/bin/vim", "vim claude"), None);
    assert_eq!(identify_words("/usr/bin/node", "node server.js claude"), None);
    assert_eq!(identify_words("/usr/bin/node", "node"), None);
}

#[test]
fn identifies_process_without_readable_command_line() {
    let command = CommandLine { name: OsStr::new("codex"), executable: None, arguments: &[] };
    assert_eq!(identify(&command), CODEX);
}

#[test]
fn sums_all_descendants_and_leaves_out_unrelated_processes() {
    let processes = [
        process(1, 0, None),
        process(10, 1, CLAUDE),
        process(11, 10, None),
        process(12, 11, None),
        process(20, 1, None),
    ];
    let list = find_agents(&processes);
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].memory_bytes, 30 * MEGABYTE);
    assert_eq!(list[0].cpu_percent, 15.0);
    assert_eq!(own_memory(&list), 30 * MEGABYTE);
}

#[test]
fn nested_agent_has_its_own_row_but_is_counted_once_in_the_total() {
    let processes = [process(10, 1, CLAUDE), process(11, 10, None), process(12, 11, CODEX)];
    let list = find_agents(&processes);
    let memory_of = |pid| list.iter().find(|agent| agent.pid == pid).unwrap().memory_bytes;
    assert_eq!(memory_of(10), 30 * MEGABYTE);
    assert_eq!(memory_of(12), 10 * MEGABYTE);
    let own_memory_of = |pid| list.iter().find(|agent| agent.pid == pid).unwrap().own.memory_bytes;
    assert_eq!((own_memory_of(10), own_memory_of(12)), (20 * MEGABYTE, 10 * MEGABYTE));
    assert_eq!(own_memory(&list), 30 * MEGABYTE);
}

#[test]
fn launcher_and_native_program_share_one_row() {
    let processes = [process(10, 1, CODEX_SCRIPT), process(11, 10, CODEX), process(12, 11, None)];
    let list = find_agents(&processes);
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].pid, 11);
    assert_eq!(list[0].memory_bytes, 30 * MEGABYTE);
}

#[test]
fn script_without_native_child_is_the_agent() {
    let list = find_agents(&[process(10, 1, CODEX_SCRIPT), process(11, 10, None)]);
    assert_eq!(list[0].pid, 10);
}

#[test]
fn survives_a_cycle_in_the_parent_links() {
    let list = find_agents(&[process(10, 11, CLAUDE), process(11, 10, None)]);
    assert_eq!(own_memory(&list), 20 * MEGABYTE);
}

#[test]
fn ignores_code_given_on_the_command_line() {
    assert_eq!(identify_words("/bin/bash", "bash -c sleep 200; : /x/claude"), None);
    let command_text = [OsStr::new("bash"), OsStr::new("-lc"), OsStr::new("sleep 200; : /x/claude")];
    let shell = Some(Path::new("/bin/bash"));
    let command = CommandLine { name: OsStr::new("bash"), executable: shell, arguments: &command_text };
    assert_eq!(identify(&command), None);
    assert_eq!(identify_words("/usr/bin/node", "node -e /x/claude"), None);
}

#[test]
fn ignores_helpers_that_reuse_the_agent_executable() {
    assert_eq!(identify_words("/opt/bin/claude", "rg --files"), None);
    assert_eq!(identify_words("/opt/bin/codex", "/tmp/apply_patch"), None);
}

#[test]
fn shell_wrapper_and_script_share_one_row() {
    let list = find_agents(&[process(10, 1, CLAUDE_WRAPPER), process(11, 10, CLAUDE_SCRIPT)]);
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].pid, 11);
    assert_eq!(list[0].memory_bytes, 20 * MEGABYTE);
}

#[test]
fn chain_of_launchers_shares_one_row() {
    let wrapper = Some(Program::ShellWrapper(Tool::Codex));
    let processes = [process(10, 1, wrapper), process(11, 10, CODEX_SCRIPT), process(12, 11, CODEX)];
    let list = find_agents(&processes);
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].pid, 12);
    assert_eq!(list[0].memory_bytes, 30 * MEGABYTE);
}

#[test]
fn shell_wrapper_alone_is_not_an_agent() {
    assert!(find_agents(&[process(10, 1, CLAUDE_WRAPPER)]).is_empty());
}

#[cfg(windows)]
#[test]
fn identifies_programs_of_windows() {
    let identify_program = |executable: &str, script: &str| {
        let arguments = [OsStr::new(executable), OsStr::new(script)];
        let executable = Path::new(executable);
        identify(&CommandLine {
            name: executable.file_name().unwrap(),
            executable: Some(executable),
            arguments: &arguments,
        })
    };
    let npm = r"C:\Users\u\AppData\Roaming\npm\node_modules";
    let cases = [
        (r"C:\Users\u\.local\bin\claude.exe", "--resume".to_owned(), CLAUDE),
        (r"C:\tools\codex.EXE", "exec".to_owned(), CODEX),
        (r"C:\nodejs\node.exe", format!(r"{npm}\@anthropic-ai\claude-code\cli.js"), CLAUDE_SCRIPT),
        (r"C:\nodejs\node.exe", format!(r"{npm}\@openai\codex\bin\codex.js"), CODEX_SCRIPT),
        (r"C:\Users\u\AppData\Local\AnthropicClaude\app-1.0.0\claude.exe", String::new(), None),
        (r"C:\Program Files\WindowsApps\Claude_1.0.0.0_x64__x\app\claude.exe", String::new(), None),
    ];
    for (executable, script, expected) in cases {
        assert_eq!(identify_program(executable, &script), expected, "{executable} {script}");
    }
}

#[cfg(windows)]
#[test]
fn a_later_process_with_the_id_of_a_parent_is_not_the_parent() {
    let late = ProcessInfo { started_at: Duration::from_secs(200), ..process(10, 1, CLAUDE) };
    let list = find_agents(&[late, process(11, 10, None)]);
    assert_eq!(list[0].memory_bytes, 10 * MEGABYTE);
}
