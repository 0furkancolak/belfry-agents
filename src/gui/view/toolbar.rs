//! Name, search field and buttons at the top.

use gpui::{Context, FontWeight, SharedString, Window, div, prelude::*, px};

use super::widgets::{self, ButtonState, Explained};
use super::{Look, MARGIN, MonitorView, TITLE_LINE_HEIGHT, TITLE_SIZE, search_field};
use crate::gui::APPLICATION_NAME;
use crate::gui::icons::Icon;
use crate::gui::layout::ToolbarStyle;
use crate::gui::state::{Grouping, ThemeChoice, WindowState};

pub fn render(
    view: &MonitorView,
    look: &Look,
    window: &Window,
    cx: &mut Context<MonitorView>,
) -> impl IntoElement + use<> {
    let theme = look.theme;
    let has_name = look.layout.toolbar != ToolbarStyle::IconsOnly;
    let name = div()
        .text_size(TITLE_SIZE)
        .line_height(TITLE_LINE_HEIGHT)
        .font_weight(FontWeight::SEMIBOLD)
        .truncate()
        .child(APPLICATION_NAME);
    div()
        .flex_none()
        .h(px(56.0))
        .px(MARGIN)
        .flex()
        .items_center()
        .gap_2()
        .bg(theme.surface)
        .border_b_1()
        .border_color(theme.border)
        .child(Icon::Activity.draw(px(20.0), theme.accent))
        .when(has_name, |toolbar| toolbar.child(name))
        .child(div().flex_1().min_w(px(0.0)))
        .child(search_field::render(view, look, window, cx))
        .child(grouping_button(&view.state, look, cx))
        .child(theme_button(&view.state, look, cx))
}

fn grouping_button(
    state: &WindowState,
    look: &Look,
    cx: &mut Context<MonitorView>,
) -> impl IntoElement + use<> {
    let button_state = match state.grouping() {
        Grouping::None => ButtonState::Normal,
        Grouping::ByFolder => ButtonState::On,
    };
    widgets::button("grouping", Icon::FolderTree, label("Group by folder", look), button_state, look)
        .when(has_labels(look), |button| button.child(widgets::key_hint("G", look)))
        .explained("Group by folder (G)", look)
        .on_click(cx.listener(|view, _, _, cx| view.change(WindowState::toggle_grouping, cx)))
}

fn theme_button(state: &WindowState, look: &Look, cx: &mut Context<MonitorView>) -> impl IntoElement + use<> {
    let (icon, name) = match state.theme {
        ThemeChoice::Automatic => (Icon::Monitor, "System"),
        ThemeChoice::Light => (Icon::Sun, "Light"),
        ThemeChoice::Dark => (Icon::Moon, "Dark"),
    };
    widgets::button("theme", icon, label(name, look), ButtonState::Normal, look)
        .when(has_labels(look), |button| button.child(widgets::key_hint("T", look)))
        .explained(format!("Theme: {name} (T)"), look)
        .on_click(cx.listener(|view, _, _, cx| view.change(|state| state.theme = state.theme.next(), cx)))
}

fn has_labels(look: &Look) -> bool {
    look.layout.toolbar == ToolbarStyle::Full
}

fn label(text: &'static str, look: &Look) -> Option<SharedString> {
    has_labels(look).then(|| text.into())
}
