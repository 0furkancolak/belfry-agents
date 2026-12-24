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
const CODEX: Option<Program> = Some(Program::Native(Tool::Codex));
const CODEX_SCRIPT: Option<Program> = Some(Program::Script(Tool::Codex));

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
    let claude_script = Some(Program::Script(Tool::Claude));
    let package = "node --no-warnings /lib/node_modules/@anthropic-ai/claude-code/cli.js";
    assert_eq!(identify_words("/usr/bin/node", package), claude_script);
    assert_eq!(identify_words("/usr/bin/node", "node /usr/bin/codex exec"), CODEX_SCRIPT);
    assert_eq!(identify_words("/usr/bin/node", "node /lib/codex/bin/codex.js"), CODEX_SCRIPT);
    assert_eq!(identify_words("/bin/bash", "bash /home/u/bin/claude"), claude_script);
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
    assert_eq!(list.agents.len(), 1);
    assert_eq!(list.agents[0].memory_bytes, 30 * MEGABYTE);
    assert_eq!(list.agents[0].cpu_percent, 15.0);
    assert_eq!(list.total_memory_bytes, 30 * MEGABYTE);
}

#[test]
fn nested_agent_has_its_own_row_but_is_counted_once_in_the_total() {
    let processes = [process(10, 1, CLAUDE), process(11, 10, None), process(12, 11, CODEX)];
    let list = find_agents(&processes);
    let memory_of = |pid| list.agents.iter().find(|agent| agent.pid == pid).unwrap().memory_bytes;
    assert_eq!(memory_of(10), 30 * MEGABYTE);
    assert_eq!(memory_of(12), 10 * MEGABYTE);
    assert_eq!(list.total_memory_bytes, 30 * MEGABYTE);
}

#[test]
fn launcher_and_native_program_share_one_row() {
    let processes = [process(10, 1, CODEX_SCRIPT), process(11, 10, CODEX), process(12, 11, None)];
    let list = find_agents(&processes);
    assert_eq!(list.agents.len(), 1);
    assert_eq!(list.agents[0].pid, 11);
    assert_eq!(list.agents[0].memory_bytes, 30 * MEGABYTE);
}

#[test]
fn script_without_native_child_is_the_agent() {
    let list = find_agents(&[process(10, 1, CODEX_SCRIPT), process(11, 10, None)]);
    assert_eq!(list.agents[0].pid, 10);
}

#[test]
fn survives_a_cycle_in_the_parent_links() {
    let list = find_agents(&[process(10, 11, CLAUDE), process(11, 10, None)]);
    assert_eq!(list.total_memory_bytes, 20 * MEGABYTE);
}
