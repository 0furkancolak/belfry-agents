//! The selected agent: how its session was found, charts of CPU and memory, and tokens by source.

use gpui::{Div, FontWeight, Stateful, div, prelude::*, px};

use super::agents::{all_tokens, last_part, tool_badge};
use super::widgets::{self, Explained, badge, path, secondary, section_title};
use super::{Look, MARGIN, SMALL_SIZE};
use crate::format::{self, UNKNOWN};
use crate::gui::chart::chart;
use crate::gui::history::{MAX_SAMPLES, Sample};
use crate::gui::icons::Icon;
use crate::gui::layout::DetailPlace;
use crate::gui::state::WindowState;
use crate::monitor::Row;
use crate::sessions::{MatchKind, TokenTotals};
use crate::table;

pub const SIDE_WIDTH: f32 = 320.0;
const SIDE_CHART_HEIGHT: f32 = 60.0;
const BOTTOM_CHART_HEIGHT: f32 = 56.0;
/// The table needs more room than one chart.
const BOTTOM_TABLE_SHARE: f32 = 1.4;
/// A young history starts at the right edge instead of being stretched.
const FEWEST_SAMPLES_ACROSS: usize = 30;
const FULL_CORE: f32 = 100.0;
/// Free room above the highest memory value.
const MEMORY_HEADROOM: f32 = 1.1;
const SUBAGENT_BAR_OPACITY: f32 = 0.45;

pub fn render(state: &WindowState, look: &Look) -> Option<impl IntoElement + use<>> {
    let row = state.selected_row()?;
    let panel = widgets::card(look).id("details").p(MARGIN).flex().flex_col();
    Some(match look.layout.details {
        DetailPlace::Hidden => return None,
        DetailPlace::Side => panel
            .flex_none()
            .w(px(SIDE_WIDTH))
            .overflow_y_scroll()
            .gap_3()
            .child(heading(row, look))
            .child(facts(row, look))
            .children(charts(state, ChartSize::WithCaption, look))
            .child(tokens(row, look)),
        DetailPlace::Bottom => panel.flex_none().gap_3().child(short_heading(row, look)).child(
            div()
                .flex()
                .gap_4()
                .children(charts(state, ChartSize::Small, look).map(|chart| chart.flex_1().min_w(px(0.0))))
                .child(wide_part(token_table(row, look))),
        ),
        DetailPlace::BottomTokens => {
            panel.flex_none().gap_3().child(short_heading(row, look)).child(token_table(row, look))
        }
    })
}

fn wide_part(mut element: Div) -> Div {
    element.style().flex_grow = Some(BOTTOM_TABLE_SHARE);
    element.flex_basis(px(0.0)).min_w(px(0.0))
}

fn folder_text(row: &Row) -> String {
    let home = std::env::home_dir();
    table::or_unknown(row.agent.folder.as_deref().map(|folder| format::folder(folder, home.as_deref())))
}

fn heading(row: &Row, look: &Look) -> impl IntoElement + use<> {
    let folder = folder_text(row);
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(section_title(last_part(&folder).to_owned()).flex_1())
                .child(tool_badge(row.agent.tool, look.theme)),
        )
        .child(path(folder.clone(), look).id("details-path").explained(folder, look))
}

/// One line, for the panel below the list.
fn short_heading(row: &Row, look: &Look) -> impl IntoElement + use<> {
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(section_title(last_part(&folder_text(row)).to_owned()))
        .child(secondary(format!("PID {}", row.agent.pid), look).flex_none())
        .child(div().flex_1())
        .child(session_badge(row, look))
}

fn facts(row: &Row, look: &Look) -> impl IntoElement + use<> {
    let fact = |name: &'static str, value: gpui::AnyElement| {
        div()
            .flex()
            .justify_between()
            .child(div().text_color(look.theme.secondary_text).child(name))
            .child(value)
    };
    let process = format!("{}, running {}", row.agent.pid, format::duration(row.agent.running_time));
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap_1()
        .child(fact("Process", process.into_any_element()))
        .child(fact("Session", session_badge(row, look).into_any_element()))
}

