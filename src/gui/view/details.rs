//! What is known about the selected agent: facts, charts of CPU and memory, tokens by source and model,
//! and actions for its folder.

use gpui::{Context, Div, FontWeight, Stateful, div, prelude::*, px, relative};

use super::filters::{explanation, state_name};
use super::list::project_name;
use super::summary::COST_EXPLANATION;
use super::widgets::{BAR_HEIGHT, Button, ButtonKind, SMALL_SIZE, Tip, fact, path, small, title};
use super::{Look, MonitorView};
use crate::agents::Tool;
use crate::cost;
use crate::format::{self, UNKNOWN};
use crate::gui::ToggleDetails;
use crate::gui::chart::chart;
use crate::gui::history::{MAX_SAMPLES, Sample};
use crate::gui::icons::Icon;
use crate::gui::keys::REVEAL_LABEL;
use crate::gui::layout::{DETAILS_WIDTH, DetailsPlace};
use crate::gui::state::WindowState;
use crate::gui::theme::Theme;
use crate::monitor::Row;
use crate::sessions::activity::RATE_TIME;
use crate::sessions::{MatchKind, TokenTotals};
use crate::settings::Settings;
use crate::status::Status;
use crate::table;

const CHART_HEIGHT: f32 = 40.0;
/// A young history starts at the right edge instead of being stretched.
const FEWEST_SAMPLES_ACROSS: usize = 30;
const FULL_CORE: f32 = 100.0;
/// Free room above the highest memory value.
const MEMORY_HEADROOM: f32 = 1.1;
const MOST_MODELS: usize = 4;
/// Of the room for the list and the details when they are above each other.
const SHARE_BELOW: f32 = 0.5;

pub fn render(
    state: &WindowState,
    row: &Row,
    look: &Look,
    cx: &mut Context<MonitorView>,
) -> impl IntoElement + use<> {
    let theme = &look.theme;
    let [cpu, memory] = charts(state, theme);
    let section = || div().flex_none().px(px(12.)).py(px(12.)).border_t_1().border_color(theme.border);
    let content = div()
        .id("details-content")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .child(section().child(facts(state, row, theme)))
        .child(section().flex().flex_col().gap(px(12.)).child(cpu).child(memory))
        .child(section().child(token_table(row, theme)))
        .child(section().child(models(row, &state.settings, theme)));
    let panel = div()
        .flex()
        .flex_col()
        .min_h_0()
        .bg(theme.panel)
        .border_color(theme.border)
        .child(heading(row, look))
        .child(folder_line(state, row, theme, cx))
        .child(content);
    match look.layout.details {
        DetailsPlace::Beside => panel.flex_none().h_full().w(px(DETAILS_WIDTH)).border_l_1(),
        DetailsPlace::Below => panel.flex_none().w_full().h(relative(SHARE_BELOW)).border_t_1(),
        DetailsPlace::InsteadOfList => panel.size_full(),
    }
}

fn heading(row: &Row, look: &Look) -> Div {
    let theme = &look.theme;
    let close = Button {
        id: "hide-details",
        kind: ButtonKind::Quiet,
        icon: Icon::X,
        label: None,
        tip: Tip::new("Hide the details").with_shortcut("Enter".to_owned()),
    };
    // The toolbar has the same button, but here nothing else says how to get back.
    let has_close = look.layout.details != DetailsPlace::Beside;
    div()
        .flex_none()
        .h(BAR_HEIGHT)
        .pl(px(12.))
        .pr(px(8.))
        .flex()
        .items_center()
        .child(title(project_name(row)).flex_1().min_w_0())
        .when(has_close, |line| {
            line.child(close.draw(theme, |_, window, cx| window.dispatch_action(Box::new(ToggleDetails), cx)))
        })
}

