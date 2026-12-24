use std::sync::mpsc::sync_channel;

use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;
use crate::table::tests::snapshot;

const WIDTH: u16 = 120;

fn screen_of(view: &mut View) -> Vec<String> {
    let mut terminal = Terminal::new(TestBackend::new(WIDTH, 6)).unwrap();
    terminal.draw(|frame| view.draw(frame)).unwrap();
    let cells = terminal.backend().buffer().content();
    cells.chunks(WIDTH.into()).map(|line| line.iter().map(|cell| cell.symbol()).collect()).collect()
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
