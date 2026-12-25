use std::sync::mpsc::sync_channel;

use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;
use crate::sessions::MatchKind;
use crate::table::tests::snapshot;

const WIDTH: u16 = 130;

fn screen_of(view: &mut View) -> Vec<String> {
    screen_with_width(view, WIDTH)
}

fn screen_with_width(view: &mut View, width: u16) -> Vec<String> {
    let mut terminal = Terminal::new(TestBackend::new(width, 6)).unwrap();
    terminal.draw(|frame| view.draw(frame)).unwrap();
    let cells = terminal.backend().buffer().content();
    cells.chunks(width.into()).map(|line| line.iter().map(|cell| cell.symbol()).collect()).collect()
}

fn view_with(snapshot: Snapshot) -> View {
    View { snapshot: Some(snapshot), ..View::new(50) }
}

#[test]
fn shows_that_the_first_reading_is_running() {
    assert!(screen_of(&mut View::new(50))[0].starts_with(FIRST_READING));
}

#[test]
fn shows_total_warning_and_every_agent() {
    let screen = screen_of(&mut view_with(snapshot()));
    assert!(screen[0].starts_with("WARNING: Total 800 MiB"));
    assert!(screen[1].contains("LAST ACTIVITY"));
    assert!(screen[2].contains("claude") && screen[2].contains("/work/app"));
    assert!(screen[3].contains("codex") && screen[3].contains("unknown"));
}

#[test]
fn shows_when_nothing_is_running() {
    let idle = Snapshot { rows: Vec::new(), ..snapshot() };
    assert!(screen_of(&mut view_with(idle))[1].starts_with(table::NO_AGENTS));
}

#[test]
fn survives_a_tiny_terminal() {
    let mut terminal = Terminal::new(TestBackend::new(1, 1)).unwrap();
    terminal.draw(|frame| view_with(snapshot()).draw(frame)).unwrap();
}

#[test]
fn reports_a_stopped_monitor() {
    let (sender, receiver) = sync_channel(1);
    let mut view = View::new(50);
    sender.send(snapshot()).unwrap();
    view.receive(&receiver).unwrap();
    assert!(view.snapshot.is_some());
    drop(sender);
    assert!(view.receive(&receiver).is_err());
}

#[test]
fn maps_keys_to_actions() {
    let action = |code, modifiers| action_for(KeyEvent::new(code, modifiers));
    assert_eq!(action(KeyCode::Char('q'), KeyModifiers::NONE), Action::Quit);
    assert_eq!(action(KeyCode::Char('c'), KeyModifiers::CONTROL), Action::Quit);
    assert_eq!(action(KeyCode::Char('c'), KeyModifiers::NONE), Action::Nothing);
    assert_eq!(action(KeyCode::Down, KeyModifiers::NONE), Action::SelectNext);
}

/// The widest values that are common in practice.
fn snapshot_with_wide_values() -> Snapshot {
    let mut snapshot = snapshot();
    let agent = &mut snapshot.rows[0].agent;
    agent.pid = 14_505;
    agent.memory_bytes = 1_843 * 1024 * 1024;
    agent.running_time = Duration::from_secs(18 * 60 + 51);
    agent.folder = Some("/a/very/long/path/that/never/fits/into/a/narrow/terminal/project".into());
    let session = snapshot.rows[0].session.as_mut().unwrap();
    session.last_activity = Some(snapshot.taken_at - Duration::from_secs(9_000));
    snapshot
}

fn words(line: &str) -> Vec<&str> {
    line.split_whitespace().collect()
}

#[test]
fn eighty_columns_show_whole_values_and_say_what_is_hidden() {
    let screen = screen_with_width(&mut view_with(snapshot_with_wide_values()), 80);
    assert!(screen[1].contains("LAST ACTIVITY") && !screen[1].contains("CACHED"));
    for value in ["14505", " 1.8 GiB", " 12.3%", " 18m 51s", " 1.2k", " 56", " 2h 30m ago"] {
        assert!(screen[2].contains(value), "{value:?} is missing in {:?}", screen[2]);
    }
    let folder = words(&screen[2]).pop().unwrap();
    assert!(folder.starts_with('\u{2026}') && folder.ends_with("/project"));
    assert!(screen[5].contains("4 columns hidden"));
}

