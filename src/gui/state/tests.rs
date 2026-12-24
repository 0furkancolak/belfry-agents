use super::*;
use crate::table::tests::snapshot;

/// Agents given as process ID, folder and memory.
fn snapshot_of(agents: &[(u32, &str, u64)]) -> Snapshot {
    let template = snapshot();
    let row = |(pid, folder, memory): &(u32, &str, u64)| {
        let mut row = template.rows[0].clone();
        row.agent.pid = *pid;
        row.agent.folder = Some((*folder).into());
        row.agent.memory_bytes = *memory;
        row
    };
    Snapshot { rows: agents.iter().map(row).collect(), ..template }
}

fn state_with(agents: &[(u32, &str, u64)]) -> WindowState {
    let mut state = WindowState::new(50, Duration::from_secs(2));
    state.show(snapshot_of(agents));
    state
}

fn pids(state: &WindowState) -> Vec<u32> {
    state.snapshot().unwrap().rows.iter().map(|row| row.agent.pid).collect()
}

fn selected_pid(state: &WindowState) -> Option<u32> {
    state.selected_row().map(|row| row.agent.pid)
}

const AGENTS: [(u32, &str, u64); 3] = [(1, "/a", 30), (2, "/b", 20), (3, "/a", 10)];

#[test]
fn selects_the_first_agent_at_the_start() {
    let empty = WindowState::new(50, Duration::from_secs(2));
    assert!(empty.selected_row().is_none() && empty.lines().is_empty());
    assert_eq!(selected_pid(&state_with(&AGENTS)), Some(1));
}

#[test]
fn selects_an_agent_that_appears_after_an_empty_start() {
    let mut state = state_with(&[]);
    state.move_selection(Step::Next);
    assert_eq!(selected_pid(&state), None);
    state.show(snapshot_of(&AGENTS));
    assert_eq!(selected_pid(&state), Some(1));
}

#[test]
fn selection_moves_within_the_table() {
    let mut state = state_with(&AGENTS);
    state.move_selection(Step::Previous);
    assert_eq!(selected_pid(&state), Some(1));
    (0..9).for_each(|_| state.move_selection(Step::Next));
    assert_eq!(selected_pid(&state), Some(3));
    state.select(99);
    assert_eq!(selected_pid(&state), Some(3));
}

#[test]
fn selection_stays_on_its_process_when_the_order_changes() {
    let mut state = state_with(&AGENTS);
    state.select(1);
    state.sort_by(Column::Memory);
    assert_eq!((pids(&state), selected_pid(&state)), (vec![3, 2, 1], Some(2)));
    state.show(snapshot_of(&[(9, "/z", 5), (2, "/b", 99), (3, "/a", 10)]));
    assert_eq!((pids(&state), selected_pid(&state)), (vec![9, 3, 2], Some(2)));
    state.show(snapshot_of(&[(9, "/z", 5), (3, "/a", 10)]));
    assert_eq!(selected_pid(&state), Some(3));
}

#[test]
fn grouping_keeps_folders_together_under_a_heading() {
    let mut state = state_with(&AGENTS);
    state.toggle_grouping();
    let text: Vec<String> = state
        .lines()
        .iter()
        .map(|line| match line {
            Line::Folder(group) => format!("{} x{}", group.folder.as_ref().unwrap().display(), group.agents),
            Line::Agent { index, row } => format!("{index}:{}", row.agent.pid),
        })
        .collect();
    assert_eq!(text, ["/a x2", "0:1", "1:3", "/b x1", "2:2"]);
    state.toggle_grouping();
    assert_eq!((state.lines().len(), pids(&state)), (3, vec![1, 2, 3]));
}

#[test]
fn sort_column_moves_over_the_visible_columns_only() {
    let visible = [Column::Pid, Column::Memory, Column::Folder];
    let mut state = state_with(&AGENTS);
    state.move_sort_column(&visible, Step::Next);
    assert_eq!(state.order().column, Column::Folder);
    state.move_sort_column(&visible, Step::Next);
    assert_eq!(state.order().column, Column::Folder);
    state.sort_by(Column::Session);
    state.move_sort_column(&visible, Step::Previous);
    assert_eq!(state.order().column, Column::Pid);
    state.move_sort_column(&[], Step::Next);
    assert_eq!(state.order().column, Column::Pid);
}

#[test]
fn history_belongs_to_the_selected_process() {
    let mut state = state_with(&AGENTS);
    state.show(snapshot_of(&[(1, "/a", 40), (2, "/b", 21)]));
    let memory = |state: &WindowState| -> Vec<u64> {
        state.selected_history().iter().map(|sample| sample.memory_bytes).collect()
    };
    assert_eq!(memory(&state), [30, 40]);
    state.move_selection(Step::Next);
    assert_eq!(memory(&state), [20, 21]);
}

#[test]
fn warns_at_the_threshold() {
    assert!(state_with(&AGENTS).is_warning());
    let mut relaxed = WindowState::new(51, Duration::from_secs(2));
    assert!(!relaxed.is_warning());
    relaxed.show(snapshot());
    assert!(!relaxed.is_warning());
}

#[test]
fn theme_choice_goes_round() {
    let start = ThemeChoice::Automatic;
    assert_eq!(start.next().next().next(), start);
}
