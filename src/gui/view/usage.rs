//! New tokens of the last seven days, from all session files.

use gpui::{Div, FontWeight, Stateful, div, prelude::*, px, relative};

use super::widgets::{self, Explained, secondary};
use super::{Look, MARGIN, SMALL_SIZE};
use crate::cost;
use crate::format;
use crate::gui::icons::Icon;
use crate::gui::state::WindowState;
use crate::sessions::TokenTotals;
use crate::sessions::usage::{DayUsage, Usage};
use crate::settings::Settings;
use crate::usage_table;

const BAR_HEIGHT: f32 = 36.0;
const CODEX_OPACITY: f32 = 0.45;
const NARROW_WINDOW: f32 = 640.0;
/// Below this a day has only room for its name. The number is in the tooltip.
const WIDTH_FOR_NUMBERS: f32 = 900.0;

pub fn render(state: &WindowState, look: &Look) -> impl IntoElement + use<> {
    let panel = widgets::card(look).flex_none().px(MARGIN).py_3().flex().items_end().gap_4();
    let Some(usage) = &state.usage else {
        return panel.child(secondary("Adding up the last 7 days", look));
    };
    let most = usage.iter().map(|day| new_tokens(day.total())).max().unwrap_or(0);
    let days =
        usage.iter().enumerate().map(|(index, day)| day_column(index, day, most, &state.settings, look));
    let is_narrow = look.window_width < NARROW_WINDOW;
    panel
        .when(!is_narrow, |panel| panel.child(summary(usage, &state.settings, look)))
        .child(div().flex_1().min_w(px(0.0)).flex().gap_2().children(days))
}

fn new_tokens(tokens: TokenTotals) -> u64 {
    tokens.input.saturating_add(tokens.output)
}

fn summary(usage: &Usage, settings: &Settings, look: &Look) -> Div {
    let sum = usage_table::sum(usage);
    let cost = cost::estimate(&sum.models, settings).map(|cost| format!("About {}", cost.text(settings)));
    div()
        .flex_none()
        .w(px(176.0))
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(widgets::icon(Icon::Calendar, look.theme.secondary_text))
                .child(secondary("New tokens, 7 days", look)),
        )
        .child(
            div()
                .text_size(px(16.0))
                .font_weight(FontWeight::SEMIBOLD)
                .child(format::token_count(new_tokens(sum.total()))),
        )
        .children(cost.map(|cost| secondary(cost, look)))
}

fn day_column(index: usize, day: &DayUsage, most: u64, settings: &Settings, look: &Look) -> Stateful<Div> {
    let theme = look.theme;
    let share = |tokens: TokenTotals| relative(new_tokens(tokens) as f32 / most.max(1) as f32);
    let bar = div()
        .h(px(BAR_HEIGHT))
        .w_full()
        .flex()
        .flex_col()
        .justify_end()
        .border_b_1()
        .border_color(theme.border)
        .child(div().h(share(day.codex)).bg(theme.accent.opacity(CODEX_OPACITY)))
        .child(div().h(share(day.claude)).bg(theme.accent));
    let name = day.date.strftime("%a").to_string();
    div()
        .id(("day", index))
        .flex_1()
        .min_w(px(0.0))
        .flex()
        .flex_col()
        .gap_1()
        .explained(explanation(day, settings), look)
        .child(bar)
        .child(
            div()
                .flex()
                .justify_between()
                .gap_1()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_size(SMALL_SIZE)
                .text_color(theme.secondary_text)
                .child(name)
                .when(look.window_width >= WIDTH_FOR_NUMBERS, |line| {
                    line.child(format::token_count(new_tokens(day.total())))
                }),
        )
}

fn explanation(day: &DayUsage, settings: &Settings) -> String {
    let part = |name: &str, tokens: TokenTotals| {
        let [input, cached, output] = [tokens.input, tokens.cached, tokens.output].map(format::token_count);
        format!("{name}: {input} input, {cached} cached, {output} output")
    };
    let mut lines = vec![day.date.to_string(), part("Claude Code", day.claude), part("Codex", day.codex)];
    let cost = cost::estimate(&day.models, settings);
    lines.extend(cost.map(|cost| format!("About {}", cost.text(settings))));
    lines.join("\n")
}
