//! Draws the window and passes clicks and keys on to its state.

mod details;
mod header;
mod sessions;

use gpui::{Context, FocusHandle, FontWeight, Pixels, ScrollHandle, Window, div, font, prelude::*, px};

use details::DetailLevel;

use super::state::{Line, Step, WindowState};
use super::theme::Theme;
use super::{
    ChangeTheme, FocusNext, FocusPrevious, ReverseOrder, SelectNext, SelectPrevious, SortNextColumn,
    SortPreviousColumn, ToggleGrouping,
};
use crate::monitor::Snapshot;
use crate::table::Column;
use crate::table::layout::VisibleColumn;

/// The first one that is installed is used, so that columns can be measured in characters.
const FIXED_WIDTH_FONTS: [&str; 5] =
    ["Menlo", "DejaVu Sans Mono", "Liberation Mono", "Noto Sans Mono", "Ubuntu Mono"];
const FONT_SIZE: Pixels = px(13.0);
const LINE_HEIGHT: Pixels = px(22.0);
const MARGIN: Pixels = px(12.0);

pub struct MonitorView {
    state: WindowState,
    has_stopped: bool,
    font_family: String,
    focus: FocusHandle,
    table_scroll: ScrollHandle,
    /// As last drawn, for moving the sort column with the keyboard.
    visible_columns: Vec<Column>,
}

/// What every part of the window needs for drawing.
#[derive(Clone, Copy)]
struct Look {
    theme: Theme,
    character_width: Pixels,
    /// Inside the margins.
    width: Pixels,
    details: DetailLevel,
}

impl Look {
    fn characters(&self) -> usize {
        (self.width / self.character_width).max(0.0) as usize
    }
}

impl MonitorView {
    pub fn new(state: WindowState, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_appearance(window, |_, _, cx| cx.notify()).detach();
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        Self {
            state,
            has_stopped: false,
            font_family: fixed_width_font(cx.text_system().all_font_names()),
            focus,
            table_scroll: ScrollHandle::new(),
            visible_columns: Vec::new(),
        }
    }

    pub fn show(&mut self, snapshot: Snapshot, cx: &mut Context<Self>) {
        self.state.show(snapshot);
        cx.notify();
    }

    pub fn show_that_monitoring_stopped(&mut self, cx: &mut Context<Self>) {
        self.has_stopped = true;
        cx.notify();
    }

    fn change(&mut self, change: impl FnOnce(&mut WindowState), cx: &mut Context<Self>) {
        change(&mut self.state);
        self.scroll_to_selection();
        cx.notify();
    }

    fn scroll_to_selection(&self) {
        let selected = self.state.selected_index();
        let is_selected = |line: &Line| matches!(line, Line::Agent { index, .. } if Some(*index) == selected);
        if let Some(position) = self.state.lines().iter().position(is_selected) {
            self.table_scroll.scroll_to_item(position);
        }
    }

    fn move_sort_column(&mut self, step: Step, cx: &mut Context<Self>) {
        let visible = std::mem::take(&mut self.visible_columns);
        self.change(|state| state.move_sort_column(&visible, step), cx);
        self.visible_columns = visible;
    }

    fn look(&self, window: &Window) -> Look {
        let text_system = window.text_system();
        let font_id = text_system.resolve_font(&font(self.font_family.clone()));
        let character_width = text_system.em_advance(font_id, FONT_SIZE).unwrap_or(FONT_SIZE);
        Look {
            theme: Theme::choose(self.state.theme, window.appearance()),
            character_width,
            width: window.viewport_size().width - MARGIN * 2.0,
            details: DetailLevel::for_window_height(window.viewport_size().height),
        }
    }

    fn remember_columns(&mut self, columns: &[VisibleColumn]) {
        self.visible_columns = columns.iter().map(|visible| visible.column).collect();
    }
}

fn fixed_width_font(installed: Vec<String>) -> String {
    let is_installed = |name: &&str| installed.iter().any(|other| other == name);
    FIXED_WIDTH_FONTS.into_iter().find(is_installed).unwrap_or("monospace").to_owned()
}

impl Render for MonitorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = self.look(window);
        let columns = sessions::fit_columns(&self.state, &look);
        self.remember_columns(&columns);
        div()
            .id("window")
            .track_focus(&self.focus)
            .on_action(cx.listener(|view, _: &SelectPrevious, _, cx| {
                view.change(|state| state.move_selection(Step::Previous), cx);
            }))
            .on_action(cx.listener(|view, _: &SelectNext, _, cx| {
                view.change(|state| state.move_selection(Step::Next), cx);
            }))
            .on_action(cx.listener(|view, _: &SortPreviousColumn, _, cx| {
                view.move_sort_column(Step::Previous, cx);
            }))
            .on_action(cx.listener(|view, _: &SortNextColumn, _, cx| view.move_sort_column(Step::Next, cx)))
            .on_action(cx.listener(|view, _: &ReverseOrder, _, cx| {
                view.change(|state| state.sort_by(state.order().column), cx);
            }))
            .on_action(cx.listener(|view, _: &ToggleGrouping, _, cx| {
                view.change(WindowState::toggle_grouping, cx);
            }))
            .on_action(cx.listener(|view, _: &ChangeTheme, _, cx| {
                view.change(|state| state.theme = state.theme.next(), cx);
            }))
            .on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
            .on_action(|_: &FocusPrevious, window, cx| window.focus_prev(cx))
            .size_full()
            .flex()
            .flex_col()
            .font_family(self.font_family.clone())
            .font_weight(FontWeight::NORMAL)
            .text_size(FONT_SIZE)
            .line_height(LINE_HEIGHT)
            .bg(look.theme.background)
            .text_color(look.theme.text)
            .child(header::render(&self.state, self.has_stopped, &look, cx))
            .child(sessions::render(&self.state, &columns, &self.table_scroll, &look, cx))
            .children(details::render(&self.state, &look))
    }
}
