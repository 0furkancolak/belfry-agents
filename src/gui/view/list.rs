//! Every agent as a row, with its activity on a common time axis.

use std::time::Duration;

use gpui::{
    AnyElement, Context, Div, FontWeight, Pixels, Role, SharedString, Stateful, div, prelude::*, px, relative,
};

use super::filters::{explanation, state_name};
use super::track::{self, Track};
use super::widgets::{ROW_HEIGHT, SMALL_SIZE, Tip, small, swatch};
use super::{Look, MonitorView, messages};
use crate::format::{self, UNKNOWN};
use crate::groups::FolderGroup;
use crate::gui::icons::Icon;
use crate::gui::layout::{Layout, ListStyle};
use crate::gui::state::{Line, WindowState};
use crate::gui::theme::Theme;
use crate::gui::timeline::{Axis, Tick, TokenBar};
use crate::monitor::Row;
use crate::sessions::activity::Span;
use crate::sort::Direction;
use crate::status::{Status, silence};
use crate::table::{self, Column, Side, tool_name};

const NAME_WIDTH: f32 = 168.0;
const STATE_WIDTH: f32 = 112.0;
const TOKENS_WIDTH: f32 = 60.0;
const MEMORY_WIDTH: f32 = 68.0;
const CPU_WIDTH: f32 = 48.0;
const RUNNING_WIDTH: f32 = 68.0;
const GAP: f32 = 12.0;
const PADDING: f32 = 12.0;
const AGENT_HEIGHT: Pixels = px(32.);
const TRACK_HEIGHT: Pixels = px(20.);
const STATE_ICON_SIZE: Pixels = px(14.);

/// What all rows share, so that they can be compared.
struct Scale {
    axis: Axis,
    ticks: Vec<Tick>,
    most_tokens: u64,
}

pub fn render(view: &MonitorView, look: &Look, cx: &mut Context<MonitorView>) -> Div {
    let state = &view.state;
    let area = div().flex_1().min_h_0().flex().flex_col();
    let lines = state.lines();
    let (Some(axis), false) = (state.axis(), lines.is_empty()) else {
        return area.child(messages::no_match(look, cx));
    };
    let rows = lines.iter().filter_map(|line| match line {
        Line::Agent { row, .. } => Some(*row),
        Line::Folder(_) => None,
    });
    let scale = Scale {
        axis,
        ticks: axis.ticks(track_width(&look.layout), &view.zone),
        most_tokens: rows.flat_map(|row| token_bars(row, &axis)).map(|bar| bar.new_tokens).max().unwrap_or(0),
    };
    let rows: Vec<AnyElement> = lines
        .iter()
        .map(|line| match line {
            Line::Folder(group) => folder_heading(group, look).into_any_element(),
            Line::Agent { index, row } => agent_row(*index, row, state, &scale, look, cx).into_any_element(),
        })
        .collect();
    area.child(titles(state, &scale, look, cx))
        .child(
            div()
                .id("agents")
                .role(Role::List)
                .aria_label("Agents")
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .overflow_y_scroll()
                .track_scroll(&view.list_scroll)
                .children(rows),
        )
        .child(legend(look))
}

/// Has to agree with the columns, because the time labels need the real width.
fn track_width(layout: &Layout) -> f32 {
    let columns: &[f32] = match layout.list {
        ListStyle::AllColumns => {
            &[NAME_WIDTH, STATE_WIDTH, TOKENS_WIDTH, MEMORY_WIDTH, CPU_WIDTH, RUNNING_WIDTH]
        }
        ListStyle::FewerColumns => &[NAME_WIDTH, STATE_WIDTH, MEMORY_WIDTH, CPU_WIDTH],
        ListStyle::Stacked => &[],
    };
    let beside: f32 = columns.iter().map(|width| width + GAP).sum();
    (layout.list_width - 2.0 * PADDING - beside).max(0.0)
}

fn token_bars(row: &Row, axis: &Axis) -> Vec<TokenBar> {
    row.session.as_ref().map(|session| axis.token_bars(&session.activity.token_minutes)).unwrap_or_default()
}

fn line() -> Div {
    div().w_full().flex().items_center().gap(px(GAP)).px(px(PADDING))
}

fn titles(state: &WindowState, scale: &Scale, look: &Look, cx: &mut Context<MonitorView>) -> Div {
    let theme = &look.theme;
    let mut title = |column, text, width: Option<f32>| {
        let title = column_title(column, text, state, theme, cx);
        match width {
            Some(width) => title.flex_none().w(px(width)),
            None => title.flex_1(),
        }
    };
    let is_stacked = look.layout.list == ListStyle::Stacked;
    let name = title(Column::Folder, "Project", (!is_stacked).then_some(NAME_WIDTH));
    let status = title(Column::Status, "State", Some(STATE_WIDTH));
    let memory = title(Column::Memory, "Memory", Some(MEMORY_WIDTH));
    let cpu = title(Column::Cpu, "CPU", Some(CPU_WIDTH));
    let running = title(Column::Running, "Running", Some(RUNNING_WIDTH));
    let tokens = div().flex_none().w(px(TOKENS_WIDTH)).text_right().child("Tokens");
    let bar = line()
        .flex_none()
        .h(ROW_HEIGHT)
        .border_b_1()
        .border_color(theme.border)
        .text_size(SMALL_SIZE)
        .text_color(theme.muted)
        .child(name)
        .child(status);
    match look.layout.list {
        ListStyle::AllColumns => {
            bar.child(time_labels(scale)).child(tokens).child(memory).child(cpu).child(running)
        }
        ListStyle::FewerColumns => bar.child(time_labels(scale)).child(memory).child(cpu),
        ListStyle::Stacked => bar.child(memory).child(cpu),
    }
}

