//! The list of agents.

use gpui::{Context, Div, FontWeight, ScrollHandle, div, prelude::*, px};

use super::widgets::{self, Explained, badge, bar, icon, path, secondary};
use super::{Look, MARGIN, MonitorView, SMALL_SIZE, details, messages};
use crate::agents::Tool;
use crate::folder_table::folder_name;
use crate::format::{self, UNKNOWN};
use crate::groups::FolderGroup;
use crate::gui::columns::{self, Column};
use crate::gui::icons::Icon;
use crate::gui::layout::DetailPlace;
use crate::gui::sort::{Direction, SortOrder};
use crate::gui::state::{Line, WindowState};
use crate::gui::theme::Theme;
use crate::monitor::Row;
use crate::table::{self, Cells, Side};

const FULL_CORE: f32 = 100.0;
const SMALL_BAR_WIDTH: f32 = 36.0;
const PANEL_GAP: f32 = 12.0;
const BORDER_WIDTH: f32 = 1.0;

pub fn fit_columns(look: &Look) -> Vec<Column> {
    let margin = f32::from(MARGIN);
    let beside = match look.layout.details {
        DetailPlace::Side => details::SIDE_WIDTH + PANEL_GAP,
        _ => 0.0,
    };
    let around = (margin * 2.0 + BORDER_WIDTH) * 2.0;
    columns::fit(look.window_width - beside - around)
}

pub fn render(
    state: &WindowState,
    columns: &[Column],
    scroll: &ScrollHandle,
    look: &Look,
    cx: &mut Context<MonitorView>,
) -> impl IntoElement + use<> {
    let lines = state.lines();
    let list = widgets::card(look).flex_1().min_w(px(0.0)).min_h(px(0.0)).flex().flex_col();
    if lines.is_empty() {
        return list.child(messages::no_match(look, cx));
    }
    let titles = titles(state.order(), columns, look, cx);
    let texts = state.snapshot().map(table::lines).unwrap_or_default();
    let largest_memory = state.snapshot().map_or(0, |snapshot| largest_memory(&snapshot.rows));
    let rows = lines.iter().map(|line| match line {
        Line::Folder(group) => folder_heading(group, look).into_any_element(),
        Line::Agent { index, row } => {
            // The first line of the texts holds the titles.
            let content = RowContent { row, texts: &texts[index + 1], largest_memory };
            let is_selected = state.selected_index() == Some(*index);
            agent_row(*index, &content, is_selected, columns, look, cx).into_any_element()
        }
    });
    list.child(titles).child(
        div().id("agents").flex_1().min_h(px(0.0)).overflow_y_scroll().track_scroll(scroll).children(rows),
    )
}

fn largest_memory(rows: &[Row]) -> u64 {
    rows.iter().map(|row| row.agent.memory_bytes).max().unwrap_or(0)
}

struct RowContent<'a> {
    row: &'a Row,
    texts: &'a Cells,
    largest_memory: u64,
}

fn titles(
    order: SortOrder,
    columns: &[Column],
    look: &Look,
    cx: &mut Context<MonitorView>,
) -> impl IntoElement + use<> {
    let theme = look.theme;
    let title = |column: &Column| {
        let column = *column;
        let is_sorted = order.column == column;
        let color = if is_sorted { theme.accent } else { theme.secondary_text };
        let arrow = match order.direction {
            Direction::Ascending => Icon::ArrowUp,
            Direction::Descending => Icon::ArrowDown,
        };
        cell(column)
            .id(column.title())
            .tab_index(0)
            .gap_1()
            .rounded(px(4.0))
            .cursor_pointer()
            .text_color(color)
            .hover(|style| style.text_color(theme.text))
            .active(|style| style.bg(theme.pressed()))
            .focus_visible(|style| style.bg(theme.selected()))
            .explained(column.explanation(), look)
            .on_click(cx.listener(move |view, _, _, cx| view.change(|state| state.sort_by(column), cx)))
            .child(column.title())
            .when(is_sorted, |title| title.child(arrow.draw(px(12.0), color)))
    };
    line_of_cells()
        .h(px(36.0))
        .flex_none()
        .border_b_1()
        .border_color(theme.border)
        .text_size(SMALL_SIZE)
        .font_weight(FontWeight::MEDIUM)
        .children(columns.iter().map(title))
}

fn agent_row(
    index: usize,
    content: &RowContent,
    is_selected: bool,
    columns: &[Column],
    look: &Look,
    cx: &mut Context<MonitorView>,
) -> impl IntoElement + use<> {
    let theme = look.theme;
    let selection_mark = div().absolute().left_0().top_0().h_full().w(px(3.0)).bg(theme.accent);
    line_of_cells()
        .id(("agent", index))
        .relative()
        .h(px(36.0))
        .cursor_pointer()
        .when(is_selected, |row| row.bg(theme.selected()).child(selection_mark))
        .when(!is_selected, |row| row.hover(|style| style.bg(theme.hovered())))
        .active(|style| style.bg(theme.pressed()))
        .on_click(cx.listener(move |view, _, _, cx| view.change(|state| state.select(index), cx)))
        .children(columns.iter().map(|column| content_cell(*column, content, look)))
}

