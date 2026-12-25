use super::*;

fn time(text: &str) -> SystemTime {
    humantime::parse_rfc3339(text).unwrap()
}

fn axis() -> Axis {
    Axis { range: TimeRange::TwoHours, now: time("2026-03-04T12:00:00Z") }
}

fn span(start: &str, end: &str) -> Span {
    let at = |clock: &str| time(&format!("2026-03-04T{clock}:00Z"));
    Span { start: at(start), end: at(end) }
}

#[test]
fn blocks_are_cut_at_the_edges() {
    let block = |start, end| axis().block(span(start, end)).map(|block| (block.start, block.end));
    assert_eq!(block("11:00", "11:30"), Some((0.5, 0.75)));
    assert_eq!(block("08:00", "11:00"), Some((0.0, 0.5)));
    assert_eq!(block("11:00", "13:00"), Some((0.5, 1.0)));
    assert_eq!(block("08:00", "09:59"), None);
}

#[test]
fn minutes_of_one_bar_are_summed() {
    let minute = |clock: &str, new_tokens| TokenMinute { start: span(clock, clock).start, new_tokens };
    let minutes = [minute("09:00", 9), minute("11:00", 1), minute("11:01", 2), minute("11:02", 4)];
    let bars = axis().token_bars(&minutes);
    assert_eq!(bars.iter().map(|bar| bar.new_tokens).collect::<Vec<_>>(), [3, 4]);
    assert_eq!(bars[0].place.start, 0.5);
}

fn labels(width: f32, zone: &TimeZone) -> Vec<String> {
    axis().ticks(width, zone).into_iter().map(|tick| tick.label).collect()
}

#[test]
fn ticks_are_whole_local_times_and_fit_the_width() {
    assert_eq!(labels(300.0, &TimeZone::UTC), ["10:00", "10:30", "11:00", "11:30", "12:00"]);
    assert_eq!(labels(140.0, &TimeZone::UTC), ["10:00", "11:00", "12:00"]);
    assert_eq!(labels(60.0, &TimeZone::UTC), Vec::<String>::new());
    let half_hour_off = TimeZone::fixed(jiff::tz::Offset::from_seconds(5 * 3600 + 1800).unwrap());
    assert_eq!(labels(140.0, &half_hour_off), ["16:00", "17:00"]);
}

#[test]
fn ranges_go_round() {
    let last = TimeRange::ALL.iter().fold(TimeRange::Day, |range, expected| {
        assert_eq!(range.next(), *expected);
        *expected
    });
    assert_eq!(last, TimeRange::Day);
}
