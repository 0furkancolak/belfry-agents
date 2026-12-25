//! The search field. Text arrives through the input method of the system.

use std::ops::Range;
use std::rc::Rc;

use gpui::{
    Action, App, Bounds, ClipboardItem, ContentMask, Context, Div, ElementInputHandler, EntityInputHandler,
    Hsla, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point, Role, ShapedLine, SharedString,
    Stateful, TextAlign, TextRun, UTF16Selection, Window, canvas, div, fill, point, prelude::*, px, size,
};

use super::widgets::{ICON_SIZE, ROW_HEIGHT, Tip, key_label};
use super::{LINE_HEIGHT, Look, MonitorView};
use crate::gui::icons::Icon;
use crate::gui::keys::SEARCH_SHORTCUT;
use crate::gui::keys::shortcut_label;
use crate::gui::search::{Motion, Selecting, Typing};
use crate::gui::{
    CaretLeft, CaretRight, CaretToEnd, CaretToStart, ClearSearch, Copy, Cut, DeleteBackwards, DeleteForwards,
    LeaveSearch, Paste, SEARCH_CONTEXT, SelectAll, SelectLeft, SelectRight, SelectToEnd, SelectToStart,
};

const PLACEHOLDER: &str = "Search by folder or process ID";
const CARET_WIDTH: Pixels = px(1.0);
const SELECTION_OPACITY: f32 = 0.3;

pub fn render(
    view: &MonitorView,
    look: &Look,
    window: &Window,
    cx: &mut Context<MonitorView>,
) -> impl IntoElement + use<> {
    let theme = look.theme;
    let is_focused = view.search_focus.is_focused(window);
    let is_empty = view.search.text().is_empty();
    with_editing_keys(div().id("search"), cx)
        .key_context(SEARCH_CONTEXT)
        .track_focus(&view.search_focus)
        .on_action(cx.listener(|view, _: &LeaveSearch, window, cx| view.focus.focus(window, cx)))
        .on_action(cx.listener(|view, _: &ClearSearch, window, cx| view.clear_search(window, cx)))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|view, event: &MouseDownEvent, window, cx| {
                view.search_focus.focus(window, cx);
                let selecting = if event.modifiers.shift { Selecting::Extend } else { Selecting::Drop };
                view.place_caret_at(event.position, selecting, cx);
            }),
        )
        .on_mouse_move(cx.listener(|view, event: &MouseMoveEvent, _, cx| {
            if event.dragging() {
                view.place_caret_at(event.position, Selecting::Extend, cx);
            }
        }))
        .role(Role::SearchInput)
        .aria_label(PLACEHOLDER)
        .relative()
        .min_w(px(96.0))
        .w(px(272.0))
        .h(ROW_HEIGHT)
        .px(px(8.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .rounded(px(4.0))
        .border_1()
        .border_color(if is_focused { theme.accent } else { theme.border })
        .bg(theme.panel)
        .cursor_text()
        .child(Icon::Search.draw(ICON_SIZE, theme.muted))
        .child(text(view, is_focused, look))
        .child(if is_empty {
            key_label(shortcut_label(SEARCH_SHORTCUT).into(), &theme).into_any_element()
        } else {
            clear_button(look, cx).into_any_element()
        })
        .child(input_receiver(view, cx))
}

/// Every key that edits the text or moves the caret.
fn with_editing_keys(field: Stateful<Div>, cx: &mut Context<MonitorView>) -> Stateful<Div> {
    fn moving<A: Action>(
        field: Stateful<Div>,
        motion: Motion,
        selecting: Selecting,
        cx: &mut Context<MonitorView>,
    ) -> Stateful<Div> {
        field.on_action(cx.listener(move |view, _: &A, _, cx| {
            view.search.move_caret(motion, selecting);
            cx.notify();
        }))
    }
    let field = moving::<CaretLeft>(field, Motion::Left, Selecting::Drop, cx);
    let field = moving::<CaretRight>(field, Motion::Right, Selecting::Drop, cx);
    let field = moving::<CaretToStart>(field, Motion::Start, Selecting::Drop, cx);
    let field = moving::<CaretToEnd>(field, Motion::End, Selecting::Drop, cx);
    let field = moving::<SelectLeft>(field, Motion::Left, Selecting::Extend, cx);
    let field = moving::<SelectRight>(field, Motion::Right, Selecting::Extend, cx);
    let field = moving::<SelectToStart>(field, Motion::Start, Selecting::Extend, cx);
    let field = moving::<SelectToEnd>(field, Motion::End, Selecting::Extend, cx);
    field
        .on_action(cx.listener(|view, _: &SelectAll, _, cx| {
            view.search.select_all();
            cx.notify();
        }))
        .on_action(cx.listener(|view, _: &DeleteBackwards, _, cx| {
            view.search.delete(Motion::Left);
            view.apply_search(cx);
        }))
        .on_action(cx.listener(|view, _: &DeleteForwards, _, cx| {
            view.search.delete(Motion::Right);
            view.apply_search(cx);
        }))
        .on_action(cx.listener(|view, _: &Copy, _, cx| view.copy_selected_text(cx)))
        .on_action(cx.listener(|view, _: &Cut, _, cx| {
            view.copy_selected_text(cx);
            view.search.insert(None, "", Typing::Finished);
            view.apply_search(cx);
        }))
        .on_action(cx.listener(|view, _: &Paste, _, cx| {
            if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                view.search.insert(None, &text, Typing::Finished);
                view.apply_search(cx);
            }
        }))
}

