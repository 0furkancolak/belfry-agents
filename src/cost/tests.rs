use super::*;
use crate::sessions::TokenTotals;

fn used(model: Option<&str>) -> ModelTokens {
    let tokens = TokenTotals { input: 1_000_000, cached: 2_000_000, output: 500_000 };
    ModelTokens { model: model.map(Into::into), tokens }
}

fn settings() -> Settings {
    let price = |input| Price { input, cached: 0.5, output: 10.0 };
    let prices = [("big".to_owned(), price(100.0)), ("big-new".to_owned(), price(3.0))];
    Settings { currency: "USD".to_owned(), prices_per_million_tokens: prices.into(), ..Settings::default() }
}

#[test]
fn the_most_exact_price_is_used() {
    let cost = estimate(&[used(Some("big-new-2026"))], &settings()).unwrap();
    assert_eq!((cost.amount, cost.text(&settings())), (9.0, "9.00 USD".to_owned()));
}

#[test]
fn models_without_a_price_make_the_estimate_incomplete() {
    let cost = estimate(&[used(Some("big-new")), used(Some("other")), used(None)], &settings()).unwrap();
    assert_eq!(cost.text(&settings()), "9.00+ USD");
}

#[test]
fn without_any_price_there_is_no_estimate() {
    assert_eq!(estimate(&[used(Some("other"))], &settings()), None);
    assert_eq!(estimate(&[used(Some("big"))], &Settings::default()), None);
    assert_eq!(estimate(&[], &settings()), None);
}
