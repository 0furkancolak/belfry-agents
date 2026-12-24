//! The live view.

#[cfg(test)]
mod tests;

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::{Alignment, Constraint, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Text;
use ratatui::widgets::{Cell, Paragraph, Row, Table, TableState};
use ratatui::{DefaultTerminal, Frame};
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};

use crate::cli::Options;
use crate::monitor::{Monitor, Snapshot};
use crate::processes::CPU_SAMPLE_TIME;
use crate::table::{self, Column, MemoryLevel, TextContext};

/// Upper bound for noticing a signal or a new snapshot.
const POLL_TIME: Duration = Duration::from_millis(200);
const KEY_HELP: &str = "q quit   Up/Down select";
const FIRST_READING: &str = "Reading processes and session files...";

/// Restores the terminal on every way out, including errors and signals.
pub fn run(monitor: Monitor, options: &Options) -> io::Result<()> {
    let stop_requested = watch_signals()?;
    let snapshots = start_monitoring(monitor, options.interval);
    let terminal = ratatui::try_init()?;
    let result = View::new(options.warn_percent).show(terminal, &snapshots, &stop_requested);
    ratatui::try_restore()?;
    result
}

fn watch_signals() -> io::Result<Arc<AtomicBool>> {
    let stop_requested = Arc::new(AtomicBool::new(false));
    for signal in [SIGTERM, SIGINT, SIGHUP] {
        signal_hook::flag::register(signal, Arc::clone(&stop_requested))?;
    }
    Ok(stop_requested)
}

/// The first read of large session files takes a while, so it must not block the keyboard.
/// The thread only reads, and ends with the program or when nobody receives its snapshots.
fn start_monitoring(mut monitor: Monitor, interval: Duration) -> Receiver<Snapshot> {
    let (sender, receiver) = mpsc::sync_channel(1);
    thread::spawn(move || {
        thread::sleep(CPU_SAMPLE_TIME);
        while sender.send(monitor.snapshot()).is_ok() {
            thread::sleep(interval);
        }
    });
    receiver
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Quit,
    SelectNext,
    SelectPrevious,
    Nothing,
}

fn action_for(key: KeyEvent) -> Action {
    if key.kind == KeyEventKind::Release {
        return Action::Nothing;
    }
    match key.code {
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::Quit,
        KeyCode::Char('q') | KeyCode::Esc => Action::Quit,
        KeyCode::Down | KeyCode::Char('j') => Action::SelectNext,
        KeyCode::Up | KeyCode::Char('k') => Action::SelectPrevious,
        _ => Action::Nothing,
    }
}

struct View {
    warn_percent: u64,
    snapshot: Option<Snapshot>,
    selection: TableState,
}

impl View {
    fn new(warn_percent: u64) -> Self {
        Self { warn_percent, snapshot: None, selection: TableState::default() }
    }

    fn show(
        &mut self,
        mut terminal: DefaultTerminal,
        snapshots: &Receiver<Snapshot>,
        stop_requested: &AtomicBool,
    ) -> io::Result<()> {
        while !stop_requested.load(Ordering::Relaxed) {
            self.receive(snapshots)?;
            terminal.draw(|frame| self.draw(frame))?;
            match next_action()? {
                Action::Quit => break,
                Action::SelectNext => self.selection.select_next(),
                Action::SelectPrevious => self.selection.select_previous(),
                Action::Nothing => {}
            }
        }
        Ok(())
    }

    fn receive(&mut self, snapshots: &Receiver<Snapshot>) -> io::Result<()> {
        match snapshots.try_recv() {
            Ok(snapshot) => self.snapshot = Some(snapshot),
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {
                return Err(io::Error::other("monitoring stopped unexpectedly"));
            }
        }
        Ok(())
    }

    fn draw(&mut self, frame: &mut Frame) {
        let areas = Layout::vertical([Constraint::Length(1), Constraint::Min(0), Constraint::Length(1)]);
        let [total_area, table_area, help_area] = areas.areas(frame.area());
        frame.render_widget(Paragraph::new(KEY_HELP).style(Modifier::DIM), help_area);
        let Some(snapshot) = &self.snapshot else {
            frame.render_widget(FIRST_READING, total_area);
            return;
        };
        let total = Paragraph::new(table::total_line(snapshot, self.warn_percent));
        frame.render_widget(total.style(total_style(snapshot, self.warn_percent)), total_area);
        if snapshot.rows.is_empty() {
            frame.render_widget(table::NO_AGENTS, table_area);
        } else {
            frame.render_stateful_widget(agent_table(snapshot), table_area, &mut self.selection);
        }
    }
}

fn next_action() -> io::Result<Action> {
    if !event::poll(POLL_TIME)? {
        return Ok(Action::Nothing);
    }
    match event::read()? {
        Event::Key(key) => Ok(action_for(key)),
        _ => Ok(Action::Nothing),
    }
}

fn total_style(snapshot: &Snapshot, warn_percent: u64) -> Style {
    match table::memory_level(snapshot, warn_percent) {
        MemoryLevel::Normal => Style::new().add_modifier(Modifier::BOLD),
        MemoryLevel::Warning => Style::new().fg(Color::Red).add_modifier(Modifier::BOLD),
    }
}

fn agent_table(snapshot: &Snapshot) -> Table<'static> {
    let context = TextContext::of(snapshot);
    let titles = Column::ALL.map(|column| column.title().to_owned());
    let rows = snapshot.rows.iter().map(|row| aligned_row(table::cells(row, &context)));
    Table::new(rows, Column::ALL.map(width_of))
        .header(aligned_row(titles).style(Modifier::UNDERLINED))
        .row_highlight_style(Modifier::REVERSED)
}

fn aligned_row(cells: [String; Column::ALL.len()]) -> Row<'static> {
    Row::new(Column::ALL.into_iter().zip(cells).map(|(column, text)| {
        let alignment = if column.is_right_aligned() { Alignment::Right } else { Alignment::Left };
        Cell::from(Text::from(text).alignment(alignment))
    }))
}

fn width_of(column: Column) -> Constraint {
    match column {
        Column::Agent => Constraint::Length(6),
        Column::Pid | Column::Input | Column::Cached | Column::Output | Column::Cpu => Constraint::Length(7),
        Column::Memory | Column::Running => Constraint::Length(8),
        Column::LastActivity => Constraint::Length(13),
        Column::Session => Constraint::Length(9),
        Column::Folder => Constraint::Min(12),
    }
}
