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

#[test]
fn filter_matches_folder_name_and_process_id() {
    let mut state = state_with(&[(1, "/Site", 30), (22, "/api", 20), (3, "/api", 10)]);
    let shown = |state: &WindowState| -> Vec<u32> {
        state
            .lines()
            .iter()
            .filter_map(|line| match line {
                Line::Agent { row, .. } => Some(row.agent.pid),
                Line::Folder(_) => None,
            })
            .collect()
    };
    state.set_filter(" SITE ");
    assert_eq!(shown(&state), [1]);
    state.set_filter("22");
    assert_eq!(shown(&state), [22]);
    state.set_filter("claude");
    assert_eq!(shown(&state), [1, 22, 3]);
    state.set_filter("nothing");
    assert!(shown(&state).is_empty() && state.selected_row().is_none());
}

#[test]
fn selection_stays_inside_the_filtered_list() {
    let mut state = state_with(&AGENTS);
    state.set_filter("/a");
    state.move_selection(Step::Next);
    assert_eq!(selected_pid(&state), Some(3));
    state.set_filter("/b");
    assert_eq!(selected_pid(&state), Some(2));
    state.show(snapshot_of(&AGENTS));
    state.move_selection(Step::Previous);
    assert_eq!(selected_pid(&state), Some(2));
}

#[test]
fn folder_heading_counts_only_the_filtered_agents() {
    let mut state = state_with(&[(11, "/a", 30), (2, "/a", 20), (12, "/a", 10)]);
    state.toggle_grouping();
    state.set_filter("1");
    let lines = state.lines();
    assert!(matches!(&lines[0], Line::Folder(group) if group.agents == 2), "{lines:?}");
}

#[test]
fn a_second_click_hides_the_details() {
    let mut state = state_with(&AGENTS);
    assert_eq!(state.expansion, Expansion::Open);
    state.activate(0);
    assert_eq!(state.expansion, Expansion::Closed);
    state.activate(2);
    assert_eq!((selected_pid(&state), state.expansion), (Some(3), Expansion::Open));
    state.activate(2);
    assert_eq!((selected_pid(&state), state.expansion), (Some(3), Expansion::Closed));
}

#[test]
fn filters_limit_the_list_but_not_the_counts() {
    let mut state = state_with(&AGENTS);
    state.toggle_status(Status::Idle);
    assert_eq!((state.lines().len(), state.count(Status::Working)), (0, 3));
    state.toggle_status(Status::Idle);
    state.show_next_tool();
    assert_eq!(state.lines().len(), 3);
    state.show_next_tool();
    assert_eq!(state.shown_snapshot().unwrap().rows.len(), 0);
    state.show_next_tool();
    state.toggle_folder();
    assert_eq!(state.lines().len(), 2);
    state.toggle_folder();
    assert!(!state.filter().is_active());
}
