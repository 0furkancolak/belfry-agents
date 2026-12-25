//! The commands of the menus and their shortcuts, in one table.

use gpui::{Action, KeyBinding};

use super::{
    ChangeTheme, ChangeTimeRange, CloseWindow, CopyFolder, ExportCsv, FocusSearch, Quit, ShowFolder,
    ShowNextTool, ToggleDetails, ToggleFolder, ToggleGrouping, ToggleMiniWindow,
};

/// A shortcut with the main modifier: Command on macOS, Control elsewhere.
#[cfg(target_os = "macos")]
macro_rules! with_main {
    ($key:literal) => {
        concat!("cmd-", $key)
    };
}
#[cfg(not(target_os = "macos"))]
macro_rules! with_main {
    ($key:literal) => {
        concat!("ctrl-", $key)
    };
}

// After the macro, because a macro is only known below its definition.
#[cfg(test)]
mod tests;

pub const SEARCH_SHORTCUT: &str = with_main!("f");
pub const REVEAL_LABEL: &str = if cfg!(target_os = "macos") { "Show in Finder" } else { "Show the folder" };

/// A command as menus show it.
pub struct MenuEntry {
    pub label: &'static str,
    /// In the notation of the library.
    pub shortcut: &'static str,
    pub binding: KeyBinding,
}

pub fn file_menu() -> Vec<MenuEntry> {
    vec![
        entry("Save the shown agents as CSV", with_main!("e"), ExportCsv),
        entry("Copy the folder path", with_main!("shift-c"), CopyFolder),
        entry(REVEAL_LABEL, with_main!("shift-r"), ShowFolder),
    ]
}

pub fn view_menu() -> Vec<MenuEntry> {
    vec![
        entry("Search", SEARCH_SHORTCUT, FocusSearch),
        entry("Show or hide the details", with_main!("i"), ToggleDetails),
        entry("Group by folder", with_main!("g"), ToggleGrouping),
        entry("Only the selected folder", with_main!("d"), ToggleFolder),
        entry("Next program", with_main!("p"), ShowNextTool),
        entry("Next time range", with_main!("r"), ChangeTimeRange),
        entry("Small window", with_main!("shift-m"), ToggleMiniWindow),
        entry("Change the appearance", with_main!("t"), ChangeTheme),
    ]
}

fn entry(label: &'static str, shortcut: &'static str, action: impl Action) -> MenuEntry {
    MenuEntry { label, shortcut, binding: KeyBinding::new(shortcut, action, None) }
}

/// Everything that works together with the main modifier, whatever has the focus.
pub fn shortcuts() -> Vec<KeyBinding> {
    let windows =
        [KeyBinding::new(with_main!("q"), Quit, None), KeyBinding::new(with_main!("w"), CloseWindow, None)];
    let entries = file_menu().into_iter().chain(view_menu());
    entries.map(|entry| entry.binding).chain(windows).collect()
}

/// How a shortcut is written on this system.
pub fn shortcut_label(shortcut: &str) -> String {
    let (is_shifted, key) = match shortcut.strip_prefix(with_main!("shift-")) {
        Some(key) => (true, key),
        None => (false, shortcut.trim_start_matches(with_main!(""))),
    };
    let key = key.to_uppercase();
    match (cfg!(target_os = "macos"), is_shifted) {
        (true, true) => format!("⇧⌘{key}"),
        (true, false) => format!("⌘{key}"),
        (false, true) => format!("Ctrl+Shift+{key}"),
        (false, false) => format!("Ctrl+{key}"),
    }
}
