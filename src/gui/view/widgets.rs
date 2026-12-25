//! Small parts used all over the window.

use gpui::{
    AnyView, App, Div, FontWeight, Hsla, Pixels, SharedString, Stateful, Window, div, prelude::*, px,
    relative,
};

use super::{BODY_SIZE, LINE_HEIGHT, Look, SECTION_SIZE, SMALL_SIZE};
use crate::gui::icons::Icon;
use crate::gui::theme::Theme;
use crate::status::Status;

const BADGE_OPACITY: f32 = 0.12;

pub fn card(look: &Look) -> Div {
    div()
        .bg(look.theme.surface)
        .border_1()
        .border_color(look.theme.border)
        .rounded(px(10.0))
        .overflow_hidden()
}

pub fn section_title(text: impl Into<SharedString>) -> Div {
    div().text_size(SECTION_SIZE).font_weight(FontWeight::SEMIBOLD).truncate().child(text.into())
}

pub fn secondary(text: impl Into<SharedString>, look: &Look) -> Div {
    div().text_size(SMALL_SIZE).text_color(look.theme.secondary_text).truncate().child(text.into())
}

pub fn icon(icon: Icon, color: Hsla) -> gpui::Svg {
    icon.draw(px(16.0), color)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonState {
    Normal,
    /// The option behind the button is switched on.
    On,
}

/// A bordered button. The label is left out where there is no room, the tooltip always has it.
pub fn button(
    id: &'static str,
    picture: Icon,
    label: Option<SharedString>,
    state: ButtonState,
    look: &Look,
) -> Stateful<Div> {
    let theme = look.theme;
    let is_on = state == ButtonState::On;
    let color = if is_on { theme.accent } else { theme.text };
    div()
        .id(id)
        .tab_index(0)
        .flex_none()
        .h(px(32.0))
        .px(px(8.0))
        .flex()
        .items_center()
        .gap_2()
        .rounded(px(6.0))
        .border_1()
        .border_color(if is_on { theme.accent } else { theme.border })
        .bg(if is_on { theme.selected() } else { theme.surface })
        .text_color(color)
        .cursor_pointer()
        .whitespace_nowrap()
        .hover(|style| style.bg(theme.hovered()))
        .active(|style| style.bg(theme.pressed()))
        .focus_visible(|style| style.border_color(theme.accent))
        .child(icon(picture, color))
        .children(label)
}

/// Status colours alone would not be readable for everybody, so there is always an icon and a word too.
pub fn status_color(status: Status, theme: Theme) -> Hsla {
    match status {
        Status::Working => theme.working,
        Status::Waiting => theme.waiting,
        Status::Idle | Status::Unknown => theme.idle,
    }
}

pub fn status_icon(status: Status, size: Pixels, theme: Theme) -> gpui::Svg {
    let color = status_color(status, theme);
    match status {
        Status::Working => Icon::Activity.draw_pulsing(size, color),
        Status::Waiting => Icon::Hourglass.draw(size, color),
        Status::Idle => Icon::Pause.draw(size, color),
        Status::Unknown => Icon::CircleQuestion.draw(size, color),
    }
}

/// The key that does the same as the control next to it.
pub fn key_hint(key: &'static str, look: &Look) -> Div {
    div()
        .flex_none()
        .px(px(5.0))
        .rounded(px(4.0))
        .border_1()
        .border_color(look.theme.border)
        .bg(look.theme.background)
        .text_size(px(11.0))
        .line_height(px(16.0))
        .text_color(look.theme.secondary_text)
        .child(key)
}

pub fn badge(picture: Option<Icon>, text: impl Into<SharedString>, color: Hsla) -> Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap_1()
        .px_2()
        .rounded(px(6.0))
        .bg(color.opacity(BADGE_OPACITY))
        .text_color(color)
        .text_size(SMALL_SIZE)
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .children(picture.map(|picture| picture.draw(px(12.0), color)))
        .child(text.into())
}

/// A share from 0 to 1.
pub fn bar(share: f32, color: Hsla, look: &Look) -> Div {
    div()
        .relative()
        .h(px(4.0))
        .rounded_full()
        .bg(look.theme.border)
        .child(div().h_full().rounded_full().w(relative(share.clamp(0.0, 1.0))).bg(color))
}

/// A path keeps its end when it is shortened, because that part tells folders apart.
pub fn path(text: impl Into<SharedString>, look: &Look) -> Div {
    div()
        .min_w(px(0.0))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis_start()
        .font_family(look.path_font.clone())
        .text_size(SMALL_SIZE)
        .text_color(look.theme.secondary_text)
        .child(text.into())
}

/// Shows text while the pointer rests on an element.
pub trait Explained: StatefulInteractiveElement + Sized {
    fn explained(self, text: impl Into<SharedString>, look: &Look) -> Self {
        let tooltip = Tooltip { text: text.into(), theme: look.theme, font: look.interface_font.clone() };
        self.tooltip(move |_: &mut Window, cx: &mut App| -> AnyView {
            let tooltip = tooltip.clone();
            cx.new(|_| tooltip).into()
        })
    }
}

impl Explained for Stateful<Div> {}

#[derive(Clone)]
struct Tooltip {
    text: SharedString,
    theme: Theme,
    font: SharedString,
}

impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
            .max_w(px(360.0))
            .font_family(self.font.clone())
            .px_2()
            .py_1()
            .rounded(px(6.0))
            .border_1()
            .border_color(self.theme.border)
            .bg(self.theme.surface)
            .text_size(BODY_SIZE)
            .line_height(LINE_HEIGHT)
            .text_color(self.theme.text)
            .child(self.text.clone())
    }
}
