use super::*;

#[test]
fn a_large_window_shows_everything() {
    let expected = Layout {
        lanes: LaneStyle::Wide,
        buttons: ButtonStyle::WithText,
        header: HeaderStyle::Full,
        usage: UsagePanel::Shown,
    };
    assert_eq!(Layout::for_window(1200.0, 760.0), expected);
}

#[test]
fn a_narrow_window_stacks_and_a_low_one_leaves_room_for_the_lanes() {
    let narrow = Layout::for_window(600.0, 700.0);
    assert_eq!((narrow.lanes, narrow.buttons), (LaneStyle::Stacked, ButtonStyle::IconsOnly));
    assert_eq!((narrow.header, narrow.usage), (HeaderStyle::Stacked, UsagePanel::Shown));
    let smallest = Layout::for_window(400.0, 300.0);
    assert_eq!(smallest.buttons, ButtonStyle::Fewest);
    assert_eq!((smallest.header, smallest.usage), (HeaderStyle::StatusOnly, UsagePanel::Hidden));
}
