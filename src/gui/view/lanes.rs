//! Every agent as a lane on a common time axis.

use std::time::Duration;

use gpui::{Context, Div, FontWeight, div, prelude::*, px, relative};

use super::track::Track;
use super::widgets::{self, Explained, secondary};
use super::{Look, MonitorView, SMALL_SIZE, expansion, messages};
use crate::format::{self, UNKNOWN};
use crate::groups::FolderGroup;
use crate::gui::icons::Icon;
use crate::gui::layout::LaneStyle;
use crate::gui::state::{Expansion, Line, WindowState};
use crate::gui::timeline::{Axis, Tick};
use crate::monitor::Row;
use crate::sessions::activity::{RATE_TIME, Span};
use crate::status::{Status, silence};
use crate::table::{self, tool_name};

const LABEL_WIDTH: f32 = 208.0;
const READOUT_WIDTH: f32 = 136.0;
const LANE_PADDING: f32 = 12.0;
const LANE_GAP: f32 = 16.0;
const TRACK_HEIGHT: f32 = 40.0;
const LANE_BORDERS: f32 = 2.0;
const WINDOW_MARGINS: f32 = 32.0;
const WAITING_BORDER_OPACITY: f32 = 0.55;

/// What all lanes share, so that they can be compared.
struct Scale {
    axis: Axis,
    ticks: Vec<Tick>,
    most_tokens: u64,
}

pub fn render(view: &MonitorView, look: &Look, cx: &mut Context<MonitorView>) -> impl IntoElement + use<> {
    let state = &view.state;
    let area = div().flex_1().min_h(px(0.0)).flex().flex_col().gap_1();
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
        ticks: axis.ticks(track_width(look), &view.zone),
        most_tokens: rows.flat_map(|row| token_bars(row, &axis)).map(|bar| bar.new_tokens).max().unwrap_or(0),
    };
    let lanes = lines.iter().map(|line| match line {
        Line::Folder(group) => folder_heading(group, look).into_any_element(),
        Line::Agent { index, row } => lane(*index, row, state, &scale, look, cx).into_any_element(),
    });
    area.child(time_axis(&scale, look)).child(
        div()
            .id("lanes")
            .flex_1()
            .min_h(px(0.0))
            .flex()
            .flex_col()
            .gap_2()
            .overflow_y_scroll()
            .track_scroll(&view.list_scroll)
            .children(lanes),
    )
}

fn track_width(look: &Look) -> f32 {
    let around = WINDOW_MARGINS + LANE_BORDERS + 2.0 * LANE_PADDING;
    let beside = match look.layout.lanes {
        LaneStyle::Wide => LABEL_WIDTH + READOUT_WIDTH + 2.0 * LANE_GAP,
        LaneStyle::Stacked => 0.0,
    };
    (look.window_width - around - beside).max(0.0)
}

fn token_bars(row: &Row, axis: &Axis) -> Vec<crate::gui::timeline::TokenBar> {
    row.session.as_ref().map(|session| axis.token_bars(&session.activity.token_minutes)).unwrap_or_default()
}

/// The labels stand exactly above the lines in the tracks.
fn time_axis(scale: &Scale, look: &Look) -> impl IntoElement + use<> {
    let label = |tick: &Tick| {
        div()
            .absolute()
            .left(relative(tick.position))
            .ml(px(-20.0))
            .w(px(40.0))
            .text_center()
            .child(tick.label.clone())
    };
    let labels = scale.ticks.iter().map(label);
    let is_wide = look.layout.lanes == LaneStyle::Wide;
    div()
        .flex_none()
        .h(px(20.0))
        .px(px(LANE_PADDING + LANE_BORDERS / 2.0))
        .flex()
        .gap(px(LANE_GAP))
        .text_size(SMALL_SIZE)
        .text_color(look.theme.secondary_text)
        .when(is_wide, |axis| axis.child(div().flex_none().w(px(LABEL_WIDTH))))
        .child(div().relative().flex_1().children(labels))
        .when(is_wide, |axis| axis.child(div().flex_none().w(px(READOUT_WIDTH))))
}

fn folder_heading(group: &FolderGroup, look: &Look) -> impl IntoElement + use<> {
    let home = std::env::home_dir();
    let folder = group.folder.as_deref().map(|folder| format::folder(folder, home.as_deref()));
    let agents = if group.agents == 1 { "1 agent".to_owned() } else { format!("{} agents", group.agents) };
    let sums = format!("{agents}, {}, {:.0}% CPU", format::bytes(group.memory_bytes), group.cpu_percent);
    div()
        .flex_none()
        .pt_2()
        .flex()
        .items_center()
        .gap_2()
        .child(widgets::icon(Icon::FolderOpen, look.theme.secondary_text))
        .child(widgets::path(table::or_unknown(folder), look).text_color(look.theme.text))
        .child(secondary(sums, look).flex_none())
}

