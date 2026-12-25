//! The sums over all agents.

use gpui::{Div, FontWeight, SharedString, Stateful, div, prelude::*, px, relative};

use super::Look;
use super::widgets::{ICON_SIZE, TITLE_SIZE, Tip, bar, fact, small};
use crate::cost;
use crate::format;
use crate::gui::icons::Icon;
use crate::gui::layout::SummaryStyle;
use crate::gui::state::WindowState;
use crate::gui::totals::Totals;
use crate::monitor::Snapshot;
use crate::table;

const PERCENT: f32 = 100.0;
const HEIGHT: f32 = 64.0;
const MEMORY_BAR_WIDTH: f32 = 96.0;
pub const COST_EXPLANATION: &str =
    "With the prices from the settings file. A plus sign means that a model has no price there.";
const RATE_EXPLANATION: &str = "New input and output over the last 5 minutes. Cached input is not counted.";

pub fn render(state: &WindowState, snapshot: &Snapshot, look: &Look) -> Div {
    let totals = Totals::of(&snapshot.rows, snapshot.taken_at);
    let is_full = look.layout.summary == SummaryStyle::Full;
    let rate = format::token_count(totals.new_tokens_per_minute.round() as u64);
    let cost = cost::estimate(&totals.models, &state.settings).map(|cost| cost.text(&state.settings));
    let cost = cost.map(|cost| value("cost", "Cost, about", cost, COST_EXPLANATION, look));
    div()
        .flex_none()
        .h(px(HEIGHT))
        .px(px(12.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .overflow_hidden()
        .border_b_1()
        .border_color(look.theme.border)
        .child(memory(state, snapshot, look))
        .child(value("cpu", "CPU", format!("{:.0}%", totals.cpu_percent), "100% is one full core.", look))
        .when(is_full, |line| {
            line.child(value("rate", "New tokens per minute", rate, RATE_EXPLANATION, look))
        })
        .child(tokens(&totals, look))
        .when(is_full, |line| line.children(cost))
}

fn tokens(totals: &Totals, look: &Look) -> Stateful<Div> {
    let mark = if totals.has_guess { table::GUESS_MARK.to_string() } else { String::new() };
    let tokens = totals.tokens.map(|tokens| format!("{}{mark}", format::token_count(tokens)));
    let explanation = format!(
        "Input, cached input and output of {} of {} agents.",
        totals.agents_with_tokens,
        totals.agents()
    );
    value("tokens", "Tokens in open sessions", table::or_unknown(tokens), explanation, look)
}

fn value(
    id: &'static str,
    name: &'static str,
    text: String,
    explanation: impl Into<SharedString>,
    look: &Look,
) -> Stateful<Div> {
    fact(name, strong(text), &look.theme).flex_none().id(id).tooltip(Tip::new(explanation).show(&look.theme))
}

fn strong(text: String) -> Div {
    div().text_size(TITLE_SIZE).font_weight(FontWeight::SEMIBOLD).whitespace_nowrap().child(text)
}

/// The line on the bar is the threshold of the warning.
fn memory(state: &WindowState, snapshot: &Snapshot, look: &Look) -> Stateful<Div> {
    let theme = &look.theme;
    let share = snapshot.agent_memory_bytes as f32 / snapshot.physical_memory_bytes.max(1) as f32;
    let is_warning = state.is_warning();
    let color = if is_warning { theme.warning } else { theme.accent };
    let threshold = (state.warn_percent as f32 / PERCENT).min(1.0);
    let mark = div().absolute().top(px(-3.)).left(relative(threshold)).w(px(1.)).h(px(10.)).bg(theme.muted);
    let explanation = format!(
        "{:.0}% of the memory of this computer. The warning starts at {}%.",
        share * PERCENT,
        state.warn_percent
    );
    let line = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .when(is_warning, |line| line.text_color(color).child(Icon::TriangleAlert.draw(ICON_SIZE, color)))
        .child(strong(format::bytes(snapshot.agent_memory_bytes)))
        .child(small(format!("of {}", format::bytes(snapshot.physical_memory_bytes)), theme))
        .when(look.layout.summary == SummaryStyle::Full, |line| {
            line.child(bar(share, color, theme).w(px(MEMORY_BAR_WIDTH)).child(mark))
        });
    fact("Memory", line, theme).flex_none().id("memory").tooltip(Tip::new(explanation).show(theme))
}
