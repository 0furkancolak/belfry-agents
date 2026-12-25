use super::*;

#[test]
fn a_large_window_shows_everything() {
    let expected = Layout {
        list: ListStyle::AllColumns,
        list_width: 880.0,
        filters: FilterStyle::Full,
        summary: SummaryStyle::Full,
        details: DetailsPlace::Beside,
        usage: UsagePanel::Shown,
    };
    assert_eq!(Layout::for_window(1200.0, 760.0, Expansion::Open), expected);
    assert_eq!(Layout::for_window(1200.0, 760.0, Expansion::Closed).list_width, 1200.0);
}

#[test]
fn a_narrow_window_stacks_and_a_low_one_leaves_room_for_the_list() {
    let narrow = Layout::for_window(500.0, 700.0, Expansion::Closed);
    assert_eq!((narrow.list, narrow.filters), (ListStyle::Stacked, FilterStyle::StatesOnly));
    assert_eq!((narrow.summary, narrow.usage), (SummaryStyle::Short, UsagePanel::Shown));
    let smallest = Layout::for_window(400.0, 300.0, Expansion::Closed);
    assert_eq!((smallest.summary, smallest.usage), (SummaryStyle::Hidden, UsagePanel::Hidden));
}

#[test]
fn the_summary_is_shorter_when_the_details_take_its_width() {
    let summary = |details| Layout::for_window(1000.0, 700.0, details).summary;
    assert_eq!(summary(Expansion::Closed), SummaryStyle::Full);
    assert_eq!(summary(Expansion::Open), SummaryStyle::Short);
}

#[test]
fn details_take_the_room_that_there_is() {
    let open = |width, height| Layout::for_window(width, height, Expansion::Open);
    assert_eq!(
        (open(500.0, 700.0).details, open(500.0, 700.0).usage),
        (DetailsPlace::Below, UsagePanel::Hidden)
    );
    assert_eq!(open(400.0, 300.0).details, DetailsPlace::InsteadOfList);
}
