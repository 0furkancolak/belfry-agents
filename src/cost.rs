//! Estimated cost with the prices from the settings.

#[cfg(test)]
mod tests;

use crate::sessions::ModelTokens;
use crate::settings::{Price, Settings};

const MILLION: f64 = 1e6;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cost {
    pub amount: f64,
    /// False when a model without a price was used, so the real cost is higher.
    pub is_complete: bool,
}

/// `None` when none of the models has a price.
pub fn estimate<'a>(models: impl IntoIterator<Item = &'a ModelTokens>, settings: &Settings) -> Option<Cost> {
    let mut amount = None;
    let mut is_complete = true;
    for used in models {
        match price_of(used.model.as_deref(), settings) {
            Some(price) => *amount.get_or_insert(0.0) += cost_at(price, used),
            None => is_complete = false,
        }
    }
    Some(Cost { amount: amount?, is_complete })
}

/// The longest matching beginning wins, so one entry can cover all dated versions of a model.
fn price_of<'a>(model: Option<&str>, settings: &'a Settings) -> Option<&'a Price> {
    let model = model?;
    let matching = settings.prices_per_million_tokens.iter().filter(|(name, _)| model.starts_with(*name));
    matching.max_by_key(|(name, _)| name.len()).map(|(_, price)| price)
}

fn cost_at(price: &Price, used: &ModelTokens) -> f64 {
    let tokens = used.tokens;
    let parts = [(tokens.input, price.input), (tokens.cached, price.cached), (tokens.output, price.output)];
    parts.iter().map(|(count, price)| *count as f64 / MILLION * price).sum()
}

impl Cost {
    /// A plus sign says that the amount is only a part.
    pub fn text(&self, settings: &Settings) -> String {
        let mark = if self.is_complete { "" } else { "+" };
        format!("{:.2}{mark} {}", self.amount, settings.currency).trim_end().to_owned()
    }
}
