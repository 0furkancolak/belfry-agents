//! One session file together with what has been learned from it so far.

use std::io;
use std::ops::ControlFlow;
use std::path::PathBuf;
use std::time::SystemTime;

use super::SessionParser;
use super::activity::ActivityLog;
use super::claude::ClaudeParser;
use super::codex::CodexParser;
use super::ledger::TokenLedger;
use super::tail::{Tail, open_regular};
use crate::agents::Tool;

pub struct SessionLog {
    tool: Tool,
    path: PathBuf,
    tail: Tail,
    parser: Box<dyn SessionParser>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReadUntil {
    FolderIsKnown,
    EndOfFile,
}

impl SessionLog {
    pub fn new(tool: Tool, path: PathBuf) -> Self {
        Self { tool, path, tail: Tail::new(), parser: new_parser(tool) }
    }

    pub fn tool(&self) -> Tool {
        self.tool
    }

    /// Reads only the beginning of the file, because most files belong to other folders.
    pub fn folder(&mut self) -> Option<PathBuf> {
        if self.parser.folder().is_none() {
            self.read_ignoring_errors(ReadUntil::FolderIsKnown);
        }
        self.parser.folder().map(Into::into)
    }

    pub fn read_to_end(&mut self) {
        self.read_ignoring_errors(ReadUntil::EndOfFile);
    }

    pub fn ledger(&self) -> &TokenLedger {
        self.parser.ledger()
    }

    pub fn activity(&self) -> &ActivityLog {
        self.parser.activity()
    }

    pub fn last_activity(&self) -> Option<SystemTime> {
        self.parser.last_activity()
    }

    /// The file may vanish or be unreadable at any time. Then the values known so far remain.
    fn read_ignoring_errors(&mut self, until: ReadUntil) {
        let _ = self.read(until);
    }

    fn read(&mut self, until: ReadUntil) -> io::Result<()> {
        let mut file = open_regular(&self.path)?;
        if self.tail.is_outdated(&mut file)? {
            self.tail = Tail::new();
            self.parser = new_parser(self.tool);
        }
        let parser = &mut self.parser;
        self.tail.read_new_lines(&mut file, |line| {
            parser.read_line(line);
            if until == ReadUntil::FolderIsKnown && parser.folder().is_some() {
                return ControlFlow::Break(());
            }
            ControlFlow::Continue(())
        })
    }
}

fn new_parser(tool: Tool) -> Box<dyn SessionParser> {
    match tool {
        Tool::Claude => Box::new(ClaudeParser::default()),
        Tool::Codex => Box::new(CodexParser::default()),
    }
}
