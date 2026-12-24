//! Finds Claude Code and Codex among all processes and sums up their process trees.

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::Duration;

const SHELLS: [&str; 4] = ["sh", "bash", "zsh", "dash"];
const JAVASCRIPT_RUNTIMES: [&str; 2] = ["node", "bun"];
const CLAUDE_PACKAGE_SCRIPT: &str = "claude-code/cli.js";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tool {
    Claude,
    Codex,
}

/// How an agent process was started.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Program {
    Native(Tool),
    /// Run by a JavaScript runtime. It may be the agent itself or only a launcher for the native one.
    JavaScript(Tool),
    /// A shell script named like the agent. It can only be a launcher.
    ShellWrapper(Tool),
}

impl Program {
    fn tool(self) -> Tool {
        match self {
            Self::Native(tool) | Self::JavaScript(tool) | Self::ShellWrapper(tool) => tool,
        }
    }
}

pub struct CommandLine<'a> {
    pub name: &'a OsStr,
    pub executable: Option<&'a Path>,
    pub arguments: &'a [&'a OsStr],
}

#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub parent: Option<u32>,
    pub program: Option<Program>,
    pub folder: Option<PathBuf>,
    pub memory_bytes: u64,
    /// 100 means one full core.
    pub cpu_percent: f32,
    /// Since the Unix epoch.
    pub started_at: Duration,
    pub running_time: Duration,
}

/// One running agent. Memory and CPU include its launcher and all of its child processes.
#[derive(Debug, Clone, PartialEq)]
pub struct Agent {
    pub tool: Tool,
    pub pid: u32,
    pub folder: Option<PathBuf>,
    pub memory_bytes: u64,
    pub cpu_percent: f32,
    pub started_at: Duration,
    pub running_time: Duration,
}

#[derive(Debug, Default, PartialEq)]
pub struct AgentList {
    pub agents: Vec<Agent>,
    /// Counts every process once, even when one agent runs inside another.
    pub total_memory_bytes: u64,
}

pub fn identify(command: &CommandLine) -> Option<Program> {
    let executable_name = command.executable.and_then(Path::file_name);
    let called_as = command.arguments.first().and_then(|argument| Path::new(argument).file_name());
    let runs_in = |programs: &[&str]| {
        [executable_name, called_as]
            .into_iter()
            .flatten()
            .any(|name| programs.iter().any(|program| name == *program))
    };
    if runs_in(&SHELLS) {
        return script_argument(command.arguments, is_shell_command_flag)
            .and_then(tool_of_script)
            .map(Program::ShellWrapper);
    }
    if runs_in(&JAVASCRIPT_RUNTIMES)
        && let Some(tool) =
            script_argument(command.arguments, is_javascript_code_flag).and_then(tool_of_script)
    {
        return Some(Program::JavaScript(tool));
    }
    tool_by_name(command.name, executable_name, called_as).map(Program::Native)
}

/// The agents start their own executable under other names for helpers such as `rg`, so the name a
/// program was called with decides. The other names only count when that one is not readable.
fn tool_by_name(name: &OsStr, executable_name: Option<&OsStr>, called_as: Option<&OsStr>) -> Option<Tool> {
    match called_as {
        Some(called_as) => tool_named(called_as),
        None => tool_named(name).or_else(|| tool_named(executable_name?)),
    }
}

/// The script file, or `None` when a flag says that the code itself is on the command line.
fn script_argument<'a>(arguments: &'a [&OsStr], is_code_flag: impl Fn(&[u8]) -> bool) -> Option<&'a Path> {
    for argument in arguments.iter().skip(1) {
        let text = argument.as_encoded_bytes();
        if !text.starts_with(b"-") {
            return Some(Path::new(*argument));
        }
        if is_code_flag(text) {
            return None;
        }
    }
    None
}

/// Short shell flags can be combined, as in `-lc`.
fn is_shell_command_flag(flag: &[u8]) -> bool {
    !flag.starts_with(b"--") && flag.contains(&b'c')
}

fn is_javascript_code_flag(flag: &[u8]) -> bool {
    [b"-e".as_slice(), b"--eval", b"-p", b"--print", b"-pe"].contains(&flag)
}

