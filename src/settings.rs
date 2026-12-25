//! Optional settings of the user: prices and alerts. The program never writes this file.

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;

const MAX_BYTES: u64 = 64 * 1024;
const MAX_CURRENCY_LENGTH: usize = 8;
const RELATIVE_PATH: &str = "belfry-agents/settings.json";

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    /// Shown behind every amount.
    pub currency: String,
    /// By model name or its beginning. There are no built-in prices, because they change.
    pub prices_per_million_tokens: BTreeMap<String, Price>,
    pub alerts: AlertSettings,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Price {
    pub input: f64,
    pub cached: f64,
    pub output: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AlertSettings {
    pub idle_minutes: Option<u32>,
    /// All tokens of one session.
    pub session_tokens: Option<u64>,
    /// Also as notifications of the system, while the window is open.
    pub notifications: bool,
}

impl AlertSettings {
    pub fn idle_after(&self) -> Option<Duration> {
        self.idle_minutes.map(|minutes| Duration::from_secs(u64::from(minutes) * 60))
    }
}

impl Settings {
    /// A missing file means that nothing was set.
    pub fn load() -> io::Result<Self> {
        let Some(path) = default_path() else { return Ok(Self::default()) };
        Self::read(&path).map_err(|error| io::Error::other(format!("{}: {error}", path.display())))
    }

    fn read(path: &Path) -> io::Result<Self> {
        let file = match File::open(path) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            file => file?,
        };
        let mut text = String::new();
        file.take(MAX_BYTES + 1).read_to_string(&mut text)?;
        if text.len() as u64 > MAX_BYTES {
            return Err(io::Error::other("the file is too large"));
        }
        let settings: Self = serde_json::from_str(&text)?;
        settings.check().map_err(io::Error::other)?;
        Ok(settings)
    }

    fn check(&self) -> Result<(), &'static str> {
        let is_price = |price: &f64| price.is_finite() && *price >= 0.0;
        let prices = self.prices_per_million_tokens.values();
        if !prices.flat_map(|price| [price.input, price.cached, price.output]).all(|price| is_price(&price)) {
            return Err("prices must not be negative");
        }
        let is_short = self.currency.chars().count() <= MAX_CURRENCY_LENGTH;
        if !is_short || self.currency.chars().any(char::is_control) {
            return Err("the currency must have at most 8 characters");
        }
        if self.alerts.idle_minutes == Some(0) || self.alerts.session_tokens == Some(0) {
            return Err("alert limits must be at least 1");
        }
        Ok(())
    }
}

fn default_path() -> Option<PathBuf> {
    let configured = std::env::var_os("XDG_CONFIG_HOME").filter(|value| !value.is_empty());
    let folder = configured.map(PathBuf::from).or_else(|| Some(std::env::home_dir()?.join(".config")))?;
    Some(folder.join(RELATIVE_PATH))
}
