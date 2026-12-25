//! The agents as CSV, for spreadsheets. Unknown values are empty.

#[cfg(test)]
mod tests;

use crate::cost;
use crate::monitor::{Row, Snapshot};
use crate::settings::Settings;
use crate::status::Status;
use crate::table;

const TITLES: [&str; 15] = [
    "tool",
    "pid",
    "status",
    "folder",
    "memory_bytes",
    "cpu_percent",
    "running_seconds",
    "session_guessed",
    "input_tokens",
    "cached_tokens",
    "output_tokens",
    "subagent_tokens",
    "models",
    "estimated_cost",
    "last_activity",
];

pub fn render(snapshot: &Snapshot, settings: &Settings) -> String {
    let titles = TITLES.map(str::to_owned);
    let rows = snapshot.rows.iter().map(|row| cells(row, snapshot, settings));
    let lines: Vec<String> =
        std::iter::once(titles).chain(rows).map(|cells| cells.map(|cell| quoted(&cell)).join(",")).collect();
    lines.join("\r\n")
}

fn cells(row: &Row, snapshot: &Snapshot, settings: &Settings) -> [String; TITLES.len()] {
    let agent = &row.agent;
    let session = row.session.as_ref();
    let tokens = session.and_then(|session| session.tokens).map(|tokens| tokens.total());
    let models = session.map(|session| &session.models[..]).unwrap_or_default();
    let names: Vec<&str> = models.iter().filter_map(|used| used.model.as_deref()).collect();
    let last_activity = session.and_then(|session| session.last_activity);
    [
        table::tool_name(agent.tool).to_owned(),
        agent.pid.to_string(),
        Status::of(row, snapshot.taken_at).name().to_owned(),
        optional(agent.folder.as_ref().map(|folder| folder.display())),
        agent.memory_bytes.to_string(),
        format!("{:.1}", agent.cpu_percent),
        agent.running_time.as_secs().to_string(),
        optional(session.map(|_| row.is_guessed())),
        optional(tokens.map(|tokens| tokens.input)),
        optional(tokens.map(|tokens| tokens.cached)),
        optional(tokens.map(|tokens| tokens.output)),
        optional(row.subagent_tokens().map(|tokens| tokens.sum())),
        names.join(" "),
        optional(cost::estimate(models, settings).map(|cost| cost.text(settings))),
        optional(last_activity.map(humantime::format_rfc3339_seconds)),
    ]
}

fn optional(value: Option<impl ToString>) -> String {
    value.map(|value| value.to_string()).unwrap_or_default()
}

/// Spreadsheets run text that starts like a formula, and a folder can have any name.
fn quoted(cell: &str) -> String {
    let guard = if cell.starts_with(['=', '+', '-', '@', '\t', '\r']) { "'" } else { "" };
    if guard.is_empty() && !cell.contains(['"', ',', '\n', '\r']) {
        return cell.to_owned();
    }
    format!("\"{guard}{}\"", cell.replace('"', "\"\""))
}