#[test]
fn sixty_columns_show_whole_values() {
    let screen = screen_with_width(&mut view_with(snapshot_with_wide_values()), 60);
    assert_eq!(words(&screen[1])[..5], ["AGENT", "PID", "MEMORY", "CPU", "RUNNING"]);
    assert_eq!(words(&screen[2])[..7], ["claude", "14505", "1.8", "GiB", "12.3%", "18m", "51s"]);
}

#[test]
fn no_width_shows_part_of_a_number() {
    let full = screen_with_width(&mut view_with(snapshot_with_wide_values()), 300);
    let full_words: Vec<&str> = full.iter().flat_map(|line| words(line)).collect();
    for width in 1..200 {
        let screen = screen_with_width(&mut view_with(snapshot_with_wide_values()), width);
        for word in screen[..4].iter().flat_map(|line| words(line)) {
            let is_marked = word.starts_with('\u{2026}');
            assert!(is_marked || full_words.contains(&word), "{word:?} at width {width}");
        }
    }
}

const MEBIBYTE: u64 = 1024 * 1024;

fn snapshot_of(pids: &[u32]) -> Snapshot {
    let template = snapshot();
    let row_for = |pid: &u32| {
        let mut row = template.rows[1].clone();
        row.agent.pid = *pid;
        row
    };
    Snapshot { rows: pids.iter().map(row_for).collect(), ..template }
}

fn selected_pid(view: &View) -> Option<u32> {
    let rows = &view.snapshot.as_ref()?.rows;
    rows.get(view.selection.selected()?).map(|row| row.agent.pid)
}

/// Selects a row, then shows the next snapshot.
fn selected_after_update(before: &[u32], selected_row: usize, after: Snapshot) -> Option<u32> {
    let (sender, receiver) = sync_channel(1);
    let mut view = view_with(snapshot_of(before));
    view.selection.select(Some(selected_row));
    sender.send(after).unwrap();
    view.receive(&receiver).unwrap();
    selected_pid(&view)
}

#[test]
fn selection_follows_the_process_when_the_order_changes() {
    assert_eq!(selected_after_update(&[1, 2], 0, snapshot_of(&[9, 2, 1])), Some(1));
}

#[test]
fn selection_moves_to_a_neighbour_when_the_process_ends() {
    assert_eq!(selected_after_update(&[1, 2, 3], 1, snapshot_of(&[9, 1, 3])), Some(3));
    assert_eq!(selected_after_update(&[1, 2, 3], 2, snapshot_of(&[9, 1, 2])), Some(2));
    assert_eq!(selected_after_update(&[1, 2], 0, snapshot_of(&[8, 9])), Some(8));
    assert_eq!(selected_after_update(&[1], 0, snapshot_of(&[])), None);
}

#[test]
fn reused_process_id_is_another_process() {
    let mut after = snapshot_of(&[1, 2]);
    after.rows[0].agent.started_at += Duration::from_secs(500);
    assert_eq!(selected_after_update(&[1, 2], 0, after), Some(2));
}

#[test]
fn nothing_is_selected_until_a_key_is_pressed() {
    let (sender, receiver) = sync_channel(1);
    let mut view = view_with(snapshot_of(&[1]));
    sender.send(snapshot_of(&[1, 2])).unwrap();
    view.receive(&receiver).unwrap();
    assert_eq!(selected_pid(&view), None);
}

/// The test screen leaves a blank cell behind every wide character.
fn without_blanks(line: &str) -> String {
    line.split_whitespace().collect()
}

#[test]
fn wide_characters_keep_the_end_of_the_folder() {
    let mut snapshot = snapshot();
    let folder = "/projeler/\u{65e5}\u{672c}\u{8a9e}\u{30d7}\u{30ed}\u{30b8}\u{30a7}\u{30af}\u{30c8}";
    snapshot.rows.truncate(1);
    snapshot.rows[0].agent.folder = Some(folder.into());
    let last_character = '\u{30c8}';
    for width in 60..160 {
        let screen = screen_with_width(&mut view_with(snapshot.clone()), width);
        let row = without_blanks(&screen[2]);
        assert!(row.ends_with(last_character), "{row:?} at width {width}");
        assert!(row.contains('\u{2026}') || row.contains(folder), "{row:?} at width {width}");
    }
}

