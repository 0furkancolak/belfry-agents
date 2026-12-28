//! The menu behind the last button of the toolbar.

use gpui::{Action, Context, Div, Role, Stateful, div, prelude::*, px};

use super::widgets::{BAR_HEIGHT, ROW_HEIGHT, key_label, popover};
use super::{Look, MonitorView};
use crate::gui::keys::{MenuEntry, file_menu, shortcut_label, update_menu, view_menu};
use crate::gui::state::{Grouping, WindowState};
use crate::gui::theme::Theme;
use crate::gui::{ChangeTheme, ChangeTimeRange, ShowNextTool, ToggleFolder, ToggleGrouping};
use crate::table::tool_name;

pub fn render(state: &WindowState, look: &Look, cx: &mut Context<MonitorView>) -> Div {
    let theme = &look.theme;
    let mut row = |entry: MenuEntry| {
        let text = label(&entry, state);
        menu_row(entry, text, theme, cx)
    };
    let files: Vec<_> = file_menu().into_iter().map(&mut row).collect();
    let views: Vec<_> = view_menu().into_iter().map(&mut row).collect();
    let updates: Vec<_> = update_menu().into_iter().map(&mut row).collect();
    let line = || div().h(px(1.)).my(px(4.)).bg(theme.border);
    let list = popover(theme)
        .occlude()
        .w(px(320.))
        .p(px(4.))
        .children(files)
        .child(line())
        .children(views)
        .child(line())
        .children(updates)
        .on_mouse_down_out(cx.listener(|view, _, _, cx| view.close_menu(cx)));
    div().absolute().top(BAR_HEIGHT).right(px(8.)).child(list)
}

/// Commands that go through several choices say which one is active.
fn label(entry: &MenuEntry, state: &WindowState) -> String {
    let action = &entry.action;
    let is = |other: &dyn Action| action.partial_eq(other);
    let on_or_off = |is_on: bool| if is_on { "on" } else { "off" };
    let now = if is(&ShowNextTool) {
        state.filter().tool.map_or("all", tool_name)
    } else if is(&ChangeTimeRange) {
        state.range.name()
    } else if is(&ChangeTheme) {
        state.theme.name()
    } else if is(&ToggleGrouping) {
        on_or_off(state.grouping() == Grouping::ByFolder)
    } else if is(&ToggleFolder) {
        on_or_off(state.filter().folder.is_some())
    } else {
        return entry.label.to_owned();
    };
    format!("{} (now: {now})", entry.label)
}

fn menu_row(entry: MenuEntry, text: String, theme: &Theme, cx: &mut Context<MonitorView>) -> Stateful<Div> {
    let (hover, focus) = (theme.hover, theme.accent);
    let shortcut = key_label(shortcut_label(entry.shortcut).into(), theme);
    let action = entry.action;
    div()
        .id(entry.label)
        .role(Role::MenuItem)
        .aria_label(entry.label)
        .h(ROW_HEIGHT)
        .px(px(8.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .rounded(px(4.))
        .border_1()
        .border_color(gpui::transparent_black())
        .tab_index(0)
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .focus_visible(move |style| style.border_color(focus))
        .on_click(cx.listener(move |view, _, window, cx| {
            view.close_menu(cx);
            // The row that has the focus disappears with the menu.
            view.focus.focus(window, cx);
            window.dispatch_action(action.boxed_clone(), cx);
        }))
        .child(div().min_w_0().truncate().child(text))
        .child(shortcut)
}
