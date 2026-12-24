//! Draws the window and passes clicks and keys on to its state.

mod agents;
mod cards;
mod details;
mod messages;
mod search_field;
mod toolbar;
mod widgets;

use std::sync::Arc;

use gpui::{
    Context, Div, FocusHandle, FontFeatures, Pixels, ScrollHandle, SharedString, Window, div, prelude::*, px,
};

use super::columns::Column;
use super::layout::{DetailPlace, Layout};
use super::search::SearchText;
use super::state::{Line, Step, WindowState};
use super::theme::Theme;
use super::{
    ChangeTheme, FocusNext, FocusPrevious, FocusSearch, ReverseOrder, SelectNext, SelectPrevious,
    SortNextColumn, SortPreviousColumn, ToggleGrouping, platform,
};
use crate::monitor::Snapshot;

const TITLE_SIZE: Pixels = px(20.0);
const TITLE_LINE_HEIGHT: Pixels = px(28.0);
const SECTION_SIZE: Pixels = px(14.0);
const BODY_SIZE: Pixels = px(13.0);
const SMALL_SIZE: Pixels = px(12.0);
const LINE_HEIGHT: Pixels = px(20.0);
const MARGIN: Pixels = px(16.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Monitoring {
    Running,
    Stopped,
}

pub struct MonitorView {
    state: WindowState,
    monitoring: Monitoring,
    interface_font: SharedString,
    path_font: SharedString,
    focus: FocusHandle,
    search: SearchText,
    search_focus: FocusHandle,
    list_scroll: ScrollHandle,
    /// As last drawn, for moving the sort column with the keyboard.
    visible_columns: Vec<Column>,
}

/// What every part of the window needs for drawing.
#[derive(Clone)]
struct Look {
    theme: Theme,
    layout: Layout,
    interface_font: SharedString,
    path_font: SharedString,
    window_width: f32,
}

impl MonitorView {
    pub fn new(state: WindowState, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_appearance(window, |_, _, cx| cx.notify()).detach();
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let installed_fonts = cx.text_system().all_font_names();
        Self {
            state,
            monitoring: Monitoring::Running,
            interface_font: platform::interface_font(&installed_fonts).into(),
            path_font: platform::path_font(&installed_fonts).into(),
            focus,
            search: SearchText::default(),
            search_focus: cx.focus_handle().tab_stop(true),
            list_scroll: ScrollHandle::new(),
            visible_columns: Vec::new(),
        }
    }

    pub fn show(&mut self, snapshot: Snapshot, cx: &mut Context<Self>) {
        self.state.show(snapshot);
        cx.notify();
    }

    pub fn show_that_monitoring_stopped(&mut self, cx: &mut Context<Self>) {
        self.monitoring = Monitoring::Stopped;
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
            self.list_scroll.scroll_to_item(position);
        }
    }

    fn move_sort_column(&mut self, step: Step, cx: &mut Context<Self>) {
        let visible = std::mem::take(&mut self.visible_columns);
        self.change(|state| state.move_sort_column(&visible, step), cx);
        self.visible_columns = visible;
    }

    fn look(&self, window: &Window) -> Look {
        let size = window.viewport_size();
        Look {
            theme: Theme::choose(self.state.theme, window.appearance()),
            layout: Layout::for_window(size.width.into(), size.height.into()),
            interface_font: self.interface_font.clone(),
            path_font: self.path_font.clone(),
            window_width: size.width.into(),
        }
    }

    fn content(&mut self, look: &Look, cx: &mut Context<Self>) -> Div {
        let content = div().flex_1().min_h(px(0.0)).flex().flex_col();
        let Some(snapshot) = self.state.snapshot() else {
            return content.child(match self.monitoring {
                Monitoring::Running => messages::loading(look).into_any_element(),
                Monitoring::Stopped => messages::failed(look).into_any_element(),
            });
        };
        let has_agents = !snapshot.rows.is_empty();
        let stopped = self.monitoring == Monitoring::Stopped;
        content
            .p(MARGIN)
            .gap_3()
            .when(stopped, |content| content.child(messages::stopped_banner(look)))
            .child(cards::render(&self.state, snapshot, look))
            .child(if has_agents {
                self.list_and_details(look, cx).into_any_element()
            } else {
                widgets::card(look)
                    .flex_1()
                    .min_h(px(0.0))
                    .child(messages::no_agents(look))
                    .into_any_element()
            })
    }

    fn list_and_details(&mut self, look: &Look, cx: &mut Context<Self>) -> Div {
        let columns = agents::fit_columns(look);
        self.visible_columns.clone_from(&columns);
        let area = div().flex_1().min_h(px(0.0)).flex().gap_3();
        area.when(look.layout.details != DetailPlace::Side, |area| area.flex_col())
            .child(agents::render(&self.state, &columns, &self.list_scroll, look, cx))
            .children(details::render(&self.state, look))
    }

    /// Everything that can be done with the keyboard outside the search field.
    fn with_shortcuts(&self, window_content: Div, cx: &mut Context<Self>) -> Div {
        window_content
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
            .on_action(cx.listener(|view, _: &FocusSearch, window, cx| view.search_focus.focus(window, cx)))
            .on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
            .on_action(|_: &FocusPrevious, window, cx| window.focus_prev(cx))
    }
}

/// Digits of equal width, so that changing numbers do not move.
fn equal_digits() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".to_owned(), 1)]))
}

impl Render for MonitorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = self.look(window);
        let toolbar = toolbar::render(self, &look, window, cx);
        let content = self.content(&look, cx);
        self.with_shortcuts(div(), cx)
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .font_family(self.interface_font.clone())
            .font_features(equal_digits())
            .text_size(BODY_SIZE)
            .line_height(LINE_HEIGHT)
            .bg(look.theme.background)
            .text_color(look.theme.text)
            .child(toolbar)
            .child(content)
    }
}
