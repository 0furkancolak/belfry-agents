//! The selected agent: tokens by source, and charts of its CPU and memory.

use gpui::{FontWeight, Hsla, Pixels, div, prelude::*, px, relative};

use super::{Look, MARGIN};
use crate::format::{self, UNKNOWN};
use crate::gui::chart::chart;
use crate::gui::history::{MAX_SAMPLES, Sample};
use crate::gui::state::WindowState;
use crate::monitor::Row;
use crate::sessions::{MatchKind, TokenTotals};
use crate::table;
use crate::table::layout::{shorten_end, shorten_start};

const HEIGHT_FOR_CHARTS: Pixels = px(540.0);
const HEIGHT_FOR_TOKENS: Pixels = px(400.0);
const CHART_HEIGHT: Pixels = px(96.0);
const SMALLEST_CHART_WIDTH: Pixels = px(260.0);
/// The table keeps at least the other part of a small window.
const LARGEST_SHARE: f32 = 0.55;
/// A young history starts at the right edge instead of being stretched.
const FEWEST_SAMPLES_ACROSS: usize = 30;
const FULL_CORE: f32 = 100.0;
/// Free room above the highest memory value.
const MEMORY_HEADROOM: f32 = 1.1;

/// How much of the details leaves enough room for the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailLevel {
    Everything,
    TokensOnly,
    Nothing,
}

impl DetailLevel {
    pub fn for_window_height(height: Pixels) -> Self {
        if height >= HEIGHT_FOR_CHARTS {
            Self::Everything
        } else if height >= HEIGHT_FOR_TOKENS {
            Self::TokensOnly
        } else {
            Self::Nothing
        }
    }
}

pub fn render(state: &WindowState, look: &Look) -> Option<impl IntoElement + use<>> {
    let row = state.selected_row().filter(|_| look.details != DetailLevel::Nothing)?;
    let samples = state.selected_history();
    let theme = look.theme;
    let details = div()
        .id("details")
        .flex_none()
        .max_h(relative(LARGEST_SHARE))
        .overflow_y_scroll()
        .p(MARGIN)
        .flex()
        .flex_col()
        .gap_2()
        .bg(theme.panel)
        .border_t_1()
        .border_color(theme.border)
        .child(title(row, look))
        .when(look.details == DetailLevel::Everything, |details| details.child(charts(&samples, state, look)))
        .child(tokens(row, look));
    Some(details)
}

fn title(row: &Row, look: &Look) -> impl IntoElement + use<> {
    let name = format!("{} {}", table::tool_name(row.agent.tool), row.agent.pid);
    let folder =
        row.agent.folder.as_deref().map(|path| format::folder(path, std::env::home_dir().as_deref()));
    let remaining = look.characters().saturating_sub(name.len() + 2);
    let session = match row.session.as_ref().map(|session| session.matched_by) {
        Some(MatchKind::Exact) => "Session named by Claude Code itself",
        Some(MatchKind::Folder) => "Session guessed by its folder, it may be another one",
        None => "No certain session, so tokens are unknown",
    };
    div()
        .whitespace_nowrap()
        .child(
            div()
                .flex()
                .gap(look.character_width * 2.0)
                .child(div().font_weight(FontWeight::BOLD).child(name))
                .child(shorten_start(&table::or_unknown(folder), remaining)),
        )
        .child(div().text_color(look.theme.quiet_text).child(shorten_end(session, look.characters())))
}

fn charts(samples: &[Sample], state: &WindowState, look: &Look) -> impl IntoElement + use<> {
    let cpu: Vec<f32> = samples.iter().map(|sample| sample.cpu_percent).collect();
    let memory: Vec<f32> = samples.iter().map(|sample| sample.memory_bytes as f32).collect();
    let latest = samples.last();
    let cpu_text = latest.map(|sample| format!("CPU {:.1}%", sample.cpu_percent));
    let memory_text = latest.map(|sample| format!("Memory {}", format::bytes(sample.memory_bytes)));
    let cpu_top = (highest(&cpu) / FULL_CORE).ceil().max(1.0) * FULL_CORE;
    let memory_top = highest(&memory) * MEMORY_HEADROOM;
    let span = format::duration(state.interval * samples.len().saturating_sub(1) as u32);
    let theme = look.theme;
    div()
        .flex()
        .flex_wrap()
        .gap_4()
        .child(titled_chart(cpu_text, format!("{cpu_top:.0}%, {span}"), cpu, cpu_top, theme.accent, look))
        .child(titled_chart(
            memory_text,
            format!("{}, {span}", format::bytes(memory_top as u64)),
            memory,
            memory_top,
            theme.memory,
            look,
        ))
}

fn highest(values: &[f32]) -> f32 {
    values.iter().copied().fold(0.0, f32::max)
}

fn titled_chart(
    title: Option<String>,
    scale: String,
    values: Vec<f32>,
    top: f32,
    color: Hsla,
    look: &Look,
) -> impl IntoElement + use<> {
    let across = values.len().clamp(FEWEST_SAMPLES_ACROSS, MAX_SAMPLES);
    let title = div()
        .flex()
        .justify_between()
        .whitespace_nowrap()
        .child(div().text_color(color).child(title.unwrap_or_default()))
        .child(div().text_color(look.theme.quiet_text).child(scale));
    div()
        .flex_1()
        .min_w(SMALLEST_CHART_WIDTH)
        .child(title)
        .child(div().h(CHART_HEIGHT).w_full().child(chart(values, top, across, color, look.theme.border)))
}

const TOKEN_COLUMN_WIDTH: usize = 10;

fn tokens(row: &Row, look: &Look) -> impl IntoElement + use<> {
    let known = row.session.as_ref().and_then(|session| session.tokens);
    let subagents = row.subagent_tokens();
    div()
        .whitespace_nowrap()
        .child(
            token_line("TOKENS", ["INPUT", "CACHED", "OUTPUT"].map(str::to_owned), look)
                .text_color(look.theme.quiet_text),
        )
        .child(token_line("Main", counts(known.map(|tokens| tokens.main), row), look))
        .child(token_line("Subagents", counts(subagents, row), look))
        .child(
            token_line("Total", counts(known.map(|tokens| tokens.total()), row), look)
                .font_weight(FontWeight::BOLD),
        )
}

fn counts(tokens: Option<TokenTotals>, row: &Row) -> [String; 3] {
    let Some(tokens) = tokens else { return [UNKNOWN; 3].map(str::to_owned) };
    let mark = if row.is_guessed() { table::GUESS_MARK.to_string() } else { String::new() };
    [tokens.input, tokens.cached, tokens.output].map(|count| format!("{}{mark}", format::token_count(count)))
}

fn token_line(name: &'static str, texts: [String; 3], look: &Look) -> gpui::Div {
    let width = look.character_width * TOKEN_COLUMN_WIDTH as f32;
    div()
        .flex()
        .child(div().flex_none().w(width).child(name))
        .children(texts.map(|text| div().flex_none().w(width).text_right().child(text)))
}
