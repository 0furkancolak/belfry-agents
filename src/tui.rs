//! The live view.

mod layout;
mod selection;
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
use signal_hook::consts::{SIGHUP, SIGINT, SIGQUIT, SIGTERM};

use crate::cli::Options;
use crate::monitor::{Monitor, Snapshot};
use crate::processes::CPU_SAMPLE_TIME;
use crate::table::{self, Cells, Column, MemoryLevel};
use layout::VisibleColumn;

/// Upper bound for noticing a signal or a new snapshot.
const POLL_TIME: Duration = Duration::from_millis(200);
const KEY_HELP: &str = "q quit   Up/Down, j/k select";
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
    for signal in [SIGTERM, SIGINT, SIGHUP, SIGQUIT] {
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
            Ok(snapshot) => self.show_next(snapshot),
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {
                return Err(io::Error::other("monitoring stopped unexpectedly"));
            }
        }
        Ok(())
    }

    fn show_next(&mut self, snapshot: Snapshot) {
        let rows_before = self.snapshot.as_ref().map_or(&[][..], |before| &before.rows);
        let selected = self.selection.selected();
        let position = selected.and_then(|selected| selection::follow(rows_before, selected, &snapshot.rows));
        self.selection.select(position);
        self.snapshot = Some(snapshot);
    }

    fn draw(&mut self, frame: &mut Frame) {
        let areas = Layout::vertical([Constraint::Length(1), Constraint::Min(0), Constraint::Length(1)]);
        let [total_area, table_area, help_area] = areas.areas(frame.area());
        let width = usize::from(frame.area().width);
        let Some(snapshot) = &self.snapshot else {
            frame.render_widget(FIRST_READING, total_area);
            frame.render_widget(help_line(&[], width), help_area);
            return;
        };
        let total = layout::shorten_end(&table::total_line(snapshot, self.warn_percent), width);
        frame
            .render_widget(Paragraph::new(total).style(total_style(snapshot, self.warn_percent)), total_area);
        if snapshot.rows.is_empty() {
            frame.render_widget(table::NO_AGENTS, table_area);
            frame.render_widget(help_line(&[], width), help_area);
            return;
        }
        let lines = table::lines(snapshot);
        let columns = layout::fit_columns(&table::column_widths(&lines), width);
        frame.render_stateful_widget(agent_table(&lines, &columns), table_area, &mut self.selection);
        frame.render_widget(help_line(&table_notes(snapshot, columns.len()), width), help_area);
    }
}

fn help_line(notes: &[String], width: usize) -> Paragraph<'static> {
    let parts: Vec<&str> = std::iter::once(KEY_HELP).chain(notes.iter().map(String::as_str)).collect();
    Paragraph::new(layout::shorten_end(&parts.join("   "), width)).style(Modifier::DIM)
}

/// Explains what the reader of the table cannot know from the table itself.
fn table_notes(snapshot: &Snapshot, visible_columns: usize) -> Vec<String> {
    let mut notes = Vec::new();
    if table::has_guessed_session(snapshot) {
        notes.push(format!("{} guessed", table::GUESS_MARK));
    }
    let hidden_columns = Column::ALL.len() - visible_columns;
    if hidden_columns > 0 {
        notes.push(format!("{hidden_columns} columns hidden"));
    }
    notes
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

fn agent_table(lines: &[Cells], columns: &[VisibleColumn]) -> Table<'static> {
    let mut rows = lines.iter().map(|line| visible_row(line, columns));
    let titles = rows.next().unwrap_or_default();
    let widths = columns.iter().map(|visible| Constraint::Length(visible.width as u16));
    Table::new(rows, widths)
        .column_spacing(layout::COLUMN_GAP as u16)
        .header(titles.style(Modifier::UNDERLINED))
        .row_highlight_style(Modifier::REVERSED)
}

fn visible_row(line: &Cells, columns: &[VisibleColumn]) -> Row<'static> {
    Row::new(columns.iter().map(|visible| {
        let text = layout::shorten_start(&line[visible.index], visible.width);
        let alignment = if visible.column.is_right_aligned() { Alignment::Right } else { Alignment::Left };
        Cell::from(Text::from(text).alignment(alignment))
    }))
}
