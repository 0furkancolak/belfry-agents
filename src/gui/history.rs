//! Recent CPU and memory values of each process, for the charts.

#[cfg(test)]
mod tests;

use std::collections::{HashMap, VecDeque};
use std::time::Duration;

use crate::agents::Agent;
use crate::monitor::Snapshot;

/// Older samples are dropped, so memory use does not grow with time.
pub const MAX_SAMPLES: usize = 600;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    pub memory_bytes: u64,
    pub cpu_percent: f32,
}

type ProcessKey = (u32, Duration);

#[derive(Debug, Default)]
pub struct History {
    samples: HashMap<ProcessKey, VecDeque<Sample>>,
}

impl History {
    /// Adds one sample for each agent and forgets the agents that have ended.
    pub fn record(&mut self, snapshot: &Snapshot) {
        let running: HashMap<ProcessKey, Sample> =
            snapshot.rows.iter().map(|row| (key(&row.agent), sample(&row.agent))).collect();
        self.samples.retain(|process, _| running.contains_key(process));
        for (process, sample) in running {
            let samples = self.samples.entry(process).or_default();
            if samples.len() == MAX_SAMPLES {
                samples.pop_front();
            }
            samples.push_back(sample);
        }
    }

    /// Oldest first.
    pub fn of(&self, agent: &Agent) -> Vec<Sample> {
        self.samples.get(&key(agent)).into_iter().flatten().copied().collect()
    }
}

fn key(agent: &Agent) -> ProcessKey {
    (agent.pid, agent.started_at)
}

fn sample(agent: &Agent) -> Sample {
    Sample { memory_bytes: agent.memory_bytes, cpu_percent: agent.cpu_percent }
}
