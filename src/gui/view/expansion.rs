//! The open lane: charts of CPU and memory, tokens by source and model, and actions for its folder.

use gpui::{AnyElement, Context, Div, FontWeight, Stateful, div, prelude::*, px};

use super::header::COST_EXPLANATION;
use super::widgets::{self, ButtonState, Explained, badge, path, secondary, section_title};
use super::{Look, MonitorView, SMALL_SIZE};
use crate::cost;
use crate::format::{self, UNKNOWN};
use crate::gui::chart::chart;
use crate::gui::history::{MAX_SAMPLES, Sample};
use crate::gui::icons::Icon;
use crate::gui::layout::LaneStyle;
use crate::gui::state::WindowState;
use crate::monitor::Row;
use crate::sessions::{MatchKind, TokenTotals};
use crate::settings::Settings;
use crate::table;

const CHART_HEIGHT: f32 = 56.0;
/// A young history starts at the right edge instead of being stretched.
const FEWEST_SAMPLES_ACROSS: usize = 30;
const FULL_CORE: f32 = 100.0;
/// Free room above the highest memory value.
const MEMORY_HEADROOM: f32 = 1.1;
const MOST_MODELS: usize = 4;

pub fn render(
    state: &WindowState,
    row: &Row,
    look: &Look,
    cx: &mut Context<MonitorView>,
) -> impl IntoElement + use<> {
    let [cpu, memory] = charts(state, look);
    let part = |content: Div| content.flex_1().min_w(px(0.0));
    let details = div()
        .flex()
        .gap_6()
        .child(part(div().flex().flex_col().gap_3().child(cpu).child(memory)))
        .child(part(token_table(row, look)))
        .child(part(models(row, &state.settings, look)));
    let details = if look.layout.lanes == LaneStyle::Stacked { details.flex_col().gap_4() } else { details };
    div()
        .px_3()
        .py_3()
        .flex()
        .flex_col()
        .gap_3()
        .border_t_1()
        .border_color(look.theme.border)
        .child(facts(state, row, look, cx))
        .child(details)
}

fn facts(state: &WindowState, row: &Row, look: &Look, cx: &mut Context<MonitorView>) -> Div {
    let home = std::env::home_dir();
    let folder = row.agent.folder.as_deref().map(|folder| format::folder(folder, home.as_deref()));
    let running = format!("Running {}", format::duration(row.agent.running_time));
    let line = div().flex().flex_wrap().items_center().gap_2();
    line.child(path(table::or_unknown(folder.clone()), look))
        .child(secondary(running, look).flex_none())
        .child(session_badge(row, look))
        .child(div().flex_1())
        .when(folder.is_some(), |line| line.children(folder_buttons(state, look, cx)))
}

fn folder_buttons(state: &WindowState, look: &Look, cx: &mut Context<MonitorView>) -> [AnyElement; 3] {
    let is_filtered = state.filter().folder.is_some();
    let filter_state = if is_filtered { ButtonState::On } else { ButtonState::Normal };
    let show_text = if cfg!(target_os = "macos") { "Show in Finder" } else { "Show folder" };
    [
        widgets::button("copy", Icon::Copy, Some("Copy path".into()), ButtonState::Normal, look)
            .explained("Copy the folder path (C)", look)
            .on_click(cx.listener(|view, _, _, cx| view.copy_folder(cx)))
            .into_any_element(),
        widgets::button("reveal", Icon::FolderOpen, Some(show_text.into()), ButtonState::Normal, look)
            .explained("Show the folder in the file manager (O)", look)
            .on_click(cx.listener(|view, _, _, cx| view.show_folder(cx)))
            .into_any_element(),
        widgets::button("only-folder", Icon::Funnel, Some("Only this folder".into()), filter_state, look)
            .explained("Show only agents in this folder (D)", look)
            .on_click(cx.listener(|view, _, _, cx| view.change(WindowState::toggle_folder, cx)))
            .into_any_element(),
    ]
}

