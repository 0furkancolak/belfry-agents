//! One sentence about all agents in large letters, and a few readouts.

use gpui::{AnyElement, Context, Div, FontWeight, SharedString, div, prelude::*, px};

use super::widgets::{self, Explained, secondary};
use super::{Look, MonitorView, SECTION_SIZE, TITLE_LINE_HEIGHT, TITLE_SIZE};
use crate::cost;
use crate::format;
use crate::gui::icons::Icon;
use crate::gui::layout::HeaderStyle;
use crate::gui::state::WindowState;
use crate::gui::totals::Totals;
use crate::monitor::Snapshot;
use crate::status::Status;
use crate::table;

const PERCENT: f32 = 100.0;
const MEMORY_WIDTH: f32 = 116.0;

/// Room for the longest usual value. A longer number must not push the status into a second line,
/// because that would move all lanes.
const CPU_WIDTH: f32 = 48.0;
const TOKENS_WIDTH: f32 = 60.0;
const COST_WIDTH: f32 = 86.0;

pub fn render(
    state: &WindowState,
    snapshot: &Snapshot,
    look: &Look,
    cx: &mut Context<MonitorView>,
) -> impl IntoElement + use<> {
    let header = div().flex_none().flex();
    let sentence = sentence(state, look, cx);
    match look.layout.header {
        HeaderStyle::StatusOnly => header.child(sentence),
        HeaderStyle::Full => header
            .items_center()
            .justify_between()
            .gap_4()
            .child(sentence)
            .child(readouts(state, snapshot, look).flex_none()),
        HeaderStyle::Stacked => {
            header.flex_col().gap_3().child(sentence).child(readouts(state, snapshot, look).flex_wrap())
        }
    }
}

/// Every part is also a filter for the lanes.
fn sentence(state: &WindowState, look: &Look, cx: &mut Context<MonitorView>) -> Div {
    let is_small = look.layout.header == HeaderStyle::StatusOnly;
    let sentence = div()
        .min_w(px(0.0))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_1()
        .text_size(if is_small { SECTION_SIZE } else { TITLE_SIZE })
        .line_height(if is_small { super::LINE_HEIGHT } else { TITLE_LINE_HEIGHT })
        .font_weight(FontWeight::SEMIBOLD);
    let has_agents = state.snapshot().is_some_and(|snapshot| !snapshot.rows.is_empty());
    if !has_agents {
        return sentence.child("Nothing is running");
    }
    let shown = |status: &Status| state.count(*status) > 0 || state.filter().status == Some(*status);
    let parts = [Status::Working, Status::Waiting, Status::Idle, Status::Unknown];
    sentence.children(parts.into_iter().filter(shown).map(|status| part(status, state, look, cx)))
}

fn part(status: Status, state: &WindowState, look: &Look, cx: &mut Context<MonitorView>) -> AnyElement {
    let theme = look.theme;
    let is_chosen = state.filter().status == Some(status);
    // The agents at rest are in the sentence, but they are not the news.
    let is_quiet = matches!(status, Status::Idle | Status::Unknown);
    let is_small = is_quiet || look.layout.header == HeaderStyle::StatusOnly;
    let icon_size = if is_small { px(16.0) } else { px(20.0) };
    div()
        .id(status.name())
        .tab_index(0)
        .flex()
        .items_center()
        .gap_2()
        .px_2()
        .when(is_small, |part| part.text_size(SECTION_SIZE))
        .rounded(px(8.0))
        .border_1()
        .border_color(gpui::transparent_black())
        .cursor_pointer()
        .text_color(widgets::status_color(status, theme))
        .hover(|part| part.bg(theme.hovered()))
        .active(|part| part.bg(theme.pressed()))
        .focus_visible(|part| part.border_color(theme.accent))
        .when(is_chosen, |part| part.bg(theme.selected()).border_color(theme.accent))
        .explained(explanation(status), look)
        .on_click(cx.listener(move |view, _, _, cx| view.change(|state| state.toggle_status(status), cx)))
        .child(widgets::status_icon(status, icon_size, theme))
        .child(words(status, state.count(status)))
        .into_any_element()
}

fn words(status: Status, count: usize) -> SharedString {
    match status {
        Status::Working => format!("{count} working"),
        Status::Waiting => format!("{count} may be waiting for you"),
        Status::Idle => format!("{count} idle"),
        Status::Unknown => format!("{count} unknown"),
    }
    .into()
}

