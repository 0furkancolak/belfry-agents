//! Decides which parts of the window have room.

#[cfg(test)]
mod tests;

const WIDTH_FOR_SIDE_PANEL: f32 = 980.0;
const WIDTH_FOR_CHARTS: f32 = 640.0;
const WIDTH_FOR_ALL_CARDS: f32 = 640.0;
const WIDTH_FOR_BUTTON_LABELS: f32 = 800.0;
const WIDTH_FOR_NAME: f32 = 520.0;
const HEIGHT_FOR_LARGE_CARDS: f32 = 640.0;
const HEIGHT_FOR_BOTTOM_PANEL: f32 = 480.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailPlace {
    Side,
    Bottom,
    /// Below the list, without charts.
    BottomTokens,
    Hidden,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardChoice {
    All,
    /// All cards without their notes, to leave more room for the list.
    Compact,
    /// Only the memory card, also in its compact form.
    MemoryOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolbarStyle {
    Full,
    /// Buttons without text.
    Icons,
    /// Also without the name of the program.
    IconsOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    pub details: DetailPlace,
    pub cards: CardChoice,
    pub toolbar: ToolbarStyle,
}

impl Layout {
    pub fn for_window(width: f32, height: f32) -> Self {
        Self {
            details: detail_place(width, height),
            cards: card_choice(width, height),
            toolbar: toolbar_style(width),
        }
    }
}

fn detail_place(width: f32, height: f32) -> DetailPlace {
    if height < HEIGHT_FOR_BOTTOM_PANEL {
        DetailPlace::Hidden
    } else if width >= WIDTH_FOR_SIDE_PANEL {
        DetailPlace::Side
    } else if width >= WIDTH_FOR_CHARTS {
        DetailPlace::Bottom
    } else {
        DetailPlace::BottomTokens
    }
}

fn card_choice(width: f32, height: f32) -> CardChoice {
    if width < WIDTH_FOR_ALL_CARDS {
        CardChoice::MemoryOnly
    } else if height < HEIGHT_FOR_LARGE_CARDS {
        CardChoice::Compact
    } else {
        CardChoice::All
    }
}

fn toolbar_style(width: f32) -> ToolbarStyle {
    if width >= WIDTH_FOR_BUTTON_LABELS {
        ToolbarStyle::Full
    } else if width >= WIDTH_FOR_NAME {
        ToolbarStyle::Icons
    } else {
        ToolbarStyle::IconsOnly
    }
}
