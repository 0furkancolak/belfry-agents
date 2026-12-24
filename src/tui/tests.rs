use std::sync::mpsc::sync_channel;

use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;
use crate::table::tests::snapshot;

const WIDTH: u16 = 120;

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
    assert!(screen[5].contains("2 columns hidden"));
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
