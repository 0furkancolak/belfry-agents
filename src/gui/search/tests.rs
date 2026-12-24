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
    search.delete_last();
    assert_eq!(search.text(), "sit");
    search.clear();
    search.delete_last();
    assert_eq!(search.text(), "");
}

#[test]
fn composed_text_is_replaced_until_it_is_finished() {
    let mut search = typed("😀");
    search.insert(None, "ni", Typing::Composing);
    assert_eq!((search.marked_utf16(), search.length_utf16()), (Some(2..4), 4));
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