fn tool_of_script(script: &Path) -> Option<Tool> {
    if script.ends_with(CLAUDE_PACKAGE_SCRIPT) {
        return Some(Tool::Claude);
    }
    if script.file_name()? == "codex.js" {
        return Some(Tool::Codex);
    }
    tool_named(script.file_name()?)
}

/// Case matters: `Claude` is the desktop application, `claude` is Claude Code.
fn tool_named(name: &OsStr) -> Option<Tool> {
    match name.to_str()? {
        "claude" => Some(Tool::Claude),
        "codex" => Some(Tool::Codex),
        _ => None,
    }
}

pub fn find_agents(processes: &[ProcessInfo]) -> AgentList {
    let tree = ProcessTree::new(processes);
    let mut counted = HashSet::new();
    let agents =
        processes.iter().filter_map(|process| describe_agent(process, &tree, &mut counted)).collect();
    let total_memory_bytes =
        counted.iter().filter_map(|pid| tree.by_pid.get(pid)).map(|p| p.memory_bytes).sum();
    AgentList { agents, total_memory_bytes }
}

fn describe_agent<'a>(
    process: &'a ProcessInfo,
    tree: &ProcessTree<'a>,
    counted: &mut HashSet<u32>,
) -> Option<Agent> {
    let tool = process.program?.tool();
    if tree.is_launcher(process) {
        return None;
    }
    let root = tree.outermost_launcher_of(process);
    let members = tree.with_descendants(root);
    counted.extend(members.iter().map(|member| member.pid));
    Some(Agent {
        tool,
        pid: process.pid,
        folder: process.folder.clone(),
        memory_bytes: members.iter().map(|member| member.memory_bytes).sum(),
        cpu_percent: members.iter().map(|member| member.cpu_percent).sum(),
        started_at: process.started_at,
        running_time: process.running_time,
    })
}

struct ProcessTree<'a> {
    by_pid: HashMap<u32, &'a ProcessInfo>,
    children: HashMap<u32, Vec<&'a ProcessInfo>>,
}

impl<'a> ProcessTree<'a> {
    fn new(processes: &'a [ProcessInfo]) -> Self {
        let by_pid = processes.iter().map(|process| (process.pid, process)).collect();
        let mut children: HashMap<u32, Vec<&ProcessInfo>> = HashMap::new();
        for process in processes {
            if let Some(parent) = process.parent {
                children.entry(parent).or_default().push(process);
            }
        }
        Self { by_pid, children }
    }

    fn children_of(&self, pid: u32) -> &[&'a ProcessInfo] {
        self.children.get(&pid).map_or(&[], Vec::as_slice)
    }

    fn is_launcher(&self, process: &ProcessInfo) -> bool {
        matches!(process.program, Some(Program::ShellWrapper(_)))
            || self.children_of(process.pid).iter().any(|child| launches(process, child))
    }

    /// Launchers can be chained: a shell wrapper may start a script that starts the native program.
    fn outermost_launcher_of(&self, process: &'a ProcessInfo) -> &'a ProcessInfo {
        let mut seen = HashSet::from([process.pid]);
        let mut outermost = process;
        while let Some(parent) = self.launcher_of(outermost).filter(|parent| seen.insert(parent.pid)) {
            outermost = parent;
        }
        outermost
    }

    fn launcher_of(&self, process: &ProcessInfo) -> Option<&'a ProcessInfo> {
        let parent = *self.by_pid.get(&process.parent?)?;
        launches(parent, process).then_some(parent)
    }

    fn with_descendants(&self, root: &'a ProcessInfo) -> Vec<&'a ProcessInfo> {
        let mut seen = HashSet::from([root.pid]);
        let mut members = vec![root];
        let mut next = 0;
        while let Some(member) = members.get(next) {
            let children = self.children_of(member.pid);
            members.extend(children.iter().filter(|child| seen.insert(child.pid)));
            next += 1;
        }
        members
    }
}

fn launches(parent: &ProcessInfo, child: &ProcessInfo) -> bool {
    match (parent.program, child.program) {
        (Some(Program::ShellWrapper(outer)), Some(inner)) => outer == inner.tool(),
        (Some(Program::JavaScript(outer)), Some(Program::Native(inner))) => outer == inner,
        _ => false,
    }
}
