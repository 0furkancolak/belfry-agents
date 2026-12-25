//! Table content for one line per day.

#[cfg(test)]
mod tests;

use crate::cost;
use crate::format::{self, UNKNOWN};
use crate::sessions::usage::{DayUsage, Usage};
use crate::sessions::{ModelTokens, TokenTotals};
use crate::settings::Settings;
use crate::table::Side;

const TITLES: [&str; 7] = ["DAY", "INPUT", "CACHED", "OUTPUT", "CLAUDE", "CODEX", "COST"];
pub const SIDES: [Side; TITLES.len()] =
    [Side::Left, Side::Right, Side::Right, Side::Right, Side::Right, Side::Right, Side::Right];

/// The titles, one line for each day, and the sum of all days.
pub fn lines(usage: &Usage, settings: &Settings) -> Vec<Vec<String>> {
    let days = usage.iter().map(|day| line(day.date.to_string(), day, settings));
    let sum = line(format!("{} days", usage.len()), &sum(usage), settings);
    std::iter::once(TITLES.map(str::to_owned).to_vec()).chain(days).chain([sum]).collect()
}

/// All days as one. Its date has no meaning.
pub fn sum(usage: &Usage) -> DayUsage {
    let empty = DayUsage {
        date: Default::default(),
        claude: TokenTotals::default(),
        codex: TokenTotals::default(),
        models: Vec::new(),
    };
    usage.iter().fold(empty, |sum, day| DayUsage {
        claude: sum.claude.plus(day.claude),
        codex: sum.codex.plus(day.codex),
        models: [&sum.models[..], &day.models[..]].concat(),
        ..sum
    })
}

fn line(name: String, day: &DayUsage, settings: &Settings) -> Vec<String> {
    let total = day.total();
    let counts = [total.input, total.cached, total.output, day.claude.sum(), day.codex.sum()];
    let mut cells = vec![name];
    cells.extend(counts.map(format::token_count));
    cells.push(cost_text(&day.models, settings));
    cells
}

fn cost_text(models: &[ModelTokens], settings: &Settings) -> String {
    let estimate = cost::estimate(models, settings);
    estimate.map_or_else(|| UNKNOWN.to_owned(), |cost| cost.text(settings))
}
