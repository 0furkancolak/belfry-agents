//! The small window: who works, who waits, and the memory.

use gpui::{Context, Div, Entity, FontWeight, Window, div, prelude::*, px};

use super::widgets::{self, Explained, secondary};
use super::{Look, MonitorView, window_base};
use crate::format::{self, UNKNOWN};
use crate::gui::icons::Icon;
use crate::gui::state::WindowState;
use crate::status::Status;

/// More names would not fit.
const MOST_NAMES: usize = 3;

pub struct MiniView {
    main: Entity<MonitorView>,
}

impl MiniView {
    pub fn new(main: Entity<MonitorView>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&main, |_, _, cx| cx.notify()).detach();
        cx.observe_window_appearance(window, |_, _, cx| cx.notify()).detach();
        Self { main }
    }
}

impl Render for MiniView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let main = self.main.read(cx);
        let look = main.look(window);
        let theme = look.theme;
        let open_button = div()
            .id("open-main")
            .p_1()
            .rounded(px(4.0))
            .cursor_pointer()
            .hover(|button| button.bg(theme.hovered()))
            .active(|button| button.bg(theme.pressed()))
            .explained("Open the large window", &look)
            .on_click(cx.listener(|mini, _, _, cx| mini.main.update(cx, MonitorView::bring_main_window)))
            .child(widgets::icon(Icon::LargeWindow, theme.secondary_text));
        window_base(&look)
            .p_3()
            .gap_2()
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(counts(&main.state, &look).flex_1())
                    .child(open_button),
            )
            .children(waiting_agents(&main.state, &look))
            .child(div().flex_1())
            .children(memory(&main.state, &look))
    }
}

fn counts(state: &WindowState, look: &Look) -> Div {
    let count = |status: Status| {
        div()
            .id(status.name())
            .flex()
            .items_center()
            .gap_1()
            .text_size(px(20.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(widgets::status_color(status, look.theme))
            .explained(status.name(), look)
            .child(widgets::status_icon(status, px(16.0), look.theme))
            .child(state.count(status).to_string())
    };
    div().flex().gap_4().children([Status::Working, Status::Waiting, Status::Idle].map(count))
}

fn waiting_agents(state: &WindowState, look: &Look) -> Vec<Div> {
    let rows = state.snapshot().map(|snapshot| &snapshot.rows[..]).unwrap_or_default();
    let waiting = rows.iter().filter(|row| state.status_of(row) == Status::Waiting);
    let name = |row: &crate::monitor::Row| {
        let folder = row.agent.folder.as_deref().map(|folder| format::folder(folder, None));
        let name = folder.as_deref().map_or(UNKNOWN, format::last_part).to_owned();
        div()
            .flex()
            .gap_1()
            .child(div().min_w(px(0.0)).truncate().child(name))
            .child(secondary("may be waiting", look).flex_none())
    };
    waiting.take(MOST_NAMES).map(name).collect()
}

fn memory(state: &WindowState, look: &Look) -> Option<Div> {
    let snapshot = state.snapshot()?;
    let share = snapshot.agent_memory_bytes as f32 / snapshot.physical_memory_bytes.max(1) as f32;
    let color = if state.is_warning() { look.theme.waiting } else { look.theme.accent };
    let text = format!("Memory {}", format::bytes(snapshot.agent_memory_bytes));
    Some(div().flex().flex_col().gap_1().child(secondary(text, look)).child(widgets::bar(share, color, look)))
}
