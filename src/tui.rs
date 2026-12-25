//! The live view.

#[cfg(test)]
mod tests;

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, TryRecvError};
use std::thread;
use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::{Alignment, Constraint, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Text;
use ratatui::widgets::{Cell, Paragraph, Row, Table, TableState};
use ratatui::{DefaultTerminal, Frame};
use signal_hook::consts::{SIGHUP, SIGINT, SIGQUIT, SIGTERM};

use crate::alerts::{self, AlertKind};
use crate::cli::Options;
use crate::filter::Filter;
use crate::monitor::{self, Monitor, Snapshot};
use crate::selection::{self, Step};
use crate::settings::{AlertSettings, Settings};
use crate::sort::SortOrder;
use crate::status::Status;
use crate::table::layout::{self, VisibleColumn};
use crate::table::{self, Cells, Column, MemoryLevel, Side};

/// Upper bound for noticing a signal or a new snapshot.
const POLL_TIME: Duration = Duration::from_millis(200);
const COLUMN_GAP: usize = 1;
const KEY_HELP: &str = "q quit   Up/Down, j/k select";
const NO_MATCH: &str = "No agent matches the filter.";
const MAX_SEARCH_LENGTH: usize = 100;
const FIRST_READING: &str = "Reading processes and session files...";

/// Restores the terminal on every way out, including errors and signals.
pub fn run(monitor: Monitor, options: &Options, settings: Settings) -> io::Result<()> {
    let stop_requested = watch_signals()?;
    let snapshots = monitor::watch(monitor, options.interval);
    let mut terminal = ratatui::try_init()?;
    let result = View { alerts: settings.alerts, ..View::new(options.warn_percent) }.show(
        &mut terminal,
        &snapshots,
        &stop_requested,
    );
    if terminal.show_cursor().is_err() {
        // Its destructor would report the lost terminal on that terminal and abort the program.
        std::mem::forget(terminal);
    }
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Quit,
    SelectNext,
    SelectPrevious,
    SortNextColumn,
    SortPreviousColumn,
    ReverseOrder,
    StartSearch,
    ShowNextStatus,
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
        KeyCode::Right | KeyCode::Char('s') => Action::SortNextColumn,
        KeyCode::Left | KeyCode::Char('S') => Action::SortPreviousColumn,
        KeyCode::Char('r') => Action::ReverseOrder,
        KeyCode::Char('/') => Action::StartSearch,
        KeyCode::Char('f') => Action::ShowNextStatus,
        _ => Action::Nothing,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Input {
    /// Keys are commands.
    Commands,
    /// Keys go into the search text.
    Search,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Flow {
    Continue,
    Quit,
}

struct View {
    warn_percent: u64,
    alerts: AlertSettings,
    /// Every agent, as measured.
    latest: Option<Snapshot>,
    /// The rows on screen: sorted, and without the ones that are filtered out.
    snapshot: Option<Snapshot>,
    selection: TableState,
    order: SortOrder,
    filter: Filter,
    search_text: String,
    input: Input,
}

impl View {
    fn new(warn_percent: u64) -> Self {
        Self {
            warn_percent,
            alerts: AlertSettings::default(),
            latest: None,
            snapshot: None,
            selection: TableState::default(),
            order: SortOrder::default(),
            filter: Filter::default(),
            search_text: String::new(),
            input: Input::Commands,
        }
    }

    fn show(
        &mut self,
        terminal: &mut DefaultTerminal,
        snapshots: &Receiver<Snapshot>,
        stop_requested: &AtomicBool,
    ) -> io::Result<()> {
        let events = read_events();
        while !stop_requested.load(Ordering::Relaxed) {
            self.receive(snapshots)?;
            terminal.draw(|frame| self.draw(frame))?;
            if let Some(key) = next_key(&events)?
                && self.handle(key) == Flow::Quit
            {
                break;
            }
        }
        Ok(())
    }

    fn handle(&mut self, key: KeyEvent) -> Flow {
        let action = action_for(key);
        let is_interrupt = key.modifiers.contains(KeyModifiers::CONTROL) && action == Action::Quit;
        if self.input == Input::Search && !is_interrupt {
            self.edit_search(key);
            return Flow::Continue;
        }
        match action {
            Action::Quit => return Flow::Quit,
            Action::SelectNext => self.selection.select_next(),
            Action::SelectPrevious => self.selection.select_previous(),
            Action::SortNextColumn => self.sort_by(neighbour(self.order.column, Step::Next)),
            Action::SortPreviousColumn => self.sort_by(neighbour(self.order.column, Step::Previous)),
            Action::ReverseOrder => self.sort_by(self.order.column),
            Action::StartSearch => self.input = Input::Search,
            Action::ShowNextStatus => {
                self.filter.status = Status::after(self.filter.status);
                self.arrange();
            }
            Action::Nothing => {}
        }
        Flow::Continue
    }

    fn edit_search(&mut self, key: KeyEvent) {
        if key.kind == KeyEventKind::Release {
            return;
        }
        match key.code {
            KeyCode::Enter => self.input = Input::Commands,
            KeyCode::Esc => {
                self.input = Input::Commands;
                self.search_text.clear();
            }
            KeyCode::Backspace => {
                self.search_text.pop();
            }
            KeyCode::Char(character) if self.search_text.chars().count() < MAX_SEARCH_LENGTH => {
                self.search_text.push(character);
            }
            _ => {}
        }
        self.filter.set_text(&self.search_text);
        self.arrange();
    }

    fn sort_by(&mut self, column: Column) {
        self.order = self.order.after_choosing(column);
        self.arrange();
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
        self.latest = Some(snapshot);
        self.arrange();
    }

    /// The selection stays on its process.
    fn arrange(&mut self) {
        let Some(mut arranged) = self.latest.clone() else { return };
        arranged.rows.retain(|row| self.filter.matches(row, arranged.taken_at));
        self.order.sort(&mut arranged.rows, arranged.taken_at);
        let rows_before = self.snapshot.as_ref().map_or(&[][..], |before| &before.rows);
        let selected = self.selection.selected();
        let position = selected.and_then(|selected| selection::follow(rows_before, selected, &arranged.rows));
        self.selection.select(position);
        self.snapshot = Some(arranged);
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
        let total = layout::shorten_end(&self.top_line(snapshot), width);
        frame
            .render_widget(Paragraph::new(total).style(total_style(snapshot, self.warn_percent)), total_area);
        if snapshot.rows.is_empty() {
            let is_filtered = self.filter.is_active();
            frame.render_widget(if is_filtered { NO_MATCH } else { table::NO_AGENTS }, table_area);
            frame.render_widget(self.bottom_line(&self.filter_notes(), width), help_area);
            return;
        }
        let lines = table::lines(snapshot);
        let columns = layout::fit_columns(&table::column_widths(&lines), width, COLUMN_GAP);
        frame.render_stateful_widget(agent_table(&lines, &columns), table_area, &mut self.selection);
        let notes = [table_notes(snapshot, columns.len()), self.filter_notes()].concat();
        frame.render_widget(self.bottom_line(&notes, width), help_area);
    }

    /// The total already says when the memory is over its threshold.
    fn top_line(&self, snapshot: &Snapshot) -> String {
        let everyone = self.latest.as_ref().unwrap_or(snapshot);
        let alerts = alerts::active(everyone, self.warn_percent, &self.alerts);
        let others = alerts.into_iter().filter(|alert| alert.kind != AlertKind::Memory);
        let parts = std::iter::once(table::total_line(snapshot, self.warn_percent));
        parts.chain(others.map(|alert| format!("! {}", alert.text))).collect::<Vec<_>>().join("   ")
    }

    fn bottom_line(&self, notes: &[String], width: usize) -> Paragraph<'static> {
        match self.input {
            Input::Commands => help_line(notes, width),
            Input::Search => {
                let text = format!("Search: {}_   Enter keep   Esc clear", self.search_text);
                Paragraph::new(layout::shorten_start(&text, width))
            }
        }
    }

    fn filter_notes(&self) -> Vec<String> {
        let mut notes = vec![format!("s sort ({})", self.order.column.title()), "r reverse".to_owned()];
        notes.push(if self.search_text.is_empty() {
            "/ search".to_owned()
        } else {
            format!("/ search ({})", self.search_text)
        });
        notes.push(format!("f status ({})", self.filter.status.map_or("all", Status::name)));
        if let (Some(latest), Some(shown), true) = (&self.latest, &self.snapshot, self.filter.is_active()) {
            notes.insert(0, format!("{} of {} shown", shown.rows.len(), latest.rows.len()));
        }
        notes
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

/// Reads in a thread of its own, because on macOS reading from a closed terminal never returns.
/// The thread ends with the program.
fn read_events() -> Receiver<io::Result<Event>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || while sender.send(event::read()).is_ok() {});
    receiver
}

fn next_key(events: &Receiver<io::Result<Event>>) -> io::Result<Option<KeyEvent>> {
    match events.recv_timeout(POLL_TIME) {
        Ok(event) => Ok(event?.as_key_event()),
        Err(RecvTimeoutError::Timeout) => Ok(None),
        Err(RecvTimeoutError::Disconnected) => Err(io::Error::other("cannot read the keyboard")),
    }
}

/// Goes round at both ends.
fn neighbour(column: Column, step: Step) -> Column {
    let count = Column::ALL.len();
    let position = Column::ALL.iter().position(|other| *other == column).unwrap_or(0);
    Column::ALL[match step {
        Step::Next => (position + 1) % count,
        Step::Previous => (position + count - 1) % count,
    }]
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
        .column_spacing(COLUMN_GAP as u16)
        .header(titles.style(Modifier::UNDERLINED))
        .row_highlight_style(Modifier::REVERSED)
}

fn visible_row(line: &Cells, columns: &[VisibleColumn]) -> Row<'static> {
    Row::new(columns.iter().map(|visible| {
        let text = layout::shorten_start(&line[visible.index], visible.width);
        let alignment = match visible.column.side() {
            Side::Left => Alignment::Left,
            Side::Right => Alignment::Right,
        };
        Cell::from(Text::from(text).alignment(alignment))
    }))
}
