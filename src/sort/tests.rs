use super::*;
use crate::table::tests::snapshot;

/// Rows with the given process IDs and memory. The last one has no session.
fn rows(values: &[(u32, u64)]) -> Vec<Row> {
    let template = snapshot().rows.remove(0);
    let row = |(pid, memory): &(u32, u64)| {
        let mut row = template.clone();
        (row.agent.pid, row.agent.memory_bytes) = (*pid, *memory);
        row
    };
    let mut rows: Vec<Row> = values.iter().map(row).collect();
    rows.last_mut().unwrap().session = None;
    rows
}

fn sorted_pids(order: SortOrder, mut rows: Vec<Row>) -> Vec<u32> {
    order.sort(&mut rows, snapshot().taken_at);
    rows.iter().map(|row| row.agent.pid).collect()
}

#[test]
fn starts_with_the_largest_memory() {
    assert_eq!(sorted_pids(SortOrder::default(), rows(&[(1, 10), (2, 30), (3, 20)])), [2, 3, 1]);
}

#[test]
fn choosing_the_same_column_again_reverses_it() {
    let order = SortOrder::default().after_choosing(Column::Memory);
    assert_eq!(sorted_pids(order, rows(&[(1, 10), (2, 30), (3, 20)])), [1, 3, 2]);
    let other = order.after_choosing(Column::Pid);
    assert_eq!(sorted_pids(other, rows(&[(3, 1), (1, 1), (2, 1)])), [1, 2, 3]);
}

#[test]
fn unknown_values_stay_last_in_both_directions() {
    let order = SortOrder::default().after_choosing(Column::Output);
    assert_eq!(sorted_pids(order, rows(&[(1, 0), (2, 0), (3, 0)])).last(), Some(&3));
    let reversed = order.after_choosing(Column::Output);
    assert_eq!(sorted_pids(reversed, rows(&[(1, 0), (2, 0), (3, 0)])).last(), Some(&3));
}

#[test]
fn every_column_can_be_sorted() {
    for column in Column::ALL {
        assert!(sort_value(column, &snapshot().rows[0], snapshot().taken_at).is_some(), "{column:?}");
    }
}

#[test]
fn waiting_agents_come_first_and_keep_their_places() {
    let order = SortOrder::default().after_choosing(Column::Status);
    let mut rows = rows(&[(4, 10), (3, 30), (2, 20), (1, 90)]);
    rows[0].session.as_mut().unwrap().activity.turn = Some(crate::sessions::Turn::User);
    assert_eq!(sorted_pids(order, rows), [4, 2, 3, 1]);
}
