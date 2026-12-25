//! The line at the bottom: how many agents there are, active filters and what the last action did.

use gpui::{Context, Div, Pixels, Role, Stateful, Svg, div, prelude::*, px};

use super::widgets::{ROW_HEIGHT, SMALL_SIZE, Tip};
use super::{Look, MonitorView, NoticeKind};
use crate::agents::Tool;
use crate::format;
use crate::gui::icons::Icon;
use crate::gui::state::WindowState;
use crate::gui::theme::Theme;
use crate::table::tool_name;

const NOTE_ICON_SIZE: Pixels = px(14.);

pub fn render(view: &MonitorView, look: &Look, cx: &mut Context<MonitorView>) -> Div {
    let theme = &look.theme;
    let state = &view.state;
    let interval = format!("Measured every {}", format::duration(state.interval));
    div()
        .flex_none()
        .h(ROW_HEIGHT)
        .px(px(12.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .overflow_hidden()
        .border_t_1()
        .border_color(theme.border)
        .bg(theme.window)
        .text_size(SMALL_SIZE)
        .text_color(theme.muted)
        .child(div().min_w_0().truncate().child(summary(state)))
        .child(
            div()
                .min_w_0()
                .flex()
                .gap(px(16.))
                .children(notice(view, theme))
                .children(filter_note(state, theme, cx))
                .child(div().flex_none().child(interval)),
        )
}

fn summary(state: &WindowState) -> String {
    let rows = state.snapshot().map_or(&[][..], |snapshot| &snapshot.rows);
    let count = |tool: Tool| rows.iter().filter(|row| row.agent.tool == tool).count();
    let agents = if rows.len() == 1 { "1 agent".to_owned() } else { format!("{} agents", rows.len()) };
    format!("{agents}: {} Claude Code, {} Codex", count(Tool::Claude), count(Tool::Codex))
}

fn notice(view: &MonitorView, theme: &Theme) -> Option<Stateful<Div>> {
    let notice = view.notice.as_ref()?;
    let icon = match notice.kind {
        NoticeKind::Done => Icon::Check.draw(NOTE_ICON_SIZE, theme.accent),
        NoticeKind::Problem => Icon::TriangleAlert.draw(NOTE_ICON_SIZE, theme.error),
    };
    Some(note("notice", icon, notice.text.to_string(), theme))
}

/// Says that agents are missing in the list, and brings them back.
fn filter_note(
    state: &WindowState,
    theme: &Theme,
    cx: &mut Context<MonitorView>,
) -> Option<impl IntoElement + use<>> {
    let filter = state.filter();
    if !filter.is_active() {
        return None;
    }
    let all = state.snapshot()?.rows.len();
    let shown = state.shown_snapshot()?.rows.len();
    let folder = filter.folder.as_ref().map(|folder| format::folder(folder, None));
    let folder = folder.map(|folder| format!(", only in {}", format::last_part(&folder)));
    let tool = filter.tool.map(|tool| format!(", only {}", tool_name(tool)));
    let text = format!("{shown} of {all} shown{}{}", tool.unwrap_or_default(), folder.unwrap_or_default());
    let (hover, focus) = (theme.hover, theme.accent);
    let clear = div()
        .id("clear-filters")
        .role(Role::Button)
        .aria_label("Show all agents")
        .tab_index(0)
        .flex_none()
        .p(px(3.))
        .rounded(px(4.))
        .border_1()
        .border_color(gpui::transparent_black())
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .focus_visible(move |style| style.border_color(focus))
        .tooltip(Tip::new("Show all agents").with_shortcut("Esc".to_owned()).show(theme))
        .on_click(cx.listener(|view, _, window, cx| view.clear_filters(window, cx)))
        .child(Icon::X.draw(px(12.), theme.muted));
    Some(note("filter", Icon::Funnel.draw(NOTE_ICON_SIZE, theme.accent), text, theme).child(clear))
}

fn note(id: &'static str, icon: Svg, text: String, theme: &Theme) -> Stateful<Div> {
    div()
        .id(id)
        .max_w(px(420.))
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(4.))
        .text_color(theme.text)
        .tooltip(Tip::new(text.clone()).show(theme))
        .child(icon)
        .child(div().min_w_0().truncate().child(text))
}
