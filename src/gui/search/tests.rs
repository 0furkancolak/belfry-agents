use super::*;

fn typed(text: &str) -> SearchText {
    let mut search = SearchText::default();
    search.insert(None, text, Typing::Finished);
    search
}

#[test]
fn typed_text_is_added_and_deleted_at_the_end() {
    let mut search = typed("sit");
    search.insert(None, "é", Typing::Finished);
    assert_eq!(search.text(), "sité");
    search.delete(Motion::Left);
    assert_eq!(search.text(), "sit");
    search.clear();
    search.delete(Motion::Left);
    assert_eq!(search.text(), "");
}

#[test]
fn composed_text_is_replaced_until_it_is_finished() {
    let mut search = typed("😀");
    search.insert(None, "ni", Typing::Composing);
    assert_eq!((search.marked_utf16(), search.utf16_at(99)), (Some(2..4), 4));
    search.insert(None, "日", Typing::Finished);
    assert_eq!((search.text(), search.marked_utf16()), ("😀日", None));
}

#[test]
fn ranges_outside_the_text_are_harmless() {
    let mut search = typed("a😀b");
    assert_eq!(search.slice_utf16(&(1..3)), "😀");
    assert_eq!(search.slice_utf16(&(2..99)), "b");
    let backwards = Range { start: 4, end: 1 };
    assert_eq!(search.slice_utf16(&backwards), "");
    search.insert(Some(50..60), "c", Typing::Finished);
    assert_eq!(search.text(), "a😀bc");
}

#[test]
fn length_is_limited_and_control_characters_are_dropped() {
    let mut search = typed(&"x".repeat(500));
    search.insert(None, "y", Typing::Finished);
    assert_eq!(search.text(), "x".repeat(MAX_CHARACTERS));
    assert_eq!(typed("a\nb\u{1b}").text(), "ab");
}

#[test]
fn caret_moves_by_whole_characters_and_edits_in_the_middle() {
    let mut search = typed("a\u{1f600}b");
    search.move_caret(Motion::Left, Selecting::Drop);
    search.move_caret(Motion::Left, Selecting::Drop);
    search.insert(None, "x", Typing::Finished);
    assert_eq!((search.text(), search.caret()), ("ax\u{1f600}b", 2));
    search.delete(Motion::Right);
    assert_eq!(search.text(), "axb");
    search.move_caret(Motion::Start, Selecting::Drop);
    search.delete(Motion::Left);
    assert_eq!((search.text(), search.caret()), ("axb", 0));
}

#[test]
fn typing_replaces_the_selection() {
    let mut search = typed("abcd");
    search.move_caret(Motion::Left, Selecting::Extend);
    search.move_caret(Motion::Left, Selecting::Extend);
    assert_eq!((search.selected_text(), search.is_caret_at_selection_start()), ("cd", true));
    search.insert(None, "x", Typing::Finished);
    assert_eq!((search.text(), search.selection()), ("abx", 3..3));
    search.select_all();
    assert_eq!(search.selection_utf16(), 0..3);
    search.move_caret(Motion::Left, Selecting::Drop);
    assert_eq!(search.selection(), 0..0);
}
