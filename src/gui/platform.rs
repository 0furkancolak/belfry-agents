//! Differences between Linux and macOS.

/// Without a display server GPUI would run on invisibly instead of reporting an error.
#[cfg(target_os = "linux")]
pub fn has_display() -> bool {
    ["WAYLAND_DISPLAY", "DISPLAY"]
        .iter()
        .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
}

#[cfg(not(target_os = "linux"))]
pub fn has_display() -> bool {
    true
}
