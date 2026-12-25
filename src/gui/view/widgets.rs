//! Buttons, tooltips and other parts that look the same everywhere in the window.

use gpui::{
    AnyElement, AnyView, App, ClickEvent, Context, Div, FontWeight, Hsla, Pixels, Role, SharedString,
    Stateful, Window, div, prelude::*, px, relative,
};

use crate::gui::icons::Icon;
use crate::gui::theme::Theme;

pub const TITLE_SIZE: Pixels = px(15.);
pub const BODY_SIZE: Pixels = px(13.);
pub const SMALL_SIZE: Pixels = px(12.);
pub const ICON_SIZE: Pixels = px(16.);
/// Bars with buttons.
pub const BAR_HEIGHT: Pixels = px(40.);
/// Rows of lists and menus, and bars with text only.
pub const ROW_HEIGHT: Pixels = px(28.);
const RADIUS: Pixels = px(4.);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    /// The main action of an empty view.
    Primary,
    Quiet,
    /// Stands for what is shown already.
    Chosen,
}

/// A button with an icon. The label can be left out where space is short.
pub struct Button {
    pub id: &'static str,
    pub kind: ButtonKind,
    pub icon: Icon,
    pub label: Option<&'static str>,
    pub tip: Tip,
}

struct ButtonColors {
    background: Hsla,
    hover: Hsla,
    text: Hsla,
}

impl ButtonColors {
    fn new(kind: ButtonKind, theme: &Theme) -> Self {
        let quiet = Self { background: gpui::transparent_black(), hover: theme.hover, text: theme.text };
        match kind {
            ButtonKind::Primary => Self {
                background: theme.accent,
                hover: theme.accent.blend(theme.text.opacity(0.15)),
                text: theme.accent_text,
            },
            ButtonKind::Quiet => quiet,
            ButtonKind::Chosen => Self { background: theme.hover, text: theme.accent, ..quiet },
        }
    }
}

impl Button {
    pub fn draw(
        self,
        theme: &Theme,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        let colors = ButtonColors::new(self.kind, theme);
        let hover = colors.hover;
        // A frame in the colour of the button itself would not be visible.
        let focus = if self.kind == ButtonKind::Primary { theme.text } else { theme.accent };
        let name = self.label.map_or_else(|| self.tip.text.clone(), SharedString::from);
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(name)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .h(ROW_HEIGHT)
            .min_w(ROW_HEIGHT)
            .when(self.label.is_some(), |button| button.px(px(8.)))
            .rounded(RADIUS)
            .border_1()
            .border_color(gpui::transparent_black())
            .bg(colors.background)
            .text_color(colors.text)
            .child(self.icon.draw(ICON_SIZE, colors.text))
            .children(self.label)
            .tooltip(self.tip.show(theme))
            .tab_index(0)
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .focus_visible(move |style| style.border_color(focus))
            .on_click(on_click)
    }
}

/// The text of a tooltip and the keys that do the same as a click.
#[derive(Clone)]
pub struct Tip {
    text: SharedString,
    shortcut: Option<SharedString>,
}

struct TipView {
    tip: Tip,
    theme: Theme,
}

impl Tip {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into(), shortcut: None }
    }

    pub fn with_shortcut(self, shortcut: String) -> Self {
        Self { shortcut: Some(shortcut.into()), ..self }
    }

    pub fn show(self, theme: &Theme) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        let theme = *theme;
        move |_, cx| cx.new(|_| TipView { tip: self.clone(), theme }).into()
    }
}

impl Render for TipView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        popover(theme)
            .max_w(px(420.))
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(8.))
            .py(px(4.))
            .font_family(theme.fonts.text)
            .text_size(SMALL_SIZE)
            .text_color(theme.text)
            .child(div().min_w_0().child(self.tip.text.clone()))
            .children(self.tip.shortcut.clone().map(|keys| key_label(keys, theme)))
    }
}

/// The frame of tooltips and menus, the only parts that float.
pub fn popover(theme: &Theme) -> Div {
    div().rounded(RADIUS).border_1().border_color(theme.border).bg(theme.panel).shadow_md()
}

/// The keys of a command.
pub fn key_label(keys: SharedString, theme: &Theme) -> Div {
    div().flex_none().text_size(SMALL_SIZE).text_color(theme.muted).child(keys)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Chosen,
    Other,
}

impl Choice {
    pub fn when(is_chosen: bool) -> Self {
        if is_chosen { Self::Chosen } else { Self::Other }
    }
}

/// One of several choices beside each other.
pub fn choice(
    id: &'static str,
    label: impl Into<SharedString>,
    state: Choice,
    theme: &Theme,
) -> Stateful<Div> {
    let label = label.into();
    let is_chosen = state == Choice::Chosen;
    let (hover, focus) = (theme.hover, theme.accent);
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label.clone())
        .aria_selected(is_chosen)
        .tab_index(0)
        .flex()
        .flex_none()
        .items_center()
        .h(px(24.))
        .px(px(8.))
        .rounded(RADIUS)
        .border_1()
        .border_color(gpui::transparent_black())
        .cursor_pointer()
        .focus_visible(move |style| style.border_color(focus))
        .child(label)
        .map(|choice| {
            if is_chosen {
                choice.bg(theme.hover).font_weight(FontWeight::SEMIBOLD)
            } else {
                choice.text_color(theme.muted).hover(move |style| style.bg(hover))
            }
        })
}

/// Shows which colour stands for something.
pub fn swatch(color: Hsla) -> Div {
    div().size(px(8.)).flex_none().bg(color)
}

pub fn title(text: impl Into<SharedString>) -> Div {
    div().text_size(TITLE_SIZE).font_weight(FontWeight::SEMIBOLD).truncate().child(text.into())
}

/// Fills an area that has nothing else to show: what happened, why, and what can be done.
pub fn empty_state(
    icon: impl IntoElement,
    heading: impl Into<SharedString>,
    text: impl Into<SharedString>,
    actions: Vec<AnyElement>,
    theme: &Theme,
) -> Div {
    div()
        .size_full()
        .px(px(16.))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .child(icon)
        .child(title(heading).flex_none().max_w_full())
        .child(div().flex_none().max_w(px(420.)).text_center().text_color(theme.muted).child(text.into()))
        .child(div().flex().flex_wrap().justify_center().gap(px(8.)).pt(px(8.)).children(actions))
}

pub fn small(text: impl Into<SharedString>, theme: &Theme) -> Div {
    div().text_size(SMALL_SIZE).text_color(theme.muted).truncate().child(text.into())
}

/// A name with its value below.
pub fn fact(name: &'static str, value: impl IntoElement, theme: &Theme) -> Div {
    div().flex().flex_col().gap(px(2.)).min_w_0().child(small(name, theme)).child(value)
}

/// A share from 0 to 1.
pub fn bar(share: f32, color: Hsla, theme: &Theme) -> Div {
    div()
        .relative()
        .h(px(4.))
        .bg(theme.border)
        .child(div().h_full().w(relative(share.clamp(0., 1.))).bg(color))
}

/// A path keeps its end when it is shortened, because that part tells folders apart.
pub fn path(text: String, theme: &Theme) -> Div {
    div()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis_start()
        .font_family(theme.fonts.monospace)
        .text_size(SMALL_SIZE)
        .text_color(theme.muted)
        .child(text)
}
