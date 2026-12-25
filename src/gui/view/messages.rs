//! What the window says when there is nothing to list, or when something went wrong.

use gpui::{AnyElement, Context, Div, Hsla, Pixels, Stateful, div, prelude::*, px};

use super::widgets::{Button, ButtonKind, ICON_SIZE, ROW_HEIGHT, Tip, empty_state, small};
use super::{Look, MonitorView};
use crate::alerts::Alert;
use crate::gui::Quit;
use crate::gui::icons::{Icon, spinner};
use crate::gui::theme::Theme;

const STATE_ICON_SIZE: Pixels = px(24.);
const STOPPED: &str = "Monitoring stopped unexpectedly";

pub fn loading(look: &Look) -> Div {
    let text = "The first look at large session files can take a moment.";
    let icon = spinner(STATE_ICON_SIZE, look.theme.accent);
    empty_state(icon, "Reading processes and sessions", text, Vec::new(), &look.theme)
}

pub fn no_agents(look: &Look) -> Div {
    let text = "Start Claude Code or Codex in a terminal and it appears here by itself, with its state, \
         memory, CPU and tokens. belfry-agents only reads. It never shows message text and never stops a \
         session.";
    let icon = Icon::List.draw(STATE_ICON_SIZE, look.theme.muted);
    empty_state(icon, "No agents are running", text, Vec::new(), &look.theme)
}

pub fn no_match(look: &Look, cx: &mut Context<MonitorView>) -> Div {
    let text = "The state, the program, the folder and the search all have to match.";
    let clear = Button {
        id: "clear",
        kind: ButtonKind::Primary,
        icon: Icon::X,
        label: Some("Show all agents"),
        tip: Tip::new("Show all agents").with_shortcut("Esc".to_owned()),
    };
    let clear = clear.draw(&look.theme, cx.listener(|view, _, window, cx| view.clear_filters(window, cx)));
    let icon = Icon::SearchX.draw(STATE_ICON_SIZE, look.theme.muted);
    empty_state(icon, "No agent matches the filter", text, vec![clear.into_any_element()], &look.theme)
}

pub fn failed(look: &Look) -> Div {
    let icon = Icon::CircleX.draw(STATE_ICON_SIZE, look.theme.error);
    let text = "Close the program and start it again.";
    empty_state(icon, STOPPED, text, vec![quit_button(&look.theme)], &look.theme)
}

pub fn alerts(alerts: &[Alert], look: &Look) -> impl IntoElement + use<> {
    let theme = &look.theme;
    let texts: Vec<&str> = alerts.iter().map(|alert| alert.text.as_str()).collect();
    let more = alerts.len().saturating_sub(1);
    let first = texts.first().map(|text| (*text).to_owned()).unwrap_or_default();
    notice("alerts", Icon::TriangleAlert, theme.warning, first, theme)
        .tooltip(Tip::new(texts.join("\n")).show(theme))
        .when(more > 0, |line| line.child(small(format!("and {more} more"), theme).flex_none()))
}

pub fn settings_problem(problem: &str, look: &Look) -> impl IntoElement + use<> {
    let theme = &look.theme;
    let text = format!("The settings are not used. {problem}");
    notice("settings-problem", Icon::CircleX, theme.error, text.clone(), theme)
        .tooltip(Tip::new(text).show(theme))
}

pub fn stopped(look: &Look) -> impl IntoElement + use<> {
    let theme = &look.theme;
    let text = format!("{STOPPED}. These values are old.");
    notice("stopped", Icon::CircleX, theme.error, text, theme).child(quit_button(theme))
}

/// A line above the list.
fn notice(id: &'static str, icon: Icon, color: Hsla, text: String, theme: &Theme) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .min_h(ROW_HEIGHT)
        .px(px(12.))
        .flex()
        .items_center()
        .gap(px(8.))
        .border_b_1()
        .border_color(theme.border)
        .child(icon.draw(ICON_SIZE, color))
        .child(div().min_w_0().truncate().text_color(color).child(text))
}

fn quit_button(theme: &Theme) -> AnyElement {
    let quit = Button {
        id: "quit",
        kind: ButtonKind::Quiet,
        icon: Icon::X,
        label: Some("Quit"),
        tip: Tip::new("Close the program"),
    };
    quit.draw(theme, |_, window, cx| window.dispatch_action(Box::new(Quit), cx)).into_any_element()
}
