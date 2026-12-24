//! Finds Claude Code and Codex among all processes and sums up their process trees.

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Programs that can run an agent, or a wrapper around it, from a script file.
const INTERPRETERS: [&str; 6] = ["node", "bun", "sh", "bash", "zsh", "dash"];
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
    /// Run by an interpreter. It may be the agent itself or only a launcher for the native one.
    Script(Tool),
}

impl Program {
    fn tool(self) -> Tool {
        match self {
            Self::Native(tool) | Self::Script(tool) => tool,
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
    if [executable_name, called_as].into_iter().flatten().any(is_interpreter)
        && let Some(tool) = script_argument(command.arguments).and_then(tool_of_script)
    {
        return Some(Program::Script(tool));
    }
    [Some(command.name), executable_name, called_as]
        .into_iter()
        .flatten()
        .find_map(tool_named)
        .map(Program::Native)
}

fn is_interpreter(name: &OsStr) -> bool {
    INTERPRETERS.iter().any(|interpreter| name == *interpreter)
}

fn script_argument<'a>(arguments: &'a [&OsStr]) -> Option<&'a Path> {
    let is_flag = |argument: &OsStr| argument.as_encoded_bytes().starts_with(b"-");
    arguments.iter().skip(1).find(|argument| !is_flag(argument)).map(|script| Path::new(*script))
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

fn describe_agent(process: &ProcessInfo, tree: &ProcessTree, counted: &mut HashSet<u32>) -> Option<Agent> {
    let tool = process.program?.tool();
    if tree.is_launcher(process) {
        return None;
    }
    let root = tree.launcher_of(process).unwrap_or(process);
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
        self.children_of(process.pid).iter().any(|child| launches(process, child))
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
        (Some(Program::Script(outer)), Some(Program::Native(inner))) => outer == inner,
        _ => false,
    }
}
