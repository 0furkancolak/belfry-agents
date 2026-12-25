//! Icons from Lucide, built into the program. Their licence is in `assets/icons/LICENSE`.

use std::time::Duration;

use gpui::{Hsla, Pixels, Svg, TimedTransformation, Transformation, prelude::*, svg};

const PULSE_TIME: Duration = Duration::from_millis(1400);
const PULSE_WEAKEST: f32 = 0.35;
/// Enough for a slow pulse, and much cheaper than the full rate of the screen.
const PULSE_FRAMES_PER_SECOND: f32 = 12.0;

macro_rules! icons {
    ($($name:ident => $file:literal),* $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Icon {
            $($name),*
        }

        impl Icon {
            fn source(self) -> &'static [u8] {
                match self {
                    $(Self::$name => include_bytes!(concat!("../../assets/icons/", $file, ".svg"))),*
                }
            }
        }
    };
}

icons! {
    Activity => "activity",
    ArrowDown => "arrow-down",
    ArrowUp => "arrow-up",
    Calendar => "calendar-days",
    ChevronDown => "chevron-down",
    ChevronRight => "chevron-right",
    CircleCheck => "circle-check",
    CircleQuestion => "circle-question-mark",
    CircleSlash => "circle-slash",
    CircleX => "circle-x",
    Copy => "copy",
    Export => "file-down",
    FolderOpen => "folder-open",
    FolderTree => "folder-tree",
    Funnel => "funnel",
    Hourglass => "hourglass",
    LargeWindow => "maximize-2",
    Loader => "loader",
    MiniWindow => "picture-in-picture-2",
    Monitor => "monitor",
    Moon => "moon",
    Pause => "circle-pause",
    Radar => "radar",
    Search => "search",
    SearchX => "search-x",
    Sort => "arrow-up-down",
    Sun => "sun",
    TriangleAlert => "triangle-alert",
    X => "x",
}

impl Icon {
    pub fn draw(self, size: Pixels, color: Hsla) -> Svg {
        svg().data(self.source()).flex_none().size(size).text_color(color)
    }

    /// Stands still when the system asks for less motion.
    pub fn draw_pulsing(self, size: Pixels, color: Hsla) -> Svg {
        let pulse = TimedTransformation::new(PULSE_TIME)
            .to(Transformation::alpha(PULSE_WEAKEST))
            .alternate()
            .with_max_fps(PULSE_FRAMES_PER_SECOND);
        self.draw(size, color).with_timed_transformation(pulse)
    }
}