/// The line as it was drawn, for finding the character under the pointer.
pub struct DrawnText {
    line: ShapedLine,
    /// Where the text begins on the screen. It lies left of the field when the text is longer.
    left: Pixels,
}

fn text(view: &MonitorView, is_focused: bool, look: &Look) -> impl IntoElement + use<> {
    let theme = look.theme;
    let text = SharedString::from(view.search.text().to_owned());
    let (caret, selection) = (view.search.caret(), view.search.selection());
    let drawn_text = Rc::clone(&view.drawn_search);
    let paint = move |field: Bounds<Pixels>, _: (), window: &mut Window, cx: &mut App| {
        let line = shape(text, theme.text, window);
        let hidden = (line.x_for_index(caret) + CARET_WIDTH - field.size.width).max(px(0.0));
        let left = field.left() - hidden;
        let part = |from: Pixels, width: Pixels, color| {
            fill(Bounds::new(point(left + from, field.top()), size(width, field.size.height)), color)
        };
        window.with_content_mask(Some(ContentMask { bounds: field }), |window| {
            if is_focused && !selection.is_empty() {
                let from = line.x_for_index(selection.start);
                let width = line.x_for_index(selection.end) - from;
                window.paint_quad(part(from, width, theme.accent.opacity(SELECTION_OPACITY)));
            }
            // A line that cannot be drawn is missing on screen, and there is nobody to tell.
            let _ =
                line.paint(point(left, field.top()), field.size.height, TextAlign::Left, None, window, cx);
            if is_focused {
                window.paint_quad(part(line.x_for_index(caret), CARET_WIDTH, theme.accent));
            }
        });
        *drawn_text.borrow_mut() = Some(DrawnText { line, left });
    };
    let placeholder = div().absolute().inset_0().truncate().text_color(theme.muted).child(PLACEHOLDER);
    div()
        .relative()
        .flex_1()
        .min_w(px(0.0))
        .h(LINE_HEIGHT)
        .when(view.search.text().is_empty(), |field| field.child(placeholder))
        .child(canvas(|_, _, _| (), paint).size_full())
}

fn shape(text: SharedString, color: Hsla, window: &Window) -> ShapedLine {
    let style = window.text_style();
    let run = TextRun {
        len: text.len(),
        font: style.font(),
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let font_size = style.font_size.to_pixels(window.rem_size());
    window.text_system().shape_line(text, font_size, &[run], None)
}

fn clear_button(look: &Look, cx: &mut Context<MonitorView>) -> impl IntoElement + use<> {
    let theme = look.theme;
    div()
        .id("clear-search")
        .flex_none()
        .rounded(px(4.0))
        .cursor_pointer()
        .role(Role::Button)
        .aria_label("Clear the search")
        .hover(move |style| style.bg(theme.hover))
        .tooltip(Tip::new("Clear the search").with_shortcut("Esc".to_owned()).show(&theme))
        .on_click(cx.listener(|view, _, window, cx| view.clear_search(window, cx)))
        .child(Icon::X.draw(ICON_SIZE, theme.muted))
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

    fn copy_selected_text(&self, cx: &mut Context<Self>) {
        let text = self.search.selected_text();
        if !text.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
        }
    }

    fn place_caret_at(&mut self, pointer: Point<Pixels>, selecting: Selecting, cx: &mut Context<Self>) {
        let position = self.byte_at(pointer);
        self.search.place_caret(position, selecting);
        cx.notify();
    }

    fn byte_at(&self, pointer: Point<Pixels>) -> usize {
        let drawn = self.drawn_search.borrow();
        drawn.as_ref().map_or(0, |drawn| drawn.line.closest_index_for_x(pointer.x - drawn.left))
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
        Some(UTF16Selection {
            range: self.search.selection_utf16(),
            reversed: self.search.is_caret_at_selection_start(),
        })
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
        pointer: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.search.utf16_at(self.byte_at(pointer)))
    }
}
