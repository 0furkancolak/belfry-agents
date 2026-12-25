//! Icons from Lucide, built into the program. Their licence is in `assets/icons/LICENSE`.

use std::time::Duration;

use gpui::{Hsla, Pixels, Svg, TimedTransformation, Transformation, prelude::*, svg};

const TURN: Duration = Duration::from_secs(1);
/// Smooth enough, and much cheaper than the full rate of the screen.
const MAX_FRAMES_PER_SECOND: f32 = 30.0;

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
    ArrowDown => "arrow-down",
    ArrowUp => "arrow-up",
    Check => "check",
    CircleX => "circle-x",
    Copy => "copy",
    Details => "panel-right",
    FolderSearch => "folder-search",
    Funnel => "funnel",
    Hourglass => "hourglass",
    LargeWindow => "maximize-2",
    List => "list",
    Loader => "loader-circle",
    More => "ellipsis",
    Search => "search",
    SearchX => "search-x",
    TriangleAlert => "triangle-alert",
    X => "x",
}

impl Icon {
    pub fn draw(self, size: Pixels, color: Hsla) -> Svg {
        svg().data(self.source()).flex_none().size(size).text_color(color)
    }
}

/// Turns as long as it is shown.
pub fn spinner(size: Pixels, color: Hsla) -> Svg {
    let rotation = TimedTransformation::rotation(TURN, Transformation::default());
    Icon::Loader.draw(size, color).with_timed_transformation(rotation.with_max_fps(MAX_FRAMES_PER_SECOND))
}
