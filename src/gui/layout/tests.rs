use super::*;

#[test]
fn details_move_below_the_list_and_then_disappear() {
    let place = |width, height| Layout::for_window(width, height).details;
    assert_eq!(place(1200.0, 760.0), DetailPlace::Side);
    assert_eq!(place(700.0, 500.0), DetailPlace::Bottom);
    assert_eq!(place(480.0, 700.0), DetailPlace::BottomTokens);
    assert_eq!(place(1200.0, 300.0), DetailPlace::Hidden);
}

#[test]
fn a_small_window_keeps_the_memory_card_and_the_buttons() {
    let small = Layout::for_window(400.0, 300.0);
    assert_eq!((small.cards, small.toolbar), (CardChoice::MemoryOnly, ToolbarStyle::IconsOnly));
    let narrow = Layout::for_window(700.0, 500.0);
    assert_eq!((narrow.cards, narrow.toolbar), (CardChoice::Compact, ToolbarStyle::Icons));
    let large = Layout::for_window(1200.0, 760.0);
    assert_eq!((large.cards, large.toolbar), (CardChoice::All, ToolbarStyle::Full));
}
