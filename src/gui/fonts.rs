//! Picks the fonts of the window.

#[cfg(not(target_os = "linux"))]
const TEXT: [&str; 1] = [SYSTEM_FONT];
#[cfg(target_os = "linux")]
const TEXT: [&str; 4] = ["Inter", "Noto Sans", "Cantarell", "DejaVu Sans"];

#[cfg(target_os = "macos")]
const MONOSPACE: [&str; 1] = ["Menlo"];
#[cfg(windows)]
const MONOSPACE: [&str; 1] = ["Consolas"];
#[cfg(target_os = "linux")]
const MONOSPACE: [&str; 3] = ["DejaVu Sans Mono", "Noto Sans Mono", "Liberation Mono"];

/// The library replaces this name with the font of the system.
const SYSTEM_FONT: &str = ".SystemUIFont";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fonts {
    pub text: &'static str,
    /// For paths.
    pub monospace: &'static str,
}

impl Fonts {
    pub fn choose(installed: &[String]) -> Self {
        Self { text: first_installed(&TEXT, installed), monospace: first_installed(&MONOSPACE, installed) }
    }
}

fn first_installed(wanted: &[&'static str], installed: &[String]) -> &'static str {
    wanted.iter().copied().find(|name| installed.iter().any(|font| font == name)).unwrap_or(SYSTEM_FONT)
}

#[cfg(test)]
mod tests;