fn folder_line(state: &WindowState, row: &Row, theme: &Theme, cx: &mut Context<MonitorView>) -> Div {
    let home = std::env::home_dir();
    let folder = row.agent.folder.as_deref();
    let text = table::or_unknown(folder.map(|folder| format::folder(folder, home.as_deref())));
    let full = table::or_unknown(folder.map(|folder| format::folder(folder, None)));
    let path = path(text, theme).id("path").tooltip(Tip::new(full).show(theme));
    let lines = div().flex_none().px(px(12.)).pb(px(8.)).flex().flex_col().gap(px(4.)).child(path);
    lines.when(folder.is_some(), |lines| lines.child(folder_buttons(state, theme, cx)))
}

fn folder_buttons(state: &WindowState, theme: &Theme, cx: &mut Context<MonitorView>) -> Div {
    let is_filtered = state.filter().folder.is_some();
    let button = |id, icon, label, tip: &'static str, key: &str| Button {
        id,
        kind: ButtonKind::Quiet,
        icon,
        label,
        tip: Tip::new(tip).with_shortcut(key.to_owned()),
    };
    let copy = button("copy", Icon::Copy, Some("Copy path"), "Copy the folder path", "C");
    let reveal =
        button("reveal", Icon::FolderSearch, Some(REVEAL_LABEL), "Show the folder in the file manager", "O");
    let only = Button {
        kind: if is_filtered { ButtonKind::Chosen } else { ButtonKind::Quiet },
        ..button("only-folder", Icon::Funnel, None, "List only the agents in this folder", "D")
    };
    // The icon of the first button stands below the path.
    div()
        .ml(px(-9.))
        .flex()
        .gap(px(4.))
        .child(copy.draw(theme, cx.listener(|view, _, _, cx| view.copy_folder(cx))))
        .child(reveal.draw(theme, cx.listener(|view, _, _, cx| view.show_folder(cx))))
        .child(only.draw(theme, cx.listener(|view, _, _, cx| view.change(WindowState::toggle_folder, cx))))
}

fn facts(state: &WindowState, row: &Row, theme: &Theme) -> Div {
    let status = state.status_of(row);
    let now = state.snapshot().map(|snapshot| snapshot.taken_at);
    let session = row.session.as_ref();
    let program = match row.agent.tool {
        Tool::Claude => "Claude Code",
        Tool::Codex => "Codex",
    };
    let last_activity = session
        .and_then(|session| session.last_activity)
        .zip(now)
        .map(|(time, now)| marked(format::time_ago(time, now), row));
    let rate = session.zip(now).map(|(session, now)| session.activity.token_rate(now, RATE_TIME));
    let rate = rate.map(|rate| marked_count(rate.round() as u64, row));
    let (match_name, match_explanation) = session_match(row);
    let plain = |name, value: String| fact(name, div().truncate().child(value), theme).id(name);
    let line = |left: Stateful<Div>, right: Stateful<Div>| {
        div().flex().gap(px(12.)).children([left, right].map(|fact| fact.flex_1().min_w_0()))
    };
    let state_color = if status == Status::Waiting { theme.warning } else { theme.text };
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(line(
            plain("State", state_name(status).to_owned())
                .text_color(state_color)
                .tooltip(Tip::new(explanation(status)).show(theme)),
            plain("Last activity", table::or_unknown(last_activity)),
        ))
        .child(line(
            plain("Program", format!("{program}, {}", row.agent.pid))
                .tooltip(Tip::new("The number is the process ID.").show(theme)),
            plain("Running", format::duration(row.agent.running_time)),
        ))
        .child(line(
            plain("Session", match_name.to_owned()).tooltip(Tip::new(match_explanation).show(theme)),
            plain("New tokens per minute", table::or_unknown(rate)),
        ))
}

fn session_match(row: &Row) -> (&'static str, &'static str) {
    match row.session.as_ref().map(|session| session.matched_by) {
        Some(MatchKind::Exact) => ("Certain", "Claude Code itself names this session."),
        Some(MatchKind::Folder) => (
            "Guessed by folder",
            "Found by its folder, so it may be another session. Its values are marked with a question mark.",
        ),
        None => ("Unknown", "No session or several sessions fit, so tokens and activity are unknown."),
    }
}

