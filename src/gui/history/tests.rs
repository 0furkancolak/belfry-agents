use super::*;
use crate::table::tests::snapshot;

fn snapshot_with_memory(memory_bytes: u64) -> Snapshot {
    let mut snapshot = snapshot();
    snapshot.rows[0].agent.memory_bytes = memory_bytes;
    snapshot
}

fn memory_history(history: &History) -> Vec<u64> {
    history.of(&snapshot().rows[0].agent).iter().map(|sample| sample.memory_bytes).collect()
}

#[test]
fn keeps_samples_in_order() {
    let mut history = History::default();
    [1, 2, 3].into_iter().for_each(|memory| history.record(&snapshot_with_memory(memory)));
    assert_eq!(memory_history(&history), [1, 2, 3]);
}

#[test]
fn drops_the_oldest_samples() {
    let mut history = History::default();
    let extra = 5;
    (0..(MAX_SAMPLES + extra) as u64).for_each(|memory| history.record(&snapshot_with_memory(memory)));
    let samples = memory_history(&history);
    assert_eq!((samples.len(), samples[0]), (MAX_SAMPLES, extra as u64));
}

#[test]
fn forgets_ended_and_replaced_processes() {
    let mut history = History::default();
    history.record(&snapshot_with_memory(1));
    let mut reused = snapshot_with_memory(2);
    reused.rows[0].agent.started_at += Duration::from_secs(1);
    history.record(&reused);
    assert!(memory_history(&history).is_empty());
    assert_eq!(history.samples.len(), reused.rows.len());
}
