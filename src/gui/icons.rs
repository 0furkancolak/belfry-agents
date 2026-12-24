//! Icons from Lucide, built into the program. Their licence is in `assets/icons/LICENSE`.

use gpui::{Hsla, Pixels, Svg, prelude::*, svg};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Activity,
    ArrowDown,
    ArrowUp,
    Bot,
    CircleCheck,
    CircleQuestion,
    CircleSlash,
    CircleX,
    Coins,
    Cpu,
    FolderTree,
    Loader,
    Memory,
    Monitor,
    Moon,
    Search,
    SearchX,
    Sun,
    TriangleAlert,
    X,
}

impl Icon {
    fn source(self) -> &'static [u8] {
        match self {
            Self::Activity => include_bytes!("../../assets/icons/activity.svg"),
            Self::ArrowDown => include_bytes!("../../assets/icons/arrow-down.svg"),
            Self::ArrowUp => include_bytes!("../../assets/icons/arrow-up.svg"),
            Self::Bot => include_bytes!("../../assets/icons/bot.svg"),
            Self::CircleCheck => include_bytes!("../../assets/icons/circle-check.svg"),
            Self::CircleQuestion => include_bytes!("../../assets/icons/circle-question-mark.svg"),
            Self::CircleSlash => include_bytes!("../../assets/icons/circle-slash.svg"),
            Self::CircleX => include_bytes!("../../assets/icons/circle-x.svg"),
            Self::Coins => include_bytes!("../../assets/icons/coins.svg"),
            Self::Cpu => include_bytes!("../../assets/icons/cpu.svg"),
            Self::FolderTree => include_bytes!("../../assets/icons/folder-tree.svg"),
            Self::Loader => include_bytes!("../../assets/icons/loader.svg"),
            Self::Memory => include_bytes!("../../assets/icons/memory-stick.svg"),
            Self::Monitor => include_bytes!("../../assets/icons/monitor.svg"),
            Self::Moon => include_bytes!("../../assets/icons/moon.svg"),
            Self::Search => include_bytes!("../../assets/icons/search.svg"),
            Self::SearchX => include_bytes!("../../assets/icons/search-x.svg"),
            Self::Sun => include_bytes!("../../assets/icons/sun.svg"),
            Self::TriangleAlert => include_bytes!("../../assets/icons/triangle-alert.svg"),
            Self::X => include_bytes!("../../assets/icons/x.svg"),
        }
    }

    pub fn draw(self, size: Pixels, color: Hsla) -> Svg {
        svg().data(self.source()).flex_none().size(size).text_color(color)
    }
}
