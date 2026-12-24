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
    pub accent: Hsla,
    pub success: Hsla,
    pub warning: Hsla,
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
            background: rgb(0xf7f8fa).into(),
            surface: rgb(0xffffff).into(),
            border: rgb(0xe4e7ec).into(),
            text: rgb(0x1a1d23).into(),
            secondary_text: rgb(0x667085).into(),
            accent: rgb(0x3b6ff5).into(),
            success: rgb(0x16a34a).into(),
            warning: rgb(0xd97706).into(),
            error: rgb(0xdc2626).into(),
        }
    }

    fn dark() -> Self {
        Self {
            background: rgb(0x15171c).into(),
            surface: rgb(0x1d2027).into(),
            border: rgb(0x2c313b).into(),
            text: rgb(0xe8eaed).into(),
            secondary_text: rgb(0x98a1b0).into(),
            accent: rgb(0x6c93ff).into(),
            success: rgb(0x4ade80).into(),
            warning: rgb(0xfbbf24).into(),
            error: rgb(0xf87171).into(),
        }
    }
}
