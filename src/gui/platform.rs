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

/// The first one that is installed is used.
#[cfg(target_os = "linux")]
const INTERFACE_FONTS: [&str; 5] = ["Inter", "Noto Sans", "DejaVu Sans", "Liberation Sans", "Ubuntu"];
#[cfg(target_os = "linux")]
const PATH_FONTS: [&str; 4] = ["DejaVu Sans Mono", "Noto Sans Mono", "Liberation Mono", "Ubuntu Mono"];

/// GPUI's name for the font of the system interface.
#[cfg(not(target_os = "linux"))]
const INTERFACE_FONTS: [&str; 1] = [".SystemUIFont"];
#[cfg(not(target_os = "linux"))]
const PATH_FONTS: [&str; 1] = ["Menlo"];

pub fn interface_font(installed: &[String]) -> &'static str {
    first_installed(&INTERFACE_FONTS, installed)
}

pub fn path_font(installed: &[String]) -> &'static str {
    first_installed(&PATH_FONTS, installed)
}

fn first_installed(wanted: &'static [&'static str], installed: &[String]) -> &'static str {
    let is_installed = |name: &&&str| installed.iter().any(|other| other == *name);
    wanted.iter().find(is_installed).unwrap_or(&wanted[0])
}
