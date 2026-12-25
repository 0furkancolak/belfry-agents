//! Which agents are shown.

#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::time::SystemTime;

use crate::agents::Tool;
use crate::format;
use crate::monitor::Row;
use crate::status::Status;
use crate::table::tool_name;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Filter {
    /// Lower case. Empty matches everything.
    text: String,
    pub tool: Option<Tool>,
    pub status: Option<Status>,
    pub folder: Option<PathBuf>,
}

impl Filter {
    /// Searches the tool, the folder in its short and its full form, and the process ID.
    pub fn set_text(&mut self, text: &str) {
        self.text = text.trim().to_lowercase();
    }

    pub fn is_active(&self) -> bool {
        *self != Self::default()
    }

    pub fn matches(&self, row: &Row, now: SystemTime) -> bool {
        self.tool.is_none_or(|tool| tool == row.agent.tool)
            && self.status.is_none_or(|status| status == Status::of(row, now))
            && self.folder.as_ref().is_none_or(|folder| row.agent.folder.as_ref() == Some(folder))
            && self.matches_text(row)
    }

    fn matches_text(&self, row: &Row) -> bool {
        let agent = &row.agent;
        let home = std::env::home_dir();
        let has_text = |text: String| text.to_lowercase().contains(&self.text);
        tool_name(agent.tool).contains(&self.text)
            || agent.pid.to_string().contains(&self.text)
            || agent.folder.as_ref().is_some_and(|folder| {
                has_text(format::folder(folder, home.as_deref())) || has_text(folder.display().to_string())
            })
    }
}
