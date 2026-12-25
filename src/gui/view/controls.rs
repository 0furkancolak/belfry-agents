//! Search, filters, time range and the other options above the lanes.

use gpui::{AnyElement, Context, SharedString, Window, div, prelude::*, px};

use super::widgets::{self, ButtonState, Explained};
use super::{Look, MonitorView, SORT_COLUMNS, search_field};
use crate::format;
use crate::gui::icons::Icon;
use crate::gui::layout::ButtonStyle;
use crate::gui::state::{Grouping, ThemeChoice, WindowState};
use crate::gui::timeline::TimeRange;
use crate::selection::Step;
use crate::sort::Direction;
use crate::table::tool_name;

pub fn render(
    view: &MonitorView,
    look: &Look,
    window: &Window,
    cx: &mut Context<MonitorView>,
) -> impl IntoElement + use<> {
    let state = &view.state;
    let has_all = look.layout.buttons != ButtonStyle::Fewest;
    div()
        .flex_none()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .child(search_field::render(view, look, window, cx))
        .child(tool_button(state, look, cx))
        .children(filter_note(state, look, cx))
        .child(div().flex_1())
        .child(if has_all { range_choice(state, look, cx) } else { range_button(state, look, cx) })
        .child(sort_button(state, look, cx))
        .when(has_all, |controls| {
            controls.child(grouping_button(state, look, cx)).child(export_button(look, cx))
        })
        .child(mini_button(look, cx))
        .child(theme_button(state, look, cx))
}

fn tool_button(state: &WindowState, look: &Look, cx: &mut Context<MonitorView>) -> impl IntoElement + use<> {
    let tool = state.filter().tool;
    let name = tool.map_or("All programs", tool_name);
    let button_state = if tool.is_some() { ButtonState::On } else { ButtonState::Normal };
    // The chosen program is shown even without room for other labels.
    let text = if tool.is_some() { Some(name.into()) } else { label(name, look) };
    widgets::button("tool", Icon::Funnel, text, button_state, look)
        .explained(format!("Shows: {name}. Click for the next program (A)"), look)
        .on_click(cx.listener(|view, _, _, cx| view.change(WindowState::show_next_tool, cx)))
}

/// Says that lanes are missing, and brings them back.
fn filter_note(
    state: &WindowState,
    look: &Look,
    cx: &mut Context<MonitorView>,
) -> Option<impl IntoElement + use<>> {
    if !state.filter().is_active() {
        return None;
    }
    let all = state.snapshot()?.rows.len();
    let shown = state.shown_snapshot()?.rows.len();
    let folder = state.filter().folder.as_ref().map(|folder| format::folder(folder, None));
    let folder = folder.map(|folder| format!(" in {}", format::last_part(&folder)));
    let text = format!("{shown} of {all}{}", folder.unwrap_or_default());
    Some(
        widgets::button("filters", Icon::X, Some(text.into()), ButtonState::On, look)
            .explained("Show all agents (Esc)", look)
            .on_click(cx.listener(|view, _, window, cx| view.clear_filters(window, cx))),
    )
}

fn range_button(state: &WindowState, look: &Look, cx: &mut Context<MonitorView>) -> AnyElement {
    let name = state.range.name();
    widgets::button("range", Icon::Radar, Some(name.into()), ButtonState::Normal, look)
        .explained(format!("Shows the last {name}. Click for the next range (Z)"), look)
        .on_click(cx.listener(|view, _, _, cx| view.change(|state| state.range = state.range.next(), cx)))
        .into_any_element()
}

fn range_choice(state: &WindowState, look: &Look, cx: &mut Context<MonitorView>) -> AnyElement {
    let theme = look.theme;
    let choice = |range: TimeRange| {
        let is_chosen = state.range == range;
        div()
            .id(range.name())
            .tab_index(0)
            .px_2()
            .h_full()
            .flex()
            .items_center()
            .rounded(px(5.0))
            .cursor_pointer()
            .text_color(if is_chosen { theme.accent } else { theme.secondary_text })
            .when(is_chosen, |choice| choice.bg(theme.selected()))
            .hover(|choice| choice.text_color(theme.text))
            .focus_visible(|choice| choice.bg(theme.pressed()))
            .explained(format!("Show the last {} (Z)", range.name()), look)
            .on_click(cx.listener(move |view, _, _, cx| view.change(|state| state.range = range, cx)))
            .child(range.name())
    };
    div()
        .flex_none()
        .h(px(32.0))
        .p(px(2.0))
        .flex()
        .rounded(px(6.0))
        .border_1()
        .border_color(theme.border)
        .bg(theme.surface)
        .children(TimeRange::ALL.map(choice))
        .into_any_element()
}

fn sort_button(state: &WindowState, look: &Look, cx: &mut Context<MonitorView>) -> impl IntoElement + use<> {
    let order = state.order();
    let name = order.column.title().to_lowercase();
    let arrow = match order.direction {
        Direction::Ascending => Icon::ArrowUp,
        Direction::Descending => Icon::ArrowDown,
    };
    let text = has_labels(look).then(|| SharedString::from(name.clone()));
    let is_last = SORT_COLUMNS.last() == Some(&order.column);
    widgets::button("sort", Icon::Sort, text, ButtonState::Normal, look)
        .child(arrow.draw(px(12.0), look.theme.secondary_text))
        .explained(format!("Sorted by {name}. Left and Right choose, R reverses"), look)
        .on_click(cx.listener(move |view, _, _, cx| {
            view.change(
                |state| {
                    if is_last {
                        state.sort_by(SORT_COLUMNS[0])
                    } else {
                        state.move_sort_column(&SORT_COLUMNS, Step::Next)
                    }
                },
                cx,
            );
        }))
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
    widgets::button("grouping", Icon::FolderTree, None, button_state, look)
        .explained("Group by folder (G)", look)
        .on_click(cx.listener(|view, _, _, cx| view.change(WindowState::toggle_grouping, cx)))
}

fn export_button(look: &Look, cx: &mut Context<MonitorView>) -> impl IntoElement + use<> {
    widgets::button("export", Icon::Export, None, ButtonState::Normal, look)
        .explained("Save the shown agents as CSV (E)", look)
        .on_click(cx.listener(|view, _, _, cx| view.export_csv(cx)))
}

fn mini_button(look: &Look, cx: &mut Context<MonitorView>) -> impl IntoElement + use<> {
    widgets::button("mini", Icon::MiniWindow, None, ButtonState::Normal, look)
        .explained("Small window that stays on top (M)", look)
        .on_click(cx.listener(|view, _, _, cx| view.toggle_mini_window(cx)))
}

fn theme_button(state: &WindowState, look: &Look, cx: &mut Context<MonitorView>) -> impl IntoElement + use<> {
    let (icon, name) = match state.theme {
        ThemeChoice::Automatic => (Icon::Monitor, "as the system"),
        ThemeChoice::Light => (Icon::Sun, "light"),
        ThemeChoice::Dark => (Icon::Moon, "dark"),
    };
    widgets::button("theme", icon, None, ButtonState::Normal, look)
        .explained(format!("Theme: {name} (T)"), look)
        .on_click(cx.listener(|view, _, _, cx| view.change(|state| state.theme = state.theme.next(), cx)))
}

fn has_labels(look: &Look) -> bool {
    look.layout.buttons == ButtonStyle::WithText
}

fn label(text: &'static str, look: &Look) -> Option<SharedString> {
    has_labels(look).then(|| text.into())
}
