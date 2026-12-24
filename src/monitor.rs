//! Combines processes and sessions into one snapshot.

use std::cmp::Reverse;
use std::io;
use std::time::SystemTime;

use crate::agents::{Agent, find_agents};
use crate::processes::ProcessSampler;
use crate::sessions::{Session, SessionHomes, SessionStore};

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub agent: Agent,
    pub session: Option<Session>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub taken_at: SystemTime,
    pub rows: Vec<Row>,
    pub agent_memory_bytes: u64,
    pub physical_memory_bytes: u64,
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
        let mut list = find_agents(&self.processes.sample());
        list.agents.sort_by_key(|agent| (Reverse(agent.memory_bytes), agent.pid));
        let mut sessions = self.sessions.sessions_of(&list.agents);
        let rows = list
            .agents
            .into_iter()
            .map(|agent| Row { session: sessions.remove(&agent.pid), agent })
            .collect();
        Snapshot {
            taken_at: SystemTime::now(),
            rows,
            agent_memory_bytes: list.total_memory_bytes,
            physical_memory_bytes: self.processes.physical_memory(),
        }
    }
}
