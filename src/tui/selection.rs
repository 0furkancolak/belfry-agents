//! Keeps the selection on the same process while the order of the rows changes.

use crate::agents::Agent;
use crate::monitor::Row;

/// Returns the new position of the selected process. If it has ended, the closest row that is still
/// there takes over, preferring the ones below.
pub fn follow(before: &[Row], selected: usize, after: &[Row]) -> Option<usize> {
    let selected = selected.min(before.len());
    let (above, from_selected) = before.split_at(selected);
    let closest_first = from_selected.iter().chain(above.iter().rev());
    let position_after = |row: &Row| after.iter().position(|other| is_same_process(&other.agent, &row.agent));
    let first_row = (!after.is_empty()).then_some(0);
    closest_first.map(position_after).find(Option::is_some).flatten().or(first_row)
}

/// The system reuses process IDs, so the start time has to match as well.
fn is_same_process(one: &Agent, other: &Agent) -> bool {
    (one.pid, one.started_at) == (other.pid, other.started_at)
}
