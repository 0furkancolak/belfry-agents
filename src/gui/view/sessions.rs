//! The table of agents.

use gpui::{ClickEvent, Context, FontWeight, ScrollHandle, div, prelude::*, px};

use super::details::DetailLevel;
use super::{Look, MARGIN, MonitorView};
use crate::folder_table::folder_name;
use crate::format::{self, UNKNOWN};
use crate::groups::FolderGroup;
use crate::gui::sort::{Direction, SortOrder};
use crate::gui::state::{Line, WindowState};
use crate::table::layout::{self, VisibleColumn, shorten_end, shorten_start};
use crate::table::{self, Cells, Column, Side};

const COLUMN_GAP: usize = 2;
/// Room behind every title, so that columns do not move when another one is sorted.
const SORT_MARK_WIDTH: usize = 2;
const ASCENDING_MARK: &str = " \u{25b2}";
const DESCENDING_MARK: &str = " \u{25bc}";
/// Keeps the longest line clear of rounding.
const SPARE_CHARACTERS: usize = 1;

pub fn fit_columns(state: &WindowState, look: &Look) -> Vec<VisibleColumn> {
    let lines = state.snapshot().map(table::lines).unwrap_or_default();
    let mut widths = table::column_widths(&lines);
    for (width, column) in widths.iter_mut().zip(Column::ALL) {
        *width = (*width).max(column.title().len() + SORT_MARK_WIDTH);
    }
    layout::fit_columns(&widths, look.characters().saturating_sub(SPARE_CHARACTERS), COLUMN_GAP)
}

pub fn render(
    state: &WindowState,
    columns: &[VisibleColumn],
    scroll: &ScrollHandle,
    look: &Look,
    cx: &mut Context<MonitorView>,
) -> impl IntoElement {
    let texts = state.snapshot().map(table::lines).unwrap_or_default();
    let is_empty = state.snapshot().is_some_and(|snapshot| snapshot.rows.is_empty());
    let hidden = Column::ALL.len() - columns.len();
    div()
        .flex_1()
        .min_h(px(0.0))
        .flex()
        .flex_col()
        .child(titles(state.order(), columns, look, cx))
        .child(
            div()
                .id("agents")
                .flex_1()
                .min_h(px(0.0))
                .overflow_y_scroll()
                .track_scroll(scroll)
                .children(state.lines().iter().map(|line| match line {
                    Line::Folder(group) => folder_heading(group, look).into_any_element(),
                    // The first line of the texts holds the titles.
                    Line::Agent { index, .. } => {
                        agent_row(*index, &texts[index + 1], state, columns, look, cx).into_any_element()
                    }
                }))
                .when(is_empty, |table| table.child(div().p(MARGIN).child(table::NO_AGENTS))),
        )
        .child(
            div()
                .flex_none()
                .px(MARGIN)
                .whitespace_nowrap()
                .text_color(look.theme.quiet_text)
                .child(shorten_end(&notes(state, look, hidden), look.characters())),
        )
}

fn notes(state: &WindowState, look: &Look, hidden_columns: usize) -> String {
    let mut notes = vec!["Up/Down select   Left/Right sort column   R reverse".to_owned()];
    if state.snapshot().is_some_and(table::has_guessed_session) {
        notes.push(format!("{} guessed session", table::GUESS_MARK));
    }
    if look.details != DetailLevel::Everything {
        notes.push("Enlarge the window for charts".to_owned());
    }
    if hidden_columns > 0 {
        notes.push(format!("{hidden_columns} columns hidden"));
    }
    notes.reverse();
    notes.join("   ")
}

fn titles(
    order: SortOrder,
    columns: &[VisibleColumn],
    look: &Look,
    cx: &mut Context<MonitorView>,
) -> impl IntoElement {
    let theme = look.theme;
    line_of_cells(look)
        .flex_none()
        .border_b_1()
        .border_color(theme.border)
        .font_weight(FontWeight::BOLD)
        .children(columns.iter().map(|visible| {
            let column = visible.column;
            let is_sorted = order.column == column;
            let mark = match (is_sorted, order.direction) {
                (false, _) => "",
                (true, Direction::Ascending) => ASCENDING_MARK,
                (true, Direction::Descending) => DESCENDING_MARK,
            };
            cell(visible, look)
                .id(column.title())
                .tab_index(0)
                .cursor_pointer()
                .text_color(if is_sorted { theme.accent } else { theme.quiet_text })
                .hover(|style| style.bg(theme.hovered))
                .focus_visible(|style| style.bg(theme.selected))
                .on_click(cx.listener(move |view, _: &ClickEvent, _, cx| {
                    view.change(|state| state.sort_by(column), cx);
                }))
                .child(format!("{}{mark}", column.title()))
        }))
}

fn agent_row(
    index: usize,
    texts: &Cells,
    state: &WindowState,
    columns: &[VisibleColumn],
    look: &Look,
    cx: &mut Context<MonitorView>,
) -> impl IntoElement {
    let theme = look.theme;
    let is_selected = state.selected_index() == Some(index);
    line_of_cells(look)
        .id(("agent", index))
        .cursor_pointer()
        .when(is_selected, |row| row.bg(theme.selected))
        .when(!is_selected, |row| row.hover(|style| style.bg(theme.hovered)))
        .on_click(
            cx.listener(move |view, _: &ClickEvent, _, cx| view.change(|state| state.select(index), cx)),
        )
        .children(columns.iter().map(|visible| {
            let text = shorten_start(&texts[visible.index], visible.width);
            cell(visible, look).when(text == UNKNOWN, |cell| cell.text_color(theme.quiet_text)).child(text)
        }))
}

fn line_of_cells(look: &Look) -> gpui::Div {
    div().w_full().px(MARGIN).flex().gap(look.character_width * COLUMN_GAP as f32)
}

fn cell(visible: &VisibleColumn, look: &Look) -> gpui::Div {
    let cell = div()
        .flex_none()
        .w(look.character_width * visible.width as f32)
        .overflow_hidden()
        .whitespace_nowrap();
    match visible.column.side() {
        Side::Left => cell,
        Side::Right => cell.text_right(),
    }
}

fn folder_heading(group: &FolderGroup, look: &Look) -> impl IntoElement {
    let tokens = group.tokens.map(|tokens| format::token_count(tokens.sum()));
    let mark = if group.has_guess { table::GUESS_MARK.to_string() } else { String::new() };
    let agents = if group.agents == 1 { "1 agent".to_owned() } else { format!("{} agents", group.agents) };
    let text = format!(
        "{agents}, {}, {:.1}% CPU, tokens {}{mark}   {}",
        format::bytes(group.memory_bytes),
        group.cpu_percent,
        tokens.as_deref().unwrap_or(UNKNOWN),
        folder_name(group, std::env::home_dir().as_deref()),
    );
    div()
        .px(MARGIN)
        .bg(look.theme.panel)
        .text_color(look.theme.quiet_text)
        .whitespace_nowrap()
        .child(shorten_end(&text, look.characters()))
}
