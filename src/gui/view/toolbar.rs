//! The bar at the top: the search, the details and everything that is not needed often.

use gpui::{Context, Div, FontWeight, MouseButton, Pixels, Window, div, prelude::*, px};

use super::widgets::{BAR_HEIGHT, Button, ButtonKind, Tip};
use super::{Look, MonitorView, search_field};
use crate::gui::icons::Icon;
use crate::gui::state::Expansion;
use crate::gui::{ToggleDetails, ToggleMenu};

/// For the buttons that macOS draws into the transparent title bar.
const WINDOW_BUTTONS_WIDTH: Pixels = px(84.);

pub fn render(view: &MonitorView, look: &Look, window: &Window, cx: &mut Context<MonitorView>) -> Div {
    let theme = &look.theme;
    let has_window_buttons = cfg!(target_os = "macos") && !window.is_fullscreen();
    let left = if has_window_buttons { WINDOW_BUTTONS_WIDTH } else { px(12.) };
    let title = div().min_w_0().truncate().font_weight(FontWeight::SEMIBOLD).child("Running agents");
    let details_text = match view.state.expansion {
        Expansion::Closed => "Show the details",
        Expansion::Open => "Hide the details",
    };
    let button = |id, icon, tip| Button { id, kind: ButtonKind::Quiet, icon, label: None, tip };
    let details = button("details", Icon::Details, Tip::new(details_text).with_shortcut("Enter".to_owned()));
    let more = button("more", Icon::More, Tip::new("More actions"));
    div()
        .flex_none()
        .h(BAR_HEIGHT)
        .pl(left)
        .pr(px(8.))
        .flex()
        .items_center()
        .gap(px(4.))
        .border_b_1()
        .border_color(theme.border)
        .bg(theme.window)
        .child(title)
        .child(handle())
        .child(search_field::render(view, look, window, cx))
        .child(details.draw(theme, |_, window, cx| window.dispatch_action(Box::new(ToggleDetails), cx)))
        .child(more.draw(theme, |_, window, cx| window.dispatch_action(Box::new(ToggleMenu), cx)))
}

/// Free space that moves the window, as a title bar does.
pub fn handle() -> Div {
    div().h_full().flex_1().min_w(px(16.)).when(cfg!(target_os = "macos"), |handle| {
        handle.on_mouse_down(MouseButton::Left, |event, window, _| {
            if event.click_count > 1 {
                window.titlebar_double_click();
            } else {
                window.start_window_move();
            }
        })
    })
}
