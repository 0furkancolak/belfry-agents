use super::*;

fn at(seconds: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_000_000 + seconds)
}

fn spans(log: &ActivityLog) -> Vec<(u64, u64)> {
    let seconds = |time: SystemTime| time.duration_since(at(0)).unwrap().as_secs();
    log.spans.iter().map(|span| (seconds(span.start), seconds(span.end))).collect()
}

#[test]
fn a_pause_counts_as_work_only_during_the_turn_of_the_agent() {
    let mut log = ActivityLog::default();
    log.saw_line(at(0));
    log.set_turn(Turn::Agent);
    log.saw_line(at(200));
    log.set_turn(Turn::User);
    log.saw_line(at(205));
    log.saw_line(at(400));
    assert_eq!(spans(&log), [(0, 205), (400, 400)]);
}

#[test]
fn a_very_long_silence_ends_the_span_even_at_work() {
    let mut log = ActivityLog::default();
    log.set_turn(Turn::Agent);
    log.saw_line(at(0));
    log.saw_line(at(301));
    assert_eq!(spans(&log), [(0, 0), (301, 301)]);
}

#[test]
fn lines_out_of_order_do_not_shorten_a_span() {
    let mut log = ActivityLog::default();
    [5, 9, 2].into_iter().for_each(|seconds| log.saw_line(at(seconds)));
    assert_eq!(spans(&log), [(5, 9)]);
}

#[test]
fn spans_of_several_files_are_joined() {
    let log = |start, end| {
        let mut log = ActivityLog::default();
        log.set_turn(Turn::Agent);
        [start, end].into_iter().for_each(|seconds| log.saw_line(at(seconds)));
        log
    };
    let day = VISIBLE_PAST.as_secs();
    let logs = [log(day + 50, day + 200), log(day, day + 100), log(0, 5)];
    let joined = join_spans(logs.iter());
    assert_eq!(joined, [Span { start: at(day), end: at(day + 200) }]);
}

#[test]
fn the_number_of_spans_is_limited() {
    let mut log = ActivityLog::default();
    (0..MAX_SPANS as u64 + 10).for_each(|index| log.saw_line(at(index * 100)));
    assert_eq!((log.spans.len(), spans(&log)[0].0), (MAX_SPANS, 1000));
}

#[test]
fn tokens_are_summed_per_minute_and_as_a_rate() {
    let start = UNIX_EPOCH + Duration::from_secs(600);
    let later = |seconds| start + Duration::from_secs(seconds);
    let minutes = token_minutes([(later(5), 10), (later(59), 5), (later(60), 100)].into_iter());
    assert_eq!(minutes.iter().map(|minute| minute.new_tokens).collect::<Vec<_>>(), [15, 100]);
    let activity = Activity { token_minutes: minutes, ..Activity::default() };
    assert_eq!(activity.token_rate(later(120), MINUTE * 2), 57.5);
    assert_eq!(activity.token_rate(later(120), MINUTE), 100.0);
    assert_eq!(activity.token_rate(later(9000), MINUTE), 0.0);
}