fn session_badge(row: &Row, look: &Look) -> impl IntoElement + use<> {
    let theme = look.theme;
    let (icon, text, color, explanation) = match row.session.as_ref().map(|session| session.matched_by) {
        Some(MatchKind::Exact) => {
            (Icon::CircleCheck, "Exact", theme.success, "Claude Code itself names this session.")
        }
        Some(MatchKind::Folder) => (
            Icon::CircleQuestion,
            "Guessed",
            theme.warning,
            "Found by its folder, so it may be another session. Its values are marked with a question mark.",
        ),
        None => (
            Icon::CircleSlash,
            "Unknown",
            theme.secondary_text,
            "No session or several sessions fit, so tokens and activity are unknown.",
        ),
    };
    badge(Some(icon), text, color).id("session").explained(explanation, look)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChartSize {
    WithCaption,
    /// The caption moves into the tooltip.
    Small,
}

fn charts(state: &WindowState, size: ChartSize, look: &Look) -> [Stateful<Div>; 2] {
    let samples = state.selected_history();
    let cpu: Vec<f32> = samples.iter().map(|sample| sample.cpu_percent).collect();
    let memory: Vec<f32> = samples.iter().map(|sample| sample.memory_bytes as f32).collect();
    let latest = samples.last().copied().unwrap_or(Sample { memory_bytes: 0, cpu_percent: 0.0 });
    let cpu_top = (highest(&cpu) / FULL_CORE).ceil().max(1.0) * FULL_CORE;
    let memory_top = highest(&memory) * MEMORY_HEADROOM;
    let span = format::duration(state.interval * samples.len().saturating_sub(1) as u32);
    [
        ChartContent {
            title: "CPU",
            value: format!("{:.1}%", latest.cpu_percent),
            scale: format!("Top {cpu_top:.0}%"),
            span: span.clone(),
            values: cpu,
            top: cpu_top,
        },
        ChartContent {
            title: "Memory",
            value: format::bytes(latest.memory_bytes),
            scale: format!("Top {}", format::bytes(memory_top as u64)),
            span,
            values: memory,
            top: memory_top,
        },
    ]
    .map(|content| content.draw(size, look))
}

fn highest(values: &[f32]) -> f32 {
    values.iter().copied().fold(0.0, f32::max)
}

struct ChartContent {
    title: &'static str,
    value: String,
    scale: String,
    span: String,
    values: Vec<f32>,
    top: f32,
}

impl ChartContent {
    fn draw(self, size: ChartSize, look: &Look) -> Stateful<Div> {
        let across = self.values.len().clamp(FEWEST_SAMPLES_ACROSS, MAX_SAMPLES);
        let line = || div().flex().justify_between().items_center();
        let theme = look.theme;
        let height = match size {
            ChartSize::WithCaption => SIDE_CHART_HEIGHT,
            ChartSize::Small => BOTTOM_CHART_HEIGHT,
        };
        let drawing = chart(self.values, self.top, across, theme.accent, theme.border);
        let span = format!("Last {}", self.span);
        let explanation = format!("{span}, {}", self.scale);
        let caption = line().child(secondary(span, look)).child(secondary(self.scale, look));
        div()
            .id(self.title)
            .flex_none()
            .flex()
            .flex_col()
            .gap_1()
            .child(line().child(section_title(self.title)).child(number(self.value)))
            .child(div().h(px(height)).w_full().child(drawing))
            .when(size == ChartSize::WithCaption, |chart| chart.child(caption))
            .when(size == ChartSize::Small, |chart| chart.explained(explanation, look))
    }
}

fn number(text: String) -> Div {
    div().whitespace_nowrap().font_weight(FontWeight::SEMIBOLD).child(text)
}

fn tokens(row: &Row, look: &Look) -> impl IntoElement + use<> {
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap_2()
        .child(div().flex().justify_between().child(section_title("Tokens")).child(number(all_tokens(row))))
        .children(source_bar(row, look))
        .child(token_table(row, look))
}

/// Shares of the agent itself and of its subagents. Codex does not tell them apart.
fn source_bar(row: &Row, look: &Look) -> Option<impl IntoElement + use<>> {
    let subagents = row.subagent_tokens()?.sum() as f32;
    let total = row.session.as_ref()?.tokens?.total().sum() as f32;
    if total == 0.0 {
        return None;
    }
    let color = look.theme.accent;
    let legend = |color, name: &str, count: f32| {
        div()
            .flex()
            .items_center()
            .gap_1()
            .child(div().size(px(8.0)).rounded(px(2.0)).bg(color))
            .child(secondary(format!("{name} {:.0}%", count / total * 100.0), look))
    };
    let part = |color, count: f32| {
        let mut part = div().h_full().bg(color);
        part.style().flex_grow = Some(count / total);
        part
    };
    let light = color.opacity(SUBAGENT_BAR_OPACITY);
    let main = total - subagents;
    Some(
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .h(px(8.0))
                    .flex()
                    .rounded_full()
                    .overflow_hidden()
                    .child(part(color, main))
                    .child(part(light, subagents)),
            )
            .child(div().flex().gap_3().child(legend(color, "Main", main)).child(legend(
                light,
                "Subagents",
                subagents,
            ))),
    )
}

fn token_table(row: &Row, look: &Look) -> Div {
    let known = row.session.as_ref().and_then(|session| session.tokens);
    let titles = ["Input", "Cached", "Output"].map(str::to_owned);
    div()
        .flex()
        .flex_col()
        .child(token_line("", titles, look).text_color(look.theme.secondary_text))
        .child(token_line("Main", counts(known.map(|tokens| tokens.main), row), look))
        .child(token_line("Subagents", counts(row.subagent_tokens(), row), look))
        .child(
            token_line("Total", counts(known.map(|tokens| tokens.total()), row), look)
                .font_weight(FontWeight::SEMIBOLD),
        )
}

fn counts(tokens: Option<TokenTotals>, row: &Row) -> [String; 3] {
    let Some(tokens) = tokens else { return [UNKNOWN; 3].map(str::to_owned) };
    let mark = if row.is_guessed() { table::GUESS_MARK.to_string() } else { String::new() };
    [tokens.input, tokens.cached, tokens.output].map(|count| format!("{}{mark}", format::token_count(count)))
}

fn token_line(name: &'static str, texts: [String; 3], look: &Look) -> Div {
    let value = |text: String| {
        let is_unknown = text == UNKNOWN;
        div()
            .flex_1()
            .text_right()
            .whitespace_nowrap()
            .when(is_unknown, |value| value.text_color(look.theme.secondary_text))
            .child(text)
    };
    div()
        .flex()
        .gap_1()
        .text_size(SMALL_SIZE)
        .child(div().flex_none().w(px(64.0)).child(name))
        .children(texts.map(value))
}