/// Sorts by its column, and the other way round when it is chosen again.
fn column_title(
    column: Column,
    text: &'static str,
    state: &WindowState,
    theme: &Theme,
    cx: &mut Context<MonitorView>,
) -> Stateful<Div> {
    let order = state.order();
    let arrow = match order.direction {
        Direction::Ascending => Icon::ArrowUp,
        Direction::Descending => Icon::ArrowDown,
    };
    let arrow = (order.column == column).then(|| arrow.draw(px(12.), theme.text));
    // The folder is text, even though it is the last column in the terminal.
    let is_right = column.side() == Side::Right;
    let (hover, focus) = (theme.text, theme.accent);
    div()
        .id(text)
        .role(Role::Button)
        .aria_label(format!("Sort by {text}"))
        .tab_index(0)
        .flex()
        .items_center()
        .gap(px(4.))
        .when(is_right, Styled::justify_end)
        .rounded(px(4.))
        .border_1()
        .border_color(gpui::transparent_black())
        .cursor_pointer()
        .hover(move |style| style.text_color(hover))
        .focus_visible(move |style| style.border_color(focus))
        .when(arrow.is_some(), |title| title.text_color(theme.text))
        .tooltip(Tip::new(format!("Sort by {text}")).with_shortcut("Left, Right, R".to_owned()).show(theme))
        .on_click(cx.listener(move |view, _, _, cx| view.change(|state| state.sort_by(column), cx)))
        .child(text)
        .children(arrow)
}

/// The labels stand exactly above the lines in the tracks.
fn time_labels(scale: &Scale) -> Div {
    const WIDTH: f32 = 40.0;
    let label = |tick: &Tick| {
        div()
            .absolute()
            .left(relative(tick.position))
            .ml(px(-WIDTH / 2.0))
            .w(px(WIDTH))
            .text_center()
            .child(tick.label.clone())
    };
    div().relative().flex_1().h(px(18.)).children(scale.ticks.iter().map(label))
}

fn folder_heading(group: &FolderGroup, look: &Look) -> Div {
    let theme = &look.theme;
    let home = std::env::home_dir();
    let folder = group.folder.as_deref().map(|folder| format::folder(folder, home.as_deref()));
    let agents = if group.agents == 1 { "1 agent".to_owned() } else { format!("{} agents", group.agents) };
    let sums = format!("{agents}, {}, {:.0}% CPU", format::bytes(group.memory_bytes), group.cpu_percent);
    line()
        .flex_none()
        .h(ROW_HEIGHT)
        .bg(theme.window)
        .border_b_1()
        .border_color(theme.border)
        .child(super::widgets::path(table::or_unknown(folder), theme).text_color(theme.text))
        .child(small(sums, theme).flex_none())
}

fn agent_row(
    index: usize,
    row: &Row,
    state: &WindowState,
    scale: &Scale,
    look: &Look,
    cx: &mut Context<MonitorView>,
) -> Stateful<Div> {
    let theme = &look.theme;
    let status = state.status_of(row);
    let is_selected = state.selected_index() == Some(index);
    let hover = theme.hover;
    let activity = div()
        .id("activity")
        .h(TRACK_HEIGHT)
        .tooltip(Tip::new(TRACK_EXPLANATION).show(theme))
        .child(activity(row, status, scale).draw(*theme));
    div()
        .id(("agent", index))
        .role(Role::ListItem)
        .aria_label(format!("{}, {}", project_name(row), status.name()))
        .aria_selected(is_selected)
        .flex_none()
        .cursor_pointer()
        .when(is_selected, |line| line.bg(theme.hover))
        .hover(move |style| style.bg(hover))
        .on_click(cx.listener(move |view, _, _, cx| view.change(|state| state.activate(index), cx)))
        .map(|line| cells(line, row, status, scale, activity, look))
}

