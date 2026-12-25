//! New tokens of the last seven days, from all session files.

use gpui::{Div, FontWeight, Hsla, Stateful, div, prelude::*, px, relative};

use super::Look;
use super::widgets::{SMALL_SIZE, Tip, small, swatch, title};
use crate::cost;
use crate::format;
use crate::gui::state::WindowState;
use crate::gui::theme::Theme;
use crate::sessions::TokenTotals;
use crate::sessions::usage::{DayUsage, Usage};
use crate::settings::Settings;
use crate::usage_table;

const BAR_HEIGHT: f32 = 64.0;
const WIDEST_BAR: f32 = 56.0;
const CODEX_OPACITY: f32 = 0.55;
/// Below this a day has only room for its name. The number is in the tooltip.
const WIDTH_FOR_NUMBERS: f32 = 480.0;

pub fn render(state: &WindowState, look: &Look) -> Div {
    let theme = &look.theme;
    let panel =
        div().flex_none().p(px(12.)).flex().flex_col().gap(px(12.)).border_t_1().border_color(theme.border);
    let Some(usage) = &state.usage else {
        return panel.child(small("Adding up the last 7 days", theme));
    };
    let most = usage.iter().map(|day| new_tokens(day.total())).max().unwrap_or(0);
    let days =
        usage.iter().enumerate().map(|(index, day)| day_column(index, day, most, &state.settings, look));
    panel.child(heading(usage, &state.settings, look)).child(div().flex().gap(px(12.)).children(days))
}

fn codex_color(theme: &Theme) -> Hsla {
    theme.muted.opacity(CODEX_OPACITY)
}

fn new_tokens(tokens: TokenTotals) -> u64 {
    tokens.input.saturating_add(tokens.output)
}

fn heading(usage: &Usage, settings: &Settings, look: &Look) -> Div {
    let theme = &look.theme;
    let sum = usage_table::sum(usage);
    let cost = cost::estimate(&sum.models, settings).map(|cost| format!(", about {}", cost.text(settings)));
    let tokens = format::token_count(new_tokens(sum.total()));
    let text = format!("{tokens} new tokens{}, closed sessions included", cost.unwrap_or_default());
    let entry = |color, name| {
        div().flex_none().flex().items_center().gap(px(4.)).child(swatch(color)).child(small(name, theme))
    };
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .child(title("Last 7 days").flex_none())
        .child(small(text, theme).flex_1().min_w_0())
        .child(entry(theme.accent, "Claude Code"))
        .child(entry(codex_color(theme), "Codex"))
}

fn day_column(index: usize, day: &DayUsage, most: u64, settings: &Settings, look: &Look) -> Stateful<Div> {
    let theme = &look.theme;
    let share = |tokens: TokenTotals| relative(new_tokens(tokens) as f32 / most.max(1) as f32);
    let bar = div()
        .h(px(BAR_HEIGHT))
        .w_full()
        .flex()
        .flex_col()
        .justify_end()
        .border_b_1()
        .border_color(theme.border)
        .child(div().max_w(px(WIDEST_BAR)).h(share(day.codex)).bg(codex_color(theme)))
        .child(div().max_w(px(WIDEST_BAR)).h(share(day.claude)).bg(theme.accent));
    let name = day.date.strftime("%a").to_string();
    let has_number = look.layout.list_width >= WIDTH_FOR_NUMBERS;
    div()
        .id(("day", index))
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(4.))
        .tooltip(Tip::new(explanation(day, settings)).show(theme))
        .child(bar)
        .child(
            div()
                .flex()
                .gap(px(8.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_size(SMALL_SIZE)
                .child(div().text_color(theme.muted).child(name))
                .when(has_number, |line| {
                    let number = format::token_count(new_tokens(day.total()));
                    line.child(div().font_weight(FontWeight::SEMIBOLD).child(number))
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
