//! Summary of all agents.

use gpui::{Div, FontWeight, SharedString, div, prelude::*, px, relative};

use super::widgets::{self, Explained, bar, secondary};
use super::{Look, MARGIN, TITLE_LINE_HEIGHT, TITLE_SIZE};
use crate::format::{self, UNKNOWN};
use crate::gui::icons::Icon;
use crate::gui::layout::CardChoice;
use crate::gui::state::WindowState;
use crate::gui::totals::Totals;
use crate::monitor::Snapshot;
use crate::table;

const FULL_PERCENT: f32 = 100.0;
/// The memory card also holds the bar and the threshold.
const MEMORY_CARD_SHARE: f32 = 1.6;

pub fn render(state: &WindowState, snapshot: &Snapshot, look: &Look) -> impl IntoElement + use<> {
    let totals = Totals::of(&snapshot.rows);
    let cards = div().flex_none().flex().gap_3().child(memory_card(state, snapshot, look));
    if look.layout.cards == CardChoice::MemoryOnly {
        return cards;
    }
    let programs = format!("{} Claude, {} Codex", totals.claude_agents, totals.codex_agents);
    cards
        .child(number_card(Icon::Bot, "Agents", totals.agents().to_string(), programs, look))
        .child(number_card(
            Icon::Cpu,
            "CPU",
            format!("{:.1}%", totals.cpu_percent),
            "100% is one core".to_owned(),
            look,
        ))
        .child(number_card(Icon::Coins, "Tokens", token_text(&totals), token_note(&totals), look))
}

fn token_text(totals: &Totals) -> String {
    if totals.agents() == 0 {
        return format::token_count(0);
    }
    let mark = if totals.has_guess { table::GUESS_MARK.to_string() } else { String::new() };
    table::or_unknown(totals.tokens.map(|tokens| format!("{}{mark}", format::token_count(tokens))))
}

fn token_note(totals: &Totals) -> String {
    format!("from {} of {} agents", totals.agents_with_tokens, totals.agents())
}

fn number_card(
    icon: Icon,
    title: &'static str,
    value: String,
    note: String,
    look: &Look,
) -> impl IntoElement + use<> {
    let is_large = look.layout.cards == CardChoice::All;
    card(look)
        .child(title_line(icon, title, look))
        .child(large_value(value, look))
        .when(is_large, |card| card.child(secondary(note.clone(), look)))
        .id(title)
        .when(!is_large, |card| card.explained(note, look))
}

fn card(look: &Look) -> Div {
    let is_large = look.layout.cards == CardChoice::All;
    widgets::card(look)
        .flex_1()
        .min_w(px(0.0))
        .px(MARGIN)
        .py(px(if is_large { 12.0 } else { 8.0 }))
        .flex()
        .flex_col()
        .gap_1()
}

fn title_line(icon: Icon, title: &'static str, look: &Look) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(widgets::icon(icon, look.theme.secondary_text))
        .child(secondary(title, look).flex_1())
}

fn large_value(value: impl Into<SharedString>, look: &Look) -> Div {
    let value = value.into();
    let is_unknown = value == UNKNOWN;
    div()
        .text_size(TITLE_SIZE)
        .line_height(TITLE_LINE_HEIGHT)
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .when(is_unknown, |text| text.text_color(look.theme.secondary_text))
        .child(value)
}

fn memory_card(state: &WindowState, snapshot: &Snapshot, look: &Look) -> impl IntoElement + use<> {
    let physical = format::bytes(snapshot.physical_memory_bytes);
    let share = snapshot.agent_memory_bytes as f32 / snapshot.physical_memory_bytes.max(1) as f32;
    let percent = share * FULL_PERCENT;
    let explanation = format!(
        "Memory of all agents: {percent:.1}% of {physical}. The mark shows the warning threshold, {}%.",
        state.warn_percent
    );
    let title = title_line(Icon::Memory, "Memory", look);
    let value = div().flex().gap_2().child(large_value(format::bytes(snapshot.agent_memory_bytes), look));
    let bar = memory_bar(state, share, look);
    let mut card = card(look);
    card.style().flex_grow = Some(MEMORY_CARD_SHARE);
    let card = if look.layout.cards == CardChoice::All {
        let note = secondary(format!("of {physical}, {percent:.1}%"), look);
        card.child(title.child(threshold_note(state, look)))
            .child(value.items_baseline().child(note))
            .child(bar)
    } else {
        let note = if state.is_warning() {
            threshold_note(state, look).into_any_element()
        } else {
            secondary(format!("of {physical}"), look).into_any_element()
        };
        card.child(title.child(note)).child(value.items_center().child(bar.flex_1()))
    };
    card.id("memory").explained(explanation, look)
}

fn threshold_note(state: &WindowState, look: &Look) -> impl IntoElement + use<> {
    let percent = state.warn_percent;
    if state.is_warning() {
        let text = match look.layout.cards {
            CardChoice::All => format!("{percent}% reached"),
            CardChoice::Compact | CardChoice::MemoryOnly => "High".to_owned(),
        };
        return widgets::badge(Some(Icon::TriangleAlert), text, look.theme.warning).into_any_element();
    }
    secondary(format!("Warns at {percent}%"), look).into_any_element()
}

/// The mark on the bar is the warning threshold.
fn memory_bar(state: &WindowState, share: f32, look: &Look) -> Div {
    let theme = look.theme;
    let color = if state.is_warning() { theme.warning } else { theme.accent };
    let threshold = div()
        .absolute()
        .top(px(-3.0))
        .left(relative(state.warn_percent as f32 / FULL_PERCENT))
        .ml(px(-2.0))
        .w(px(2.0))
        .h(px(12.0))
        .bg(theme.text);
    div()
        .h(px(20.0))
        .flex()
        .items_center()
        .child(bar(share, color, look).w_full().h(px(6.0)).child(threshold))
}