fn cells(
    element: Stateful<Div>,
    row: &Row,
    status: Status,
    scale: &Scale,
    activity: Stateful<Div>,
    look: &Look,
) -> Stateful<Div> {
    let theme = &look.theme;
    let agent = &row.agent;
    let number = |text: String, width: f32| {
        let is_unknown = text == UNKNOWN;
        let cell = div().flex_none().w(px(width)).text_right().whitespace_nowrap();
        cell.when(is_unknown, |cell| cell.text_color(theme.muted)).child(text)
    };
    let memory = number(format::bytes(agent.memory_bytes), MEMORY_WIDTH);
    let cpu = number(format!("{:.0}%", agent.cpu_percent), CPU_WIDTH);
    let name = name(row, theme);
    let state = state_cell(row, status, scale, theme);
    let values = line().h(AGENT_HEIGHT);
    match look.layout.list {
        ListStyle::AllColumns => element.child(
            values
                .child(name.flex_none().w(px(NAME_WIDTH)))
                .child(state)
                .child(activity.flex_1())
                .child(number(tokens(row), TOKENS_WIDTH))
                .child(memory)
                .child(cpu)
                .child(number(format::duration(agent.running_time), RUNNING_WIDTH)),
        ),
        ListStyle::FewerColumns => element.child(
            values
                .child(name.flex_none().w(px(NAME_WIDTH)))
                .child(state)
                .child(activity.flex_1())
                .child(memory)
                .child(cpu),
        ),
        ListStyle::Stacked => element
            .child(values.child(name.flex_1()).child(state).child(memory).child(cpu))
            .child(line().pb(px(8.)).child(activity.flex_1())),
    }
}

pub fn project_name(row: &Row) -> String {
    let folder = row.agent.folder.as_deref().map(|folder| format::folder(folder, None));
    folder.as_deref().map_or(UNKNOWN, format::last_part).to_owned()
}

fn name(row: &Row, theme: &Theme) -> Div {
    div()
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(div().min_w_0().truncate().font_weight(FontWeight::SEMIBOLD).child(project_name(row)))
        .child(small(tool_name(row.agent.tool), theme).flex_none())
}

/// Only waiting has a colour, because only then the user may have something to do.
fn state_cell(row: &Row, status: Status, scale: &Scale, theme: &Theme) -> Stateful<Div> {
    let color = match status {
        Status::Waiting => theme.warning,
        Status::Working => theme.text,
        Status::Idle | Status::Unknown => theme.muted,
    };
    let is_waiting = status == Status::Waiting;
    div()
        .id("state")
        .flex_none()
        .w(px(STATE_WIDTH))
        .flex()
        .items_center()
        .gap(px(4.))
        .whitespace_nowrap()
        .text_color(color)
        .tooltip(Tip::new(explanation(status)).show(theme))
        .child(state_words(row, status, scale))
        .when(is_waiting, |cell| cell.child(Icon::Hourglass.draw(STATE_ICON_SIZE, color)))
}

fn state_words(row: &Row, status: Status, scale: &Scale) -> SharedString {
    let name = state_name(status);
    match (status, silence(row, scale.axis.now)) {
        (Status::Waiting | Status::Idle, Some(silence)) => format!("{name} {}", short_time(silence)).into(),
        _ => name.into(),
    }
}

/// Only the largest unit, so that the text does not change its width all the time.
fn short_time(time: Duration) -> String {
    let text = format::duration(time);
    text.split(' ').next().unwrap_or_default().to_owned()
}

fn tokens(row: &Row) -> String {
    let mark = if row.is_guessed() { table::GUESS_MARK.to_string() } else { String::new() };
    let tokens = row.session.as_ref().and_then(|session| session.tokens);
    table::or_unknown(tokens.map(|tokens| format!("{}{mark}", format::token_count(tokens.total().sum()))))
}

const TRACK_EXPLANATION: &str = "The times come from the session files, so they are a guess. The bars have the \
     same scale in all rows.";

fn activity(row: &Row, status: Status, scale: &Scale) -> Track {
    let axis = &scale.axis;
    let now = axis.now;
    let block_until_now = |start| axis.block(Span { start, end: now });
    let session = row.session.as_ref();
    let mut working: Vec<Span> = session.map(|session| session.activity.spans.clone()).unwrap_or_default();
    let last_activity = session.and_then(|session| session.last_activity);
    if let (Status::Working, Some(start)) = (status, last_activity) {
        working.push(Span { start, end: now });
    }
    Track {
        running: now.checked_sub(row.agent.running_time).and_then(block_until_now),
        working: working.into_iter().filter_map(|span| axis.block(span)).collect(),
        waiting: last_activity.filter(|_| status == Status::Waiting).and_then(block_until_now),
        tokens: token_bars(row, axis),
        most_tokens: scale.most_tokens,
        ticks: scale.ticks.iter().map(|tick| tick.position).collect(),
    }
}

/// Says in words what the activity shows.
fn legend(look: &Look) -> Div {
    let theme = &look.theme;
    let entry = |color, text| div().flex().items_center().gap(px(4.)).child(swatch(color)).child(text);
    line()
        .flex_none()
        .h(ROW_HEIGHT)
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(SMALL_SIZE)
        .text_color(theme.muted)
        .child(entry(theme.accent, "New tokens"))
        .child(entry(track::working_color(theme), "Working"))
        .child(entry(track::waiting_color(theme), "May be waiting for you"))
}