fn lane(
    index: usize,
    row: &Row,
    state: &WindowState,
    scale: &Scale,
    look: &Look,
    cx: &mut Context<MonitorView>,
) -> impl IntoElement + use<> {
    let theme = look.theme;
    let status = state.status_of(row);
    let is_selected = state.selected_index() == Some(index);
    let expansion = if is_selected { state.expansion } else { Expansion::Closed };
    let border = match status {
        _ if is_selected => theme.accent,
        Status::Waiting => theme.waiting.opacity(WAITING_BORDER_OPACITY),
        _ => theme.border,
    };
    let track = div()
        .id("track")
        .h(px(TRACK_HEIGHT))
        .w_full()
        .explained(TRACK_EXPLANATION, look)
        .child(track(row, status, scale).draw(theme));
    let label = label(row, status, expansion, scale, look);
    let readout = readout(row, scale, look);
    let summary = match look.layout.lanes {
        LaneStyle::Wide => div()
            .flex()
            .items_center()
            .gap(px(LANE_GAP))
            .child(label.flex_none().w(px(LABEL_WIDTH)))
            .child(div().flex_1().min_w(px(0.0)).child(track))
            .child(readout.flex_none().w(px(READOUT_WIDTH))),
        LaneStyle::Stacked => div()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().flex().gap_2().child(label.flex_1()).child(readout.flex_none()))
            .child(track),
    };
    div()
        .id(("lane", index))
        .flex_none()
        .rounded(px(10.0))
        .border_1()
        .border_color(border)
        .bg(theme.surface)
        .child(
            summary
                .id("summary")
                .px(px(LANE_PADDING))
                .py_2()
                .rounded(px(10.0))
                .cursor_pointer()
                .hover(|summary| summary.bg(theme.hovered()))
                .active(|summary| summary.bg(theme.pressed()))
                .on_click(cx.listener(move |view, _, _, cx| view.change(|state| state.activate(index), cx))),
        )
        .when(expansion == Expansion::Open, |lane| lane.child(expansion::render(state, row, look, cx)))
}

const TRACK_EXPLANATION: &str = "Green: working. Red: may be waiting for you. Grey: running without activity. \
     Blue bars: new tokens, on the same scale in all lanes. The times come from the session files, so they \
     are a guess.";

fn track(row: &Row, status: Status, scale: &Scale) -> Track {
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

fn label(row: &Row, status: Status, expansion: Expansion, scale: &Scale, look: &Look) -> Div {
    let theme = look.theme;
    let folder = row.agent.folder.as_deref().map(|folder| format::folder(folder, None));
    let name = folder.as_deref().map_or(UNKNOWN, format::last_part).to_owned();
    let chevron = match expansion {
        Expansion::Open => Icon::ChevronDown,
        Expansion::Closed => Icon::ChevronRight,
    };
    let status_line = div()
        .flex()
        .gap_1()
        .text_size(SMALL_SIZE)
        .whitespace_nowrap()
        .child(
            div()
                .flex_none()
                .font_weight(FontWeight::MEDIUM)
                .text_color(widgets::status_color(status, theme))
                .child(status_words(row, status, scale)),
        )
        .child(secondary(format!("{} {}", tool_name(row.agent.tool), row.agent.pid), look));
    div()
        .min_w(px(0.0))
        .flex()
        .items_center()
        .gap_2()
        .child(chevron.draw(px(12.0), theme.secondary_text))
        .child(widgets::status_icon(status, px(20.0), theme))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .child(div().truncate().font_weight(FontWeight::SEMIBOLD).child(name))
                .child(status_line),
        )
}

fn status_words(row: &Row, status: Status, scale: &Scale) -> String {
    let silence = silence(row, scale.axis.now).map(short_time).unwrap_or_default();
    match status {
        Status::Working => "Working".to_owned(),
        Status::Waiting => format!("Waiting {silence}"),
        Status::Idle => format!("Idle {silence}"),
        Status::Unknown => "Unknown".to_owned(),
    }
}

/// Only the largest unit, so that the label does not change its width all the time.
fn short_time(time: Duration) -> String {
    let text = format::duration(time);
    text.split(' ').next().unwrap_or_default().to_owned()
}

fn readout(row: &Row, scale: &Scale, look: &Look) -> Div {
    let rate = row.session.as_ref().map(|session| session.activity.token_rate(scale.axis.now, RATE_TIME));
    let mark = if row.is_guessed() { "?" } else { "" };
    let rate = match rate {
        Some(rate) => format!("{}{mark} tok/min", format::token_count(rate.round() as u64)),
        None => format!("tokens {UNKNOWN}"),
    };
    div()
        .text_right()
        .whitespace_nowrap()
        .child(div().child(format!(
            "{}  {:.0}%",
            format::bytes(row.agent.memory_bytes),
            row.agent.cpu_percent
        )))
        .child(secondary(rate, look))
}