fn explanation(status: Status) -> &'static str {
    match status {
        Status::Working => {
            "A guess: lines were written in the last minute, or the CPU is busy. Click to filter."
        }
        Status::Waiting => {
            "A guess: the last answer is finished, or nothing happens. It may also ask for a permission. \
             Click to filter."
        }
        Status::Idle => "Nothing was written for 15 minutes. Click to filter.",
        Status::Unknown => "No session was found for certain, so nothing is known. Click to filter.",
    }
}

fn readouts(state: &WindowState, snapshot: &Snapshot, look: &Look) -> Div {
    let totals = Totals::of(&snapshot.rows, snapshot.taken_at);
    let rate = format::token_count(totals.new_tokens_per_minute.round() as u64);
    let cost = cost::estimate(&totals.models, &state.settings).map(|cost| cost.text(&state.settings));
    let mark = if totals.has_guess { table::GUESS_MARK.to_string() } else { String::new() };
    let tokens = totals.tokens.map(|tokens| format!("{}{mark}", format::token_count(tokens)));
    let programs = format!("{} Claude Code, {} Codex", totals.claude_agents, totals.codex_agents);
    let known =
        format!("All tokens of {} of {} agents. {programs}.", totals.agents_with_tokens, totals.agents());
    div()
        .flex()
        .gap_x_4()
        .gap_y_2()
        .child(memory(state, snapshot, look))
        .child(
            readout("cpu", "CPU", format!("{:.0}%", totals.cpu_percent), "100% is one core.", look)
                .min_w(px(CPU_WIDTH)),
        )
        .child(readout("rate", "Tokens/min", rate, RATE_EXPLANATION, look).min_w(px(TOKENS_WIDTH)))
        .child(readout("tokens", "Tokens", table::or_unknown(tokens), known, look).min_w(px(TOKENS_WIDTH)))
        .children(
            cost.map(|cost| {
                readout("cost", "Cost, about", cost, COST_EXPLANATION, look).min_w(px(COST_WIDTH))
            }),
        )
}

const RATE_EXPLANATION: &str = "New input and output over the last 5 minutes. Cached input is not counted.";
pub const COST_EXPLANATION: &str =
    "With the prices from the settings file. A plus sign means that a model has no price there.";

fn readout(
    id: &'static str,
    name: &'static str,
    value: String,
    explanation: impl Into<SharedString>,
    look: &Look,
) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .flex()
        .flex_col()
        .explained(explanation, look)
        .child(secondary(name, look))
        .child(div().text_size(px(16.0)).font_weight(FontWeight::SEMIBOLD).child(value))
}

/// The mark on the bar is the threshold of the warning.
fn memory(state: &WindowState, snapshot: &Snapshot, look: &Look) -> impl IntoElement + use<> {
    let theme = look.theme;
    let share = snapshot.agent_memory_bytes as f32 / snapshot.physical_memory_bytes.max(1) as f32;
    let is_warning = state.is_warning();
    let color = if is_warning { theme.waiting } else { theme.accent };
    let threshold = state.warn_percent as f32 / PERCENT;
    let used = format::bytes(snapshot.agent_memory_bytes);
    let explanation = format!(
        "{used} of {}, the warning starts at {}%",
        format::bytes(snapshot.physical_memory_bytes),
        state.warn_percent
    );
    let mark = div()
        .absolute()
        .top(px(-2.0))
        .left(gpui::relative(threshold.min(1.0)))
        .w(px(2.0))
        .h(px(8.0))
        .bg(theme.secondary_text);
    div()
        .id("memory")
        .flex_none()
        .w(px(MEMORY_WIDTH))
        .flex()
        .flex_col()
        .explained(explanation, look)
        .child(secondary("Memory", look))
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .text_size(px(16.0))
                .font_weight(FontWeight::SEMIBOLD)
                .when(is_warning, |value| {
                    value.text_color(color).child(widgets::icon(Icon::TriangleAlert, color))
                })
                .child(used)
                .child(secondary(format!("{:.0}%", share * PERCENT), look).font_weight(FontWeight::NORMAL)),
        )
        .child(widgets::bar(share, color, look).child(mark))
}