fn session_badge(row: &Row, look: &Look) -> impl IntoElement + use<> {
    let theme = look.theme;
    let (icon, text, color, explanation) = match row.session.as_ref().map(|session| session.matched_by) {
        Some(MatchKind::Exact) => {
            (Icon::CircleCheck, "Session exact", theme.working, "Claude Code itself names this session.")
        }
        Some(MatchKind::Folder) => (
            Icon::CircleQuestion,
            "Session guessed",
            theme.waiting,
            "Found by its folder, so it may be another session. Its values are marked with a question mark.",
        ),
        None => (
            Icon::CircleSlash,
            "Session unknown",
            theme.secondary_text,
            "No session or several sessions fit, so tokens and activity are unknown.",
        ),
    };
    badge(Some(icon), text, color).id("session").explained(explanation, look)
}

fn charts(state: &WindowState, look: &Look) -> [Stateful<Div>; 2] {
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
            explanation: format!("Last {span}, top {cpu_top:.0}%"),
            values: cpu,
            top: cpu_top,
        },
        ChartContent {
            title: "Memory",
            value: format::bytes(latest.memory_bytes),
            explanation: format!("Last {span}, top {}", format::bytes(memory_top as u64)),
            values: memory,
            top: memory_top,
        },
    ]
    .map(|content| content.draw(look))
}

fn highest(values: &[f32]) -> f32 {
    values.iter().copied().fold(0.0, f32::max)
}

struct ChartContent {
    title: &'static str,
    value: String,
    explanation: String,
    values: Vec<f32>,
    top: f32,
}

impl ChartContent {
    fn draw(self, look: &Look) -> Stateful<Div> {
        let across = self.values.len().clamp(FEWEST_SAMPLES_ACROSS, MAX_SAMPLES);
        let drawing = chart(self.values, self.top, across, look.theme.accent, look.theme.border);
        div()
            .id(self.title)
            .flex()
            .flex_col()
            .gap_1()
            .explained(self.explanation, look)
            .child(title_line(self.title, self.value))
            .child(div().h(px(CHART_HEIGHT)).w_full().child(drawing))
    }
}

fn title_line(title: &'static str, value: String) -> Div {
    let value = div().flex_none().whitespace_nowrap().font_weight(FontWeight::SEMIBOLD).child(value);
    div().flex().justify_between().gap_2().child(section_title(title)).child(value)
}

fn token_table(row: &Row, look: &Look) -> Div {
    let known = row.session.as_ref().and_then(|session| session.tokens);
    let sum = table::or_unknown(known.map(|tokens| marked_count(tokens.total().sum(), row)));
    let titles = ["Input", "Cached", "Output"].map(str::to_owned);
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(title_line("Tokens", sum))
        .child(token_line("", titles, look).text_color(look.theme.secondary_text))
        .child(token_line("Main", counts(known.map(|tokens| tokens.main), row), look))
        .child(token_line("Subagents", counts(row.subagent_tokens(), row), look))
        .child(
            token_line("Total", counts(known.map(|tokens| tokens.total()), row), look)
                .font_weight(FontWeight::SEMIBOLD),
        )
}

fn marked_count(count: u64, row: &Row) -> String {
    let mark = if row.is_guessed() { table::GUESS_MARK.to_string() } else { String::new() };
    format!("{}{mark}", format::token_count(count))
}

fn counts(tokens: Option<TokenTotals>, row: &Row) -> [String; 3] {
    let Some(tokens) = tokens else { return [UNKNOWN; 3].map(str::to_owned) };
    [tokens.input, tokens.cached, tokens.output].map(|count| marked_count(count, row))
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

fn models(row: &Row, settings: &Settings, look: &Look) -> Div {
    let models = row.session.as_ref().map(|session| &session.models[..]).unwrap_or_default();
    let cost = cost::estimate(models, settings).map(|cost| format!("about {}", cost.text(settings)));
    let line = |used: &crate::sessions::ModelTokens| {
        let name = used.model.as_deref().unwrap_or(UNKNOWN).to_owned();
        div()
            .flex()
            .justify_between()
            .gap_2()
            .text_size(SMALL_SIZE)
            .child(div().min_w(px(0.0)).truncate().child(name))
            .child(div().flex_none().child(marked_count(used.tokens.sum(), row)))
    };
    let more = models.len().saturating_sub(MOST_MODELS);
    let title = title_line("Models", cost.unwrap_or_default()).id("models").explained(COST_EXPLANATION, look);
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(title)
        .when(models.is_empty(), |list| list.child(secondary("No model is known yet", look)))
        .children(models.iter().take(MOST_MODELS).map(line))
        .when(more > 0, |list| list.child(secondary(format!("and {more} more"), look)))
}
