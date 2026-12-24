//! Memory of all agents against the threshold, and the buttons.

use gpui::{ClickEvent, Context, SharedString, div, prelude::*, px, relative};

use super::{Look, MARGIN, MonitorView};
use crate::gui::state::{Grouping, ThemeChoice, WindowState};
use crate::table;
use crate::table::layout::shorten_end;

const FIRST_READING: &str = "Reading processes and session files...";
const STOPPED: &str = "Monitoring stopped unexpectedly. These values are old.";
const FULL_PERCENT: f32 = 100.0;

pub fn render(
    state: &WindowState,
    has_stopped: bool,
    look: &Look,
    cx: &mut Context<MonitorView>,
) -> impl IntoElement {
    let theme = look.theme;
    let text = match state.snapshot() {
        _ if has_stopped => STOPPED.to_owned(),
        Some(snapshot) => table::total_line(snapshot, state.warn_percent),
        None => FIRST_READING.to_owned(),
    };
    let is_alarming = has_stopped || state.is_warning();
    div()
        .flex_none()
        .p(MARGIN)
        .flex()
        .flex_col()
        .gap_2()
        .bg(theme.panel)
        .border_b_1()
        .border_color(theme.border)
        .child(
            div()
                .whitespace_nowrap()
                .when(is_alarming, |line| line.text_color(theme.warning))
                .child(shorten_end(&text, look.characters())),
        )
        .child(memory_bar(state, look))
        .child(buttons(state, look, cx))
}

/// The mark on the bar is the warning threshold.
fn memory_bar(state: &WindowState, look: &Look) -> impl IntoElement {
    let theme = look.theme;
    let used = state.snapshot().map_or(0.0, |snapshot| {
        snapshot.agent_memory_bytes as f32 / snapshot.physical_memory_bytes.max(1) as f32
    });
    let color = if state.is_warning() { theme.warning } else { theme.memory };
    let threshold = state.warn_percent as f32 / FULL_PERCENT;
    div()
        .relative()
        .w_full()
        .h(px(8.0))
        .bg(theme.border)
        .child(div().h_full().w(relative(used.min(1.0))).bg(color))
        .child(
            div()
                .absolute()
                .top_0()
                .left(relative(threshold))
                .ml(px(-2.0))
                .w(px(2.0))
                .h_full()
                .bg(theme.text),
        )
}

fn buttons(state: &WindowState, look: &Look, cx: &mut Context<MonitorView>) -> impl IntoElement {
    let theme_name = match state.theme {
        ThemeChoice::Automatic => "system",
        ThemeChoice::Light => "light",
        ThemeChoice::Dark => "dark",
    };
    let grouping = match state.grouping() {
        Grouping::None => "off",
        Grouping::ByFolder => "on",
    };
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .child(button("grouping", format!("Group by folder: {grouping} (G)"), look).on_click(
            cx.listener(|view, _: &ClickEvent, _, cx| view.change(WindowState::toggle_grouping, cx)),
        ))
        .child(button("theme", format!("Theme: {theme_name} (T)"), look).on_click(cx.listener(
            |view, _: &ClickEvent, _, cx| view.change(|state| state.theme = state.theme.next(), cx),
        )))
        .child(div().text_color(look.theme.quiet_text).child(format!("Warning at {}%", state.warn_percent)))
}

fn button(id: &'static str, label: impl Into<SharedString>, look: &Look) -> gpui::Stateful<gpui::Div> {
    let theme = look.theme;
    div()
        .id(id)
        .tab_index(0)
        .px_2()
        .border_1()
        .border_color(theme.border)
        .rounded_sm()
        .bg(theme.background)
        .cursor_pointer()
        .whitespace_nowrap()
        .hover(|style| style.bg(theme.hovered))
        .focus_visible(|style| style.border_color(theme.accent))
        .child(label.into())
}
