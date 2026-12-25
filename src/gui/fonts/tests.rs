use super::*;

#[test]
fn the_first_installed_font_wins() {
    let installed = ["Second".to_string(), "Third".to_string()];
    assert_eq!(first_installed(&["First", "Second", "Third"], &installed), "Second");
}

#[test]
fn the_system_font_is_used_when_nothing_is_installed() {
    assert_eq!(first_installed(&["First"], &[]), SYSTEM_FONT);
}
