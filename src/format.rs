//! Turns values into short text.

#[cfg(test)]
mod tests;

use std::path::{MAIN_SEPARATOR, Path, is_separator};
use std::time::{Duration, SystemTime};

pub const UNKNOWN: &str = "unknown";

const MEBIBYTE: f64 = 1024.0 * 1024.0;
const GIBIBYTE: f64 = 1024.0 * MEBIBYTE;

const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;

pub fn bytes(count: u64) -> String {
    let count = count as f64;
    if count < GIBIBYTE {
        format!("{:.0} MiB", count / MEBIBYTE)
    } else {
        format!("{:.1} GiB", count / GIBIBYTE)
    }
}

pub fn token_count(count: u64) -> String {
    match count {
        0..1_000 => count.to_string(),
        1_000..1_000_000 => format!("{:.1}k", count as f64 / 1e3),
        _ => format!("{:.1}M", count as f64 / 1e6),
    }
}

pub fn duration(duration: Duration) -> String {
    let seconds = duration.as_secs();
    match seconds {
        0..MINUTE => format!("{seconds}s"),
        MINUTE..HOUR => format!("{}m {:02}s", seconds / MINUTE, seconds % MINUTE),
        HOUR..DAY => format!("{}h {:02}m", seconds / HOUR, seconds % HOUR / MINUTE),
        _ => format!("{}d {:02}h", seconds / DAY, seconds % DAY / HOUR),
    }
}

/// A time slightly in the future, from another clock, counts as now.
pub fn time_ago(time: SystemTime, now: SystemTime) -> String {
    format!("{} ago", duration(now.duration_since(time).unwrap_or_default()))
}

/// The name of the folder itself.
pub fn last_part(folder: &str) -> &str {
    folder
        .trim_end_matches(is_separator)
        .rsplit(is_separator)
        .next()
        .filter(|name| !name.is_empty())
        .unwrap_or(folder)
}

/// Shortens the home folder to `~` and hides characters that could control the terminal.
pub fn folder(path: &Path, home: Option<&Path>) -> String {
    let below_home = home.and_then(|home| path.strip_prefix(home).ok());
    let text = match below_home {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_owned(),
        Some(rest) => format!("~{MAIN_SEPARATOR}{}", rest.display()),
        None => path.display().to_string(),
    };
    text.chars().map(|character| if character.is_control() { '?' } else { character }).collect()
}