#[test]
fn guessed_session_is_marked_even_without_the_session_column() {
    let mut guessed = snapshot_with_wide_values();
    guessed.agent_memory_bytes = 10 * MEBIBYTE;
    guessed.rows[0].session.as_mut().unwrap().matched_by = MatchKind::Folder;
    let screen = screen_with_width(&mut view_with(guessed), 80);
    assert!(!screen[1].contains("SESSION"));
    assert!(screen[2].contains(" 1.2k?") && screen[2].contains(" 56?"), "{:?}", screen[2]);
    assert!(screen[5].contains("? guessed"), "{:?}", screen[5]);
}

#[test]
fn certain_session_is_not_marked() {
    let screen = screen_with_width(&mut view_with(snapshot_with_wide_values()), 80);
    assert!(!screen.concat().contains('?'));
}

#[test]
fn help_names_every_selection_key() {
    let screen = screen_of(&mut view_with(snapshot()));
    assert!(screen[5].contains("Up/Down") && screen[5].contains("j/k"));
}

fn press(view: &mut View, code: KeyCode) -> Flow {
    view.handle(KeyEvent::new(code, KeyModifiers::NONE))
}

fn shown_pids(view: &View) -> Vec<u32> {
    view.snapshot.iter().flat_map(|snapshot| &snapshot.rows).map(|row| row.agent.pid).collect()
}

#[test]
fn sorts_by_the_neighbouring_column_and_reverses() {
    let mut view = View::new(50);
    view.show_next(snapshot());
    press(&mut view, KeyCode::Left);
    assert_eq!((view.order.column, shown_pids(&view)), (Column::Pid, vec![42, 43]));
    press(&mut view, KeyCode::Char('r'));
    assert_eq!(shown_pids(&view), [43, 42]);
    (0..Column::ALL.len()).for_each(|_| _ = press(&mut view, KeyCode::Char('s')));
    assert_eq!(view.order.column, Column::Pid);
}

#[test]
fn search_takes_command_keys_as_text_until_it_ends() {
    let mut view = View::new(50);
    view.show_next(snapshot());
    press(&mut view, KeyCode::Char('/'));
    "qodex".chars().for_each(|key| assert_eq!(press(&mut view, KeyCode::Char(key)), Flow::Continue));
    assert!(screen_of(&mut view)[1].starts_with(NO_MATCH));
    assert!(screen_of(&mut view)[5].starts_with("Search: qodex_"));
    (0..5).for_each(|_| _ = press(&mut view, KeyCode::Backspace));
    "codex".chars().for_each(|key| _ = press(&mut view, KeyCode::Char(key)));
    press(&mut view, KeyCode::Enter);
    assert_eq!(shown_pids(&view), [43]);
    view.show_next(snapshot());
    assert_eq!(shown_pids(&view), [43]);
    assert!(screen_of(&mut view)[5].contains("1 of 2 shown"));
    press(&mut view, KeyCode::Char('/'));
    press(&mut view, KeyCode::Esc);
    assert_eq!(shown_pids(&view), [42, 43]);
    assert_eq!(press(&mut view, KeyCode::Esc), Flow::Quit);
}

#[test]
fn ctrl_c_quits_even_during_a_search() {
    let mut view = View::new(50);
    press(&mut view, KeyCode::Char('/'));
    assert_eq!(view.handle(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)), Flow::Quit);
}

#[test]
fn status_filter_goes_round() {
    let mut view = View::new(50);
    view.show_next(snapshot());
    let mut shown = Vec::new();
    for _ in 0..=Status::ALL.len() {
        press(&mut view, KeyCode::Char('f'));
        shown.push(shown_pids(&view));
    }
    assert_eq!(shown, [vec![], vec![42], vec![], vec![43], vec![42, 43]]);
}

#[test]
fn alerts_follow_the_total() {
    let mut view = view_with(snapshot());
    view.alerts.session_tokens = Some(1);
    assert!(screen_of(&mut view)[0].contains("! app (42): 3.4M tokens, the limit is 1"));
}
