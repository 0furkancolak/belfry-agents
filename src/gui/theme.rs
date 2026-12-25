//! Colours of the window.

use gpui::{Hsla, WindowAppearance, rgb};

use super::state::ThemeChoice;

const SELECTED_OPACITY: f32 = 0.12;
const HOVERED_OPACITY: f32 = 0.05;
const PRESSED_OPACITY: f32 = 0.10;

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub background: Hsla,
    pub surface: Hsla,
    pub border: Hsla,
    pub text: Hsla,
    pub secondary_text: Hsla,
    /// Tokens, and what can be operated.
    pub accent: Hsla,
    pub working: Hsla,
    pub waiting: Hsla,
    pub idle: Hsla,
    pub error: Hsla,
}

impl Theme {
    pub fn choose(choice: ThemeChoice, system: WindowAppearance) -> Self {
        match (choice, system) {
            (ThemeChoice::Light, _) => Self::light(),
            (ThemeChoice::Dark, _) => Self::dark(),
            (ThemeChoice::Automatic, WindowAppearance::Dark | WindowAppearance::VibrantDark) => Self::dark(),
            (ThemeChoice::Automatic, _) => Self::light(),
        }
    }

    pub fn selected(&self) -> Hsla {
        self.accent.opacity(SELECTED_OPACITY)
    }

    pub fn hovered(&self) -> Hsla {
        self.text.opacity(HOVERED_OPACITY)
    }

    pub fn pressed(&self) -> Hsla {
        self.text.opacity(PRESSED_OPACITY)
    }

    fn light() -> Self {
        Self {
            background: rgb(0xeef2f9).into(),
            surface: rgb(0xffffff).into(),
            border: rgb(0xd5ddec).into(),
            text: rgb(0x0f1b33).into(),
            secondary_text: rgb(0x53627f).into(),
            accent: rgb(0x2f6bd8).into(),
            working: rgb(0x0a7a5d).into(),
            waiting: rgb(0xc93a22).into(),
            idle: rgb(0x66758f).into(),
            error: rgb(0xc0262d).into(),
        }
    }

    fn dark() -> Self {
        Self {
            background: rgb(0x0b1220).into(),
            surface: rgb(0x111a2e).into(),
            border: rgb(0x22304f).into(),
            text: rgb(0xe6ecf7).into(),
            secondary_text: rgb(0x93a2c0).into(),
            accent: rgb(0x6aa5ff).into(),
            working: rgb(0x2fd3a5).into(),
            waiting: rgb(0xff8a75).into(),
            idle: rgb(0x7587a8).into(),
            error: rgb(0xff6b6b).into(),
        }
    }
}
