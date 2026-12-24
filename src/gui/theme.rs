//! Colours of the window.

use gpui::{Hsla, WindowAppearance, rgb};

use super::state::ThemeChoice;

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub background: Hsla,
    pub panel: Hsla,
    pub border: Hsla,
    pub text: Hsla,
    pub quiet_text: Hsla,
    pub selected: Hsla,
    pub hovered: Hsla,
    pub accent: Hsla,
    pub memory: Hsla,
    pub warning: Hsla,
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

    fn light() -> Self {
        Self {
            background: rgb(0xffffff).into(),
            panel: rgb(0xf5f6f8).into(),
            border: rgb(0xd9dce1).into(),
            text: rgb(0x1c2026).into(),
            quiet_text: rgb(0x5d6570).into(),
            selected: rgb(0xd6e6fb).into(),
            hovered: rgb(0xeceff3).into(),
            accent: rgb(0x1a66c9).into(),
            memory: rgb(0x0f7b5f).into(),
            warning: rgb(0xb3261e).into(),
        }
    }

    fn dark() -> Self {
        Self {
            background: rgb(0x16181c).into(),
            panel: rgb(0x1e2126).into(),
            border: rgb(0x353a42).into(),
            text: rgb(0xe6e8eb).into(),
            quiet_text: rgb(0x9aa2ad).into(),
            selected: rgb(0x24405f).into(),
            hovered: rgb(0x282c33).into(),
            accent: rgb(0x6cb0ff).into(),
            memory: rgb(0x55c9a5).into(),
            warning: rgb(0xff8a80).into(),
        }
    }
}
