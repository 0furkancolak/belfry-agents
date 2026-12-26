//! Finds Claude Code and Codex among all processes and sums up their process trees.

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::Duration;

const SHELLS: [&str; 4] = ["sh", "bash", "zsh", "dash"];
const JAVASCRIPT_RUNTIMES: [&str; 2] = ["node", "bun"];
/// Parts of the path of the Claude desktop application on Windows. There it is called `claude.exe`
/// like Claude Code.
const DESKTOP_FOLDERS: [&str; 2] = ["AnthropicClaude", "Claude_"];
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
    /// Without agents that run inside this one, so that a sum over agents counts every process once.
    pub own: OwnUsage,
    pub started_at: Duration,
    pub running_time: Duration,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct OwnUsage {
    pub memory_bytes: u64,
    pub cpu_percent: f32,
}

impl Agent {
    /// The system reuses process IDs, so the start time has to match as well.
    pub fn is_same_process(&self, other: &Self) -> bool {
        (self.pid, self.started_at) == (other.pid, other.started_at)
    }
}

pub fn identify(command: &CommandLine) -> Option<Program> {
    if cfg!(windows) && command.executable.is_some_and(is_desktop_application) {
        return None;
    }
    let executable_name = command.executable.and_then(program_name);
    let called_as = command.arguments.first().and_then(|argument| program_name(Path::new(argument)));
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
        None => program_name(Path::new(name))
            .and_then(tool_named)
            .or_else(|| executable_name.and_then(tool_named)),
    }
}

/// The name of a program without its folder, and on Windows without `.exe`.
fn program_name(path: &Path) -> Option<&OsStr> {
    let is_exe = path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("exe"));
    if cfg!(windows) && is_exe { path.file_stem() } else { path.file_name() }
}

fn is_desktop_application(executable: &Path) -> bool {
    let folders = executable.components().map(|component| component.as_os_str().to_string_lossy());
    folders.into_iter().any(|folder| DESKTOP_FOLDERS.iter().any(|start| folder.starts_with(start)))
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

pub fn find_agents(processes: &[ProcessInfo]) -> Vec<Agent> {
    let tree = ProcessTree::new(processes);
    let found: Vec<FoundAgent> = processes.iter().filter_map(|process| tree.find_agent(process)).collect();
    let roots: HashSet<u32> = found.iter().map(|agent| agent.root.pid).collect();
    let mut counted = HashSet::new();
    found.iter().map(|agent| describe_agent(agent, &tree, &roots, &mut counted)).collect()
}

struct FoundAgent<'a> {
    tool: Tool,
    process: &'a ProcessInfo,
    /// The outermost launcher, or the agent process itself.
    root: &'a ProcessInfo,
}

fn describe_agent(
    agent: &FoundAgent,
    tree: &ProcessTree,
    roots: &HashSet<u32>,
    counted: &mut HashSet<u32>,
) -> Agent {
    let members = tree.descendants(agent.root, |_| true);
    let mut own_members = tree.descendants(agent.root, |child| !roots.contains(&child.pid));
    own_members.retain(|member| counted.insert(member.pid));
    Agent {
        tool: agent.tool,
        pid: agent.process.pid,
        folder: agent.process.folder.clone(),
        memory_bytes: memory_of(&members),
        cpu_percent: cpu_of(&members),
        own: OwnUsage { memory_bytes: memory_of(&own_members), cpu_percent: cpu_of(&own_members) },
        started_at: agent.process.started_at,
        running_time: agent.process.running_time,
    }
}

fn memory_of(processes: &[&ProcessInfo]) -> u64 {
    processes.iter().map(|process| process.memory_bytes).sum()
}

fn cpu_of(processes: &[&ProcessInfo]) -> f32 {
    processes.iter().map(|process| process.cpu_percent).sum()
}

struct ProcessTree<'a> {
    by_pid: HashMap<u32, &'a ProcessInfo>,
    children: HashMap<u32, Vec<&'a ProcessInfo>>,
}

impl<'a> ProcessTree<'a> {
    fn new(processes: &'a [ProcessInfo]) -> Self {
        let by_pid: HashMap<u32, &ProcessInfo> =
            processes.iter().map(|process| (process.pid, process)).collect();
        let mut children: HashMap<u32, Vec<&ProcessInfo>> = HashMap::new();
        for process in processes {
            if let Some(parent) = process.parent
                && !is_reused(parent, process, &by_pid)
            {
                children.entry(parent).or_default().push(process);
            }
        }
        Self { by_pid, children }
    }

    fn children_of(&self, pid: u32) -> &[&'a ProcessInfo] {
        self.children.get(&pid).map_or(&[], Vec::as_slice)
    }

    fn find_agent(&self, process: &'a ProcessInfo) -> Option<FoundAgent<'a>> {
        let tool = process.program?.tool();
        if self.is_launcher(process) {
            return None;
        }
        Some(FoundAgent { tool, process, root: self.outermost_launcher_of(process) })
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
        let is_parent = !is_reused(parent.pid, process, &self.by_pid);
        (is_parent && launches(parent, process)).then_some(parent)
    }

    /// The process itself, its children that are wanted, their children and so on.
    fn descendants(
        &self,
        root: &'a ProcessInfo,
        is_wanted: impl Fn(&ProcessInfo) -> bool,
    ) -> Vec<&'a ProcessInfo> {
        let mut seen = HashSet::from([root.pid]);
        let mut members = vec![root];
        let mut next = 0;
        while let Some(member) = members.get(next) {
            let children = self.children_of(member.pid).iter();
            members.extend(children.filter(|child| is_wanted(child) && seen.insert(child.pid)));
            next += 1;
        }
        members
    }
}

/// Windows keeps naming a parent that has ended, and may give its ID to a later process.
fn is_reused(parent: u32, child: &ProcessInfo, by_pid: &HashMap<u32, &ProcessInfo>) -> bool {
    cfg!(windows) && by_pid.get(&parent).is_some_and(|parent| parent.started_at > child.started_at)
}

fn launches(parent: &ProcessInfo, child: &ProcessInfo) -> bool {
    match (parent.program, child.program) {
        (Some(Program::ShellWrapper(outer)), Some(inner)) => outer == inner.tool(),
        (Some(Program::JavaScript(outer)), Some(Program::Native(inner))) => outer == inner,
        _ => false,
    }
}
