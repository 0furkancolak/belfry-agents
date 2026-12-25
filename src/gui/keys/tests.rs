use gpui::Keystroke;

use super::*;

#[test]
fn every_shortcut_is_used_once_and_never_types_a_letter() {
    let keys: Vec<Keystroke> =
        shortcuts().iter().map(|binding| binding.keystrokes()[0].inner().clone()).collect();
    for (index, key) in keys.iter().enumerate() {
        assert!(key.modifiers.platform || key.modifiers.control, "{key:?}");
        assert!(!keys[index + 1..].contains(key), "{key:?} is used twice");
    }
}

#[test]
fn shortcuts_are_written_as_the_system_does() {
    let labels = [shortcut_label(with_main!("e")), shortcut_label(with_main!("shift-c"))];
    let expected = if cfg!(target_os = "macos") { ["⌘E", "⇧⌘C"] } else { ["Ctrl+E", "Ctrl+Shift+C"] };
    assert_eq!(labels, expected);
}
