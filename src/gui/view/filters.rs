//! Which agents are listed, and how much of the past their activity covers.

use gpui::{Context, Div, FontWeight, div, prelude::*, px};

use super::widgets::{BAR_HEIGHT, Choice, Tip, choice, small};
use super::{Look, MonitorView};
use crate::agents::Tool;
use crate::gui::layout::FilterStyle;
use crate::gui::state::WindowState;
use crate::gui::timeline::TimeRange;
use crate::status::Status;

pub fn render(state: &WindowState, look: &Look, cx: &mut Context<MonitorView>) -> Div {
    let theme = &look.theme;
    let group = || div().flex().flex_none().items_center().gap(px(4.));
    let bar = div()
        .flex_none()
        .h(BAR_HEIGHT)
        .px(px(8.))
        .flex()
        .items_center()
        .gap(px(24.))
        .overflow_hidden()
        .border_b_1()
        .border_color(theme.border)
        .bg(theme.window)
        .child(group().children(states(state, look, cx)));
    match look.layout.filters {
        FilterStyle::StatesOnly => bar,
        FilterStyle::Full => bar
            .child(div().flex_1())
            .child(group().child(small("Program", theme)).children(programs(state, look, cx)))
            .child(group().child(small("Activity of the last", theme)).children(ranges(state, look, cx))),
    }
}

fn states(state: &WindowState, look: &Look, cx: &mut Context<MonitorView>) -> Vec<gpui::Stateful<Div>> {
    let theme = &look.theme;
    let chosen = state.filter().status;
    let all = state.snapshot().map_or(0, |snapshot| snapshot.rows.len());
    let everything = choice("all-states", format!("All {all}"), Choice::when(chosen.is_none()), theme)
        .tooltip(Tip::new("Agents in every state").with_shortcut("F".to_owned()).show(theme))
        .on_click(cx.listener(|view, _, _, cx| {
            view.change(|state| state.change_filter(|filter| filter.status = None), cx);
        }));
    let is_shown = |status: &Status| state.count(*status) > 0 || chosen == Some(*status);
    let mut choices = vec![everything];
    for status in Status::ALL.into_iter().filter(is_shown) {
        let label = format!("{} {}", state_name(status), state.count(status));
        let choice = choice(status.name(), label, Choice::when(chosen == Some(status)), theme)
            .when(status == Status::Waiting, |choice| {
                choice.text_color(theme.warning).font_weight(FontWeight::SEMIBOLD)
            })
            .tooltip(Tip::new(explanation(status)).show(theme))
            .on_click(
                cx.listener(move |view, _, _, cx| view.change(|state| state.toggle_status(status), cx)),
            );
        choices.push(choice);
    }
    choices
}

pub fn state_name(status: Status) -> &'static str {
    match status {
        Status::Working => "Working",
        Status::Waiting => "Waiting",
        Status::Idle => "Idle",
        Status::Unknown => "Unknown",
    }
}

pub fn explanation(status: Status) -> &'static str {
    match status {
        Status::Working => "A guess: lines were written in the last minute, or the CPU is busy.",
        Status::Waiting => {
            "A guess: the last answer is finished, or nothing happens. The agent may wait for you or for a \
             permission."
        }
        Status::Idle => "Nothing was written for 15 minutes.",
        Status::Unknown => "No session was found for certain, so nothing is known.",
    }
}

fn programs(
    state: &WindowState,
    look: &Look,
    cx: &mut Context<MonitorView>,
) -> [impl IntoElement + use<>; 3] {
    let programs = [("All", None), ("Claude Code", Some(Tool::Claude)), ("Codex", Some(Tool::Codex))];
    programs.map(|(name, tool)| {
        choice(name, name, Choice::when(state.filter().tool == tool), &look.theme)
            .tooltip(Tip::new("Choose a program").with_shortcut("A".to_owned()).show(&look.theme))
            .on_click(cx.listener(move |view, _, _, cx| {
                view.change(|state| state.change_filter(|filter| filter.tool = tool), cx);
            }))
    })
}

fn ranges(state: &WindowState, look: &Look, cx: &mut Context<MonitorView>) -> [impl IntoElement + use<>; 4] {
    TimeRange::ALL.map(|range| {
        choice(range.name(), range.name(), Choice::when(state.range == range), &look.theme)
            .tooltip(
                Tip::new("How much of the past is shown").with_shortcut("Z".to_owned()).show(&look.theme),
            )
            .on_click(cx.listener(move |view, _, _, cx| view.change(|state| state.range = range, cx)))
    })
}
