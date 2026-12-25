use super::*;

fn day(date: &str, output: u64) -> DayUsage {
    let tokens = TokenTotals { input: 1, cached: 2, output };
    DayUsage {
        date: date.parse().unwrap(),
        claude: tokens,
        codex: TokenTotals::default(),
        models: vec![ModelTokens { model: Some("m".into()), tokens }],
    }
}

#[test]
fn ends_with_the_sum_of_all_days() {
    let lines = lines(&vec![day("2026-06-09", 10), day("2026-06-10", 5)], &Settings::default());
    assert_eq!(lines[1], ["2026-06-09", "1", "2", "10", "13", "0", UNKNOWN]);
    assert_eq!(lines[3], ["2 days", "2", "4", "15", "21", "0", UNKNOWN]);
}
