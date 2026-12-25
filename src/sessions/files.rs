//! Lists session files without opening them.

use std::fs::{self, DirEntry};
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

/// Codex sorts its files into `sessions/<year>/<month>/<day>`.
const CODEX_FOLDER_DEPTH: usize = 3;
/// Subagents can be sorted into further folders, but not without end.
const SUBAGENT_FOLDER_DEPTH: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionFile {
    pub path: PathBuf,
    /// Since the Unix epoch.
    pub modified: Duration,
}

pub fn claude_sessions(home: &Path) -> Vec<SessionFile> {
    session_files_in_children(&home.join("projects"))
}

fn session_files_in_children(projects: &Path) -> Vec<SessionFile> {
    entries(projects).flat_map(|project| entries(&project.path())).filter_map(session_file).collect()
}

/// Files of the subagents a session started: `<session>/subagents`, next to `<session>.jsonl`.
pub fn claude_subagents(session_file: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    collect_nested(&session_file.with_extension("").join("subagents"), SUBAGENT_FOLDER_DEPTH, &mut files);
    files.into_iter().map(|file| file.path).collect()
}

pub fn codex_sessions(home: &Path) -> Vec<SessionFile> {
    let mut files = Vec::new();
    collect_nested(&home.join("sessions"), CODEX_FOLDER_DEPTH, &mut files);
    files
}

fn collect_nested(folder: &Path, remaining_depth: usize, files: &mut Vec<SessionFile>) {
    for entry in entries(folder) {
        let is_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
        if !is_folder {
            files.extend(session_file(entry));
        } else if remaining_depth > 0 {
            collect_nested(&entry.path(), remaining_depth - 1, files);
        }
    }
}

/// A missing or unreadable folder simply has no sessions to show.
fn entries(folder: &Path) -> impl Iterator<Item = DirEntry> + use<> {
    fs::read_dir(folder).into_iter().flatten().flatten()
}

fn session_file(entry: DirEntry) -> Option<SessionFile> {
    let path = entry.path();
    let metadata = entry.metadata().ok()?;
    if !metadata.is_file() || path.extension()? != "jsonl" {
        return None;
    }
    let modified = metadata.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some(SessionFile { path, modified })
}
