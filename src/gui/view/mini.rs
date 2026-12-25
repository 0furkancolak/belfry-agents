//! The small window: who works, who waits, and the memory.

use gpui::{Context, Div, Entity, FocusHandle, FontWeight, Window, div, prelude::*, px};

use super::filters::state_name;
use super::list::project_name;
use super::widgets::{Button, ButtonKind, Tip, bar, fact, small};
use super::{Look, MonitorView, toolbar, window_base};
use crate::format;
use crate::gui::ToggleMiniWindow;
use crate::gui::icons::Icon;
use crate::gui::state::WindowState;
use crate::status::Status;

/// More names would not fit.
const MOST_NAMES: usize = 3;

pub struct MiniView {
    main: Entity<MonitorView>,
    /// Without a focus the window would not get shortcuts.
    focus: FocusHandle,
}

impl MiniView {
    pub fn new(main: Entity<MonitorView>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&main, |_, _, cx| cx.notify()).detach();
        cx.observe_window_appearance(window, |_, _, cx| cx.notify()).detach();
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        Self { main, focus }
    }
}

impl Render for MiniView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let main = self.main.read(cx);
        let look = main.look(window);
        let open = Button {
            id: "open-main",
            kind: ButtonKind::Quiet,
            icon: Icon::LargeWindow,
            label: None,
            tip: Tip::new("Open the large window"),
        };
        let open = open.draw(
            &look.theme,
            cx.listener(|mini, _, _, cx| mini.main.update(cx, MonitorView::bring_main_window)),
        );
        let main = self.main.read(cx);
        window_base(&look)
            .track_focus(&self.focus)
            .on_action(|_: &ToggleMiniWindow, window, _| window.remove_window())
            .p(px(12.))
            .when(cfg!(target_os = "macos"), |content| content.pt(px(0.)).child(title_bar()))
            .gap(px(8.))
            .overflow_hidden()
            .bg(look.theme.panel)
            .child(div().flex().items_center().child(counts(&main.state, &look).flex_1()).child(open))
            .children(waiting_agents(&main.state, &look))
            .child(div().flex_1())
            .children(memory(&main.state, &look))
    }
}

/// The height of the window buttons of macOS.
fn title_bar() -> Div {
    div().flex_none().flex().h(px(28.)).child(toolbar::handle())
}

fn counts(state: &WindowState, look: &Look) -> Div {
    let theme = &look.theme;
    let count = |status: Status| {
        let count = state.count(status);
        let needs_attention = status == Status::Waiting && count > 0;
        let value = div().font_weight(FontWeight::SEMIBOLD).child(count.to_string());
        fact(state_name(status), value.when(needs_attention, |value| value.text_color(theme.warning)), theme)
    };
    div().flex().gap(px(16.)).children([Status::Working, Status::Waiting, Status::Idle].map(count))
}

fn waiting_agents(state: &WindowState, look: &Look) -> Vec<Div> {
    let rows = state.snapshot().map(|snapshot| &snapshot.rows[..]).unwrap_or_default();
    let waiting = rows.iter().filter(|row| state.status_of(row) == Status::Waiting);
    let name = |row: &crate::monitor::Row| {
        div()
            .flex()
            .items_center()
            .gap(px(4.))
            .child(div().min_w_0().truncate().child(project_name(row)))
            .child(small("may be waiting", &look.theme).flex_none())
    };
    waiting.take(MOST_NAMES).map(name).collect()
}

fn memory(state: &WindowState, look: &Look) -> Option<Div> {
    let theme = &look.theme;
    let snapshot = state.snapshot()?;
    let share = snapshot.agent_memory_bytes as f32 / snapshot.physical_memory_bytes.max(1) as f32;
    let color = if state.is_warning() { theme.warning } else { theme.accent };
    let text = format!("Memory {}", format::bytes(snapshot.agent_memory_bytes));
    Some(div().flex().flex_col().gap(px(4.)).child(small(text, theme)).child(bar(share, color, theme)))
}