fn content_cell(column: Column, content: &RowContent, look: &Look) -> gpui::AnyElement {
    let agent = &content.row.agent;
    let text = text_of(column, content);
    match column {
        Column::Agent => cell(column).child(tool_badge(agent.tool, look.theme)).into_any_element(),
        Column::Folder => folder_cell(&text, agent.pid, look).into_any_element(),
        Column::Memory => {
            let share = agent.memory_bytes as f32 / content.largest_memory.max(1) as f32;
            cell_with_bar(column, text, share, look).into_any_element()
        }
        Column::Cpu => cell_with_bar(column, text, agent.cpu_percent / FULL_CORE, look).into_any_element(),
        _ => text_cell(column, text, look).into_any_element(),
    }
}

fn text_of(column: Column, content: &RowContent) -> String {
    match column.terminal_column() {
        // The variants are declared in the order of the texts.
        Some(column) => content.texts[column as usize].clone(),
        None => all_tokens(content.row),
    }
}

/// The sum with a mark when the session was guessed.
pub fn all_tokens(row: &Row) -> String {
    let tokens = row.session.as_ref().and_then(|session| session.tokens);
    let mark = if row.is_guessed() { table::GUESS_MARK.to_string() } else { String::new() };
    table::or_unknown(tokens.map(|tokens| format!("{}{mark}", format::token_count(tokens.total().sum()))))
}

pub fn tool_badge(tool: Tool, theme: Theme) -> Div {
    match tool {
        Tool::Claude => badge(None, "Claude", theme.accent),
        Tool::Codex => badge(None, "Codex", theme.secondary_text),
    }
}

fn text_cell(column: Column, text: String, look: &Look) -> Div {
    let is_unknown = text == UNKNOWN;
    cell(column)
        .whitespace_nowrap()
        .when(is_unknown, |cell| cell.text_color(look.theme.secondary_text))
        .child(text)
}

fn cell_with_bar(column: Column, text: String, share: f32, look: &Look) -> Div {
    cell(column)
        .justify_between()
        .whitespace_nowrap()
        .child(bar(share, look.theme.accent, look).flex_none().w(px(SMALL_BAR_WIDTH)))
        .child(text)
}

fn folder_cell(folder: &str, pid: u32, look: &Look) -> impl IntoElement + use<> {
    cell(Column::Folder)
        .id(("folder", pid as usize))
        .gap_2()
        .explained(folder.to_owned(), look)
        .child(div().truncate().font_weight(FontWeight::SEMIBOLD).child(last_part(folder).to_owned()))
        .child(path(folder.to_owned(), look).flex_1())
}

/// The name of the folder itself.
pub fn last_part(folder: &str) -> &str {
    folder.trim_end_matches('/').rsplit('/').next().filter(|name| !name.is_empty()).unwrap_or(folder)
}

fn line_of_cells() -> Div {
    div().w_full().px(MARGIN).flex().items_center().gap(px(columns::GAP))
}

fn cell(column: Column) -> Div {
    let cell = div().flex().items_center().overflow_hidden();
    if column == Column::Folder {
        return cell.flex_1().min_w(px(column.width()));
    }
    let side = column.terminal_column().map_or(Side::Right, table::Column::side);
    cell.flex_none().w(px(column.width())).when(side == Side::Right, |cell| cell.justify_end())
}

fn folder_heading(group: &FolderGroup, look: &Look) -> impl IntoElement + use<> {
    let folder = folder_name(group, std::env::home_dir().as_deref());
    line_of_cells()
        .h(px(32.0))
        .bg(look.theme.background)
        .border_b_1()
        .border_color(look.theme.border)
        .child(icon(Icon::FolderTree, look.theme.secondary_text))
        .child(div().truncate().font_weight(FontWeight::SEMIBOLD).child(last_part(&folder).to_owned()))
        .child(div().flex_1())
        .child(secondary(group_summary(group), look))
}

fn group_summary(group: &FolderGroup) -> String {
    let tokens = group.tokens.map(|tokens| format::token_count(tokens.sum()));
    let mark = if group.has_guess { table::GUESS_MARK.to_string() } else { String::new() };
    let agents = if group.agents == 1 { "1 agent".to_owned() } else { format!("{} agents", group.agents) };
    format!(
        "{agents}   {}   {:.1}% CPU   {}{mark} tokens",
        format::bytes(group.memory_bytes),
        group.cpu_percent,
        tokens.as_deref().unwrap_or(UNKNOWN),
    )
}
