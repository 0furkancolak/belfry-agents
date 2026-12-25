//! Decides which parts of the window have room.

#[cfg(test)]
mod tests;

const WIDTH_FOR_LABELS_BESIDE_LANES: f32 = 760.0;
const WIDTH_FOR_BUTTON_LABELS: f32 = 1080.0;
const WIDTH_FOR_ALL_BUTTONS: f32 = 560.0;
const WIDTH_FOR_ALL_READOUTS: f32 = 1000.0;
const HEIGHT_FOR_USAGE: f32 = 600.0;
const HEIGHT_FOR_HEADER: f32 = 400.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaneStyle {
    /// Name, track and values in one line.
    Wide,
    /// The track below the name and the values.
    Stacked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    WithText,
    IconsOnly,
    /// Only the most useful ones. The others have keys.
    Fewest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderStyle {
    /// The status next to all readouts.
    Full,
    /// The readouts in a line below the status.
    Stacked,
    /// Only the status, in smaller letters.
    StatusOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsagePanel {
    Shown,
    Hidden,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    pub lanes: LaneStyle,
    pub buttons: ButtonStyle,
    pub header: HeaderStyle,
    pub usage: UsagePanel,
}

impl Layout {
    pub fn for_window(width: f32, height: f32) -> Self {
        let is_wide = width >= WIDTH_FOR_LABELS_BESIDE_LANES;
        Self {
            lanes: if is_wide { LaneStyle::Wide } else { LaneStyle::Stacked },
            buttons: button_style(width),
            header: header_style(width, height),
            usage: if height >= HEIGHT_FOR_USAGE { UsagePanel::Shown } else { UsagePanel::Hidden },
        }
    }
}

fn button_style(width: f32) -> ButtonStyle {
    if width >= WIDTH_FOR_BUTTON_LABELS {
        ButtonStyle::WithText
    } else if width >= WIDTH_FOR_ALL_BUTTONS {
        ButtonStyle::IconsOnly
    } else {
        ButtonStyle::Fewest
    }
}

fn header_style(width: f32, height: f32) -> HeaderStyle {
    if height < HEIGHT_FOR_HEADER {
        HeaderStyle::StatusOnly
    } else if width >= WIDTH_FOR_ALL_READOUTS {
        HeaderStyle::Full
    } else {
        HeaderStyle::Stacked
    }
}
