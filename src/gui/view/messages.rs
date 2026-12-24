//! What the window says when there is nothing to list, or when something went wrong.

use gpui::{Context, Div, Hsla, IntoElement, Stateful, div, prelude::*, px};

use super::widgets::{self, ButtonState};
use super::{Look, MARGIN, MonitorView};
use crate::gui::Quit;
use crate::gui::icons::Icon;

const STOPPED: &str = "Monitoring stopped unexpectedly";

pub fn loading(look: &Look) -> impl IntoElement {
    let text = "The first look at large session files can take a moment.";
    message(Icon::Loader, look.theme.accent, "Reading processes and sessions", text, look)
}

pub fn no_agents(look: &Look) -> impl IntoElement {
    let text = "Start Claude Code or Codex in a terminal. It appears here by itself.";
    message(Icon::Bot, look.theme.secondary_text, "No agents are running", text, look)
}

pub fn no_match(look: &Look, cx: &mut Context<MonitorView>) -> impl IntoElement {
    let text = "Search looks at the program, the folder and the process ID.";
    let clear = widgets::button("clear", Icon::X, Some("Clear search".into()), ButtonState::Normal, look)
        .on_click(cx.listener(|view, _, window, cx| view.clear_search(window, cx)));
    message(Icon::SearchX, look.theme.secondary_text, "No agent matches the search", text, look).child(clear)
}

pub fn failed(look: &Look) -> impl IntoElement {
    message(Icon::CircleX, look.theme.error, STOPPED, "Close the program and start it again.", look)
        .child(quit_button(look))
}

pub fn stopped_banner(look: &Look) -> impl IntoElement {
    let theme = look.theme;
    widgets::card(look)
        .flex_none()
        .border_color(theme.error)
        .px(MARGIN)
        .py_2()
        .flex()
        .items_center()
        .gap_3()
        .child(widgets::icon(Icon::CircleX, theme.error))
        .child(div().flex_1().truncate().child(format!("{STOPPED}. These values are old.")))
        .child(quit_button(look))
}

fn quit_button(look: &Look) -> Stateful<Div> {
    widgets::button("quit", Icon::X, Some("Quit".into()), ButtonState::Normal, look)
        .on_click(|_, window, cx| window.dispatch_action(Box::new(Quit), cx))
}

fn message(icon: Icon, color: Hsla, title: &'static str, text: &'static str, look: &Look) -> Div {
    div()
        .size_full()
        .p(MARGIN)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .text_center()
        .child(icon.draw(px(32.0), color))
        .child(widgets::section_title(title))
        .child(div().max_w(px(440.0)).text_color(look.theme.secondary_text).child(text))
}
