//! Combines processes and sessions into one snapshot.

use std::cmp::Reverse;
use std::io;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, SystemTime};

use crate::agents::{Agent, Tool, find_agents};
use crate::processes::{CPU_SAMPLE_TIME, ProcessSampler};
use crate::sessions::{MatchKind, Session, SessionHomes, SessionStore, TokenTotals};

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub agent: Agent,
    pub session: Option<Session>,
}

impl Row {
    /// True when the session was only matched by its folder.
    pub fn is_guessed(&self) -> bool {
        self.session.as_ref().is_some_and(|session| session.matched_by == MatchKind::Folder)
    }

    /// `None` for Codex, which does not say which sessions are subagents.
    pub fn subagent_tokens(&self) -> Option<TokenTotals> {
        match self.agent.tool {
            Tool::Claude => Some(self.session.as_ref()?.tokens?.subagents),
            Tool::Codex => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub taken_at: SystemTime,
    pub rows: Vec<Row>,
    pub agent_memory_bytes: u64,
    pub physical_memory_bytes: u64,
}

/// Takes snapshots in the background, because the first read of large session files takes a while.
/// The thread only reads, and ends with the program or when nobody receives its snapshots.
pub fn watch(mut monitor: Monitor, interval: Duration) -> Receiver<Snapshot> {
    let (sender, receiver) = mpsc::sync_channel(1);
    thread::spawn(move || {
        thread::sleep(CPU_SAMPLE_TIME);
        while sender.send(monitor.snapshot()).is_ok() {
            thread::sleep(interval);
        }
    });
    receiver
}

pub struct Monitor {
    processes: ProcessSampler,
    sessions: SessionStore,
}

impl Monitor {
    pub fn new(homes: SessionHomes) -> io::Result<Self> {
        Ok(Self { processes: ProcessSampler::new()?, sessions: SessionStore::new(homes) })
    }

    pub fn snapshot(&mut self) -> Snapshot {
        let mut agents = find_agents(&self.processes.sample());
        agents.sort_by_key(|agent| (Reverse(agent.memory_bytes), agent.pid));
        let mut sessions = self.sessions.sessions_of(&agents);
        let agent_memory_bytes = agents.iter().map(|agent| agent.own.memory_bytes).sum();
        let rows =
            agents.into_iter().map(|agent| Row { session: sessions.remove(&agent.pid), agent }).collect();
        Snapshot {
            taken_at: SystemTime::now(),
            rows,
            agent_memory_bytes,
            physical_memory_bytes: self.processes.physical_memory(),
        }
    }
}