fn charts(state: &WindowState, theme: &Theme) -> [Stateful<Div>; 2] {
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
    .map(|content| content.draw(theme))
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
    fn draw(self, theme: &Theme) -> Stateful<Div> {
        let across = self.values.len().clamp(FEWEST_SAMPLES_ACROSS, MAX_SAMPLES);
        let drawing = chart(self.values, self.top, across, theme.accent, theme.border);
        div()
            .id(self.title)
            .flex()
            .flex_col()
            .gap(px(4.))
            .tooltip(Tip::new(self.explanation).show(theme))
            .child(title_line(self.title, self.value))
            .child(div().h(px(CHART_HEIGHT)).w_full().child(drawing))
    }
}

fn title_line(title: &'static str, value: String) -> Div {
    let value = div().flex_none().whitespace_nowrap().font_weight(FontWeight::SEMIBOLD).child(value);
    div()
        .flex()
        .justify_between()
        .gap(px(8.))
        .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
        .child(value)
}

fn token_table(row: &Row, theme: &Theme) -> Div {
    let known = row.session.as_ref().and_then(|session| session.tokens);
    let sum = table::or_unknown(known.map(|tokens| marked_count(tokens.total().sum(), row)));
    let titles = ["Input", "Cached", "Output"].map(str::to_owned);
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(title_line("Tokens", sum))
        .child(token_line("", titles, theme).text_color(theme.muted))
        .child(token_line("Main", counts(known.map(|tokens| tokens.main), row), theme))
        .child(token_line("Subagents", counts(row.subagent_tokens(), row), theme))
        .child(
            token_line("Total", counts(known.map(|tokens| tokens.total()), row), theme)
                .font_weight(FontWeight::SEMIBOLD),
        )
}

fn marked_count(count: u64, row: &Row) -> String {
    marked(format::token_count(count), row)
}

fn marked(text: String, row: &Row) -> String {
    if row.is_guessed() { format!("{text}{}", table::GUESS_MARK) } else { text }
}

fn counts(tokens: Option<TokenTotals>, row: &Row) -> [String; 3] {
    let Some(tokens) = tokens else { return [UNKNOWN; 3].map(str::to_owned) };
    [tokens.input, tokens.cached, tokens.output].map(|count| marked_count(count, row))
}

fn token_line(name: &'static str, texts: [String; 3], theme: &Theme) -> Div {
    let value = |text: String| {
        let is_unknown = text == UNKNOWN;
        div()
            .flex_1()
            .text_right()
            .whitespace_nowrap()
            .when(is_unknown, |value| value.text_color(theme.muted))
            .child(text)
    };
    div()
        .flex()
        .gap(px(4.))
        .text_size(SMALL_SIZE)
        .child(div().flex_none().w(px(64.0)).child(name))
        .children(texts.map(value))
}

fn models(row: &Row, settings: &Settings, theme: &Theme) -> Div {
    let models = row.session.as_ref().map(|session| &session.models[..]).unwrap_or_default();
    let cost = cost::estimate(models, settings).map(|cost| format!("about {}", cost.text(settings)));
    let line = |used: &crate::sessions::ModelTokens| {
        let name = used.model.as_deref().unwrap_or(UNKNOWN).to_owned();
        div()
            .flex()
            .justify_between()
            .gap(px(8.))
            .text_size(SMALL_SIZE)
            .child(div().min_w(px(0.0)).truncate().child(name))
            .child(div().flex_none().child(marked_count(used.tokens.sum(), row)))
    };
    let more = models.len().saturating_sub(MOST_MODELS);
    let title = title_line("Models", cost.unwrap_or_default())
        .id("models")
        .tooltip(Tip::new(COST_EXPLANATION).show(theme));
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(title)
        .when(models.is_empty(), |list| list.child(small("No model is known yet", theme)))
        .children(models.iter().take(MOST_MODELS).map(line))
        .when(more > 0, |list| list.child(small(format!("and {more} more"), theme)))
}
