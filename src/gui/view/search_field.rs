//! The search field. Text arrives through the input method of the system.

use std::ops::Range;

use gpui::{
    Bounds, Context, ElementInputHandler, EntityInputHandler, Pixels, Point, UTF16Selection, Window, canvas,
    div, prelude::*, px,
};

use super::widgets::{self, Explained};
use super::{Look, MonitorView};
use crate::gui::icons::Icon;
use crate::gui::search::Typing;
use crate::gui::{ClearSearch, DeleteCharacter, LeaveSearch, Paste, SEARCH_CONTEXT};

const PLACEHOLDER: &str = "Search agents";

pub fn render(
    view: &MonitorView,
    look: &Look,
    window: &Window,
    cx: &mut Context<MonitorView>,
) -> impl IntoElement + use<> {
    let theme = look.theme;
    let is_focused = view.search_focus.is_focused(window);
    let is_empty = view.search.text().is_empty();
    div()
        .id("search")
        .key_context(SEARCH_CONTEXT)
        .track_focus(&view.search_focus)
        .on_action(cx.listener(|view, _: &LeaveSearch, window, cx| view.focus.focus(window, cx)))
        .on_action(cx.listener(|view, _: &ClearSearch, window, cx| view.clear_search(window, cx)))
        .on_action(cx.listener(|view, _: &DeleteCharacter, _, cx| {
            view.search.delete_last();
            view.apply_search(cx);
        }))
        .on_action(cx.listener(|view, _: &Paste, _, cx| {
            let text = cx.read_from_clipboard().and_then(|item| item.text()).unwrap_or_default();
            view.search.insert(None, &text, Typing::Finished);
            view.apply_search(cx);
        }))
        .on_click(cx.listener(|view, _, window, cx| view.search_focus.focus(window, cx)))
        .relative()
        .w(px(220.0))
        .min_w(px(96.0))
        .h(px(32.0))
        .px_2()
        .flex()
        .items_center()
        .gap_2()
        .rounded(px(6.0))
        .border_1()
        .border_color(if is_focused { theme.accent } else { theme.border })
        .bg(theme.background)
        .cursor_text()
        .child(widgets::icon(Icon::Search, theme.secondary_text))
        .child(text(view, is_focused, look))
        .child(if is_empty {
            widgets::key_hint("/", look).into_any_element()
        } else {
            clear_button(look, cx).into_any_element()
        })
        .child(input_receiver(view, cx))
}

fn text(view: &MonitorView, is_focused: bool, look: &Look) -> impl IntoElement + use<> {
    let is_empty = view.search.text().is_empty();
    let caret = || div().flex_none().w(px(1.0)).h(px(16.0)).bg(look.theme.accent);
    let typed = div()
        .min_w(px(0.0))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis_start()
        .child(view.search.text().to_owned());
    let placeholder =
        div().min_w(px(0.0)).truncate().text_color(look.theme.secondary_text).child(PLACEHOLDER);
    div()
        .flex_1()
        .min_w(px(0.0))
        .flex()
        .items_center()
        .when(!is_empty, |line| line.child(typed))
        .when(is_focused, |line| line.child(caret()))
        .when(is_empty, |line| line.child(placeholder))
}

fn clear_button(look: &Look, cx: &mut Context<MonitorView>) -> impl IntoElement + use<> {
    let theme = look.theme;
    div()
        .id("clear-search")
        .flex_none()
        .rounded(px(4.0))
        .cursor_pointer()
        .hover(|style| style.bg(theme.hovered()))
        .active(|style| style.bg(theme.pressed()))
        .explained("Clear search (Esc)", look)
        .on_click(cx.listener(|view, _, window, cx| view.clear_search(window, cx)))
        .child(widgets::icon(Icon::X, theme.secondary_text))
}

/// Registers the field with the input method while it has the focus.
fn input_receiver(view: &MonitorView, cx: &mut Context<MonitorView>) -> impl IntoElement + use<> {
    let focus = view.search_focus.clone();
    let entity = cx.entity();
    let register = move |bounds: Bounds<Pixels>, _: (), window: &mut Window, cx: &mut gpui::App| {
        window.handle_input(&focus, ElementInputHandler::new(bounds, entity), cx);
    };
    canvas(|_, _, _| (), register).absolute().size_full()
}

impl MonitorView {
    pub(super) fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search.clear();
        self.focus.focus(window, cx);
        self.apply_search(cx);
    }

    fn apply_search(&mut self, cx: &mut Context<Self>) {
        let text = self.search.text().to_owned();
        self.change(|state| state.set_filter(&text), cx);
    }
}

impl EntityInputHandler for MonitorView {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        _: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        Some(self.search.slice_utf16(&range).to_owned())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let end = self.search.length_utf16();
        Some(UTF16Selection { range: end..end, reversed: false })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.search.marked_utf16()
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {
        self.search.finish_composing();
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.search.insert(range, text, Typing::Finished);
        self.apply_search(cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.search.insert(range, text, Typing::Composing);
        self.apply_search(cx);
    }

    /// The suggestions of the input method appear at the field.
    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        field: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(field)
    }

    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.search.length_utf16())
    }
}
