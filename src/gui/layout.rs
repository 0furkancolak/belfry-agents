//! Decides which parts of the window have room.

#[cfg(test)]
mod tests;

use super::state::Expansion;

pub const DETAILS_WIDTH: f32 = 320.0;
const WIDTH_FOR_DETAILS_BESIDE: f32 = 900.0;
const HEIGHT_FOR_DETAILS_BELOW: f32 = 560.0;
const WIDTH_FOR_ALL_COLUMNS: f32 = 760.0;
const WIDTH_FOR_TRACK_COLUMN: f32 = 560.0;
const WIDTH_FOR_ALL_CHOICES: f32 = 960.0;
const WIDTH_FOR_ALL_FACTS: f32 = 760.0;
const HEIGHT_FOR_USAGE: f32 = 600.0;
const HEIGHT_FOR_SUMMARY: f32 = 400.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListStyle {
    AllColumns,
    /// Without tokens and running time.
    FewerColumns,
    /// The activity below the name and the values.
    Stacked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterStyle {
    Full,
    /// Only the states. The others are in the menu and have keys.
    StatesOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SummaryStyle {
    Full,
    /// Only the most important values.
    Short,
    Hidden,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailsPlace {
    Beside,
    Below,
    /// There is only room for one of them.
    InsteadOfList,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsagePanel {
    Shown,
    Hidden,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    pub list: ListStyle,
    pub list_width: f32,
    pub filters: FilterStyle,
    pub summary: SummaryStyle,
    pub details: DetailsPlace,
    pub usage: UsagePanel,
}

impl Layout {
    pub fn for_window(width: f32, height: f32, details: Expansion) -> Self {
        let place = details_place(width, height);
        let has_details = details == Expansion::Open;
        let is_beside = has_details && place == DetailsPlace::Beside;
        let list_width = if is_beside { width - DETAILS_WIDTH } else { width };
        let has_usage = height >= HEIGHT_FOR_USAGE && !(has_details && place == DetailsPlace::Below);
        Self {
            list: list_style(list_width),
            list_width,
            filters: if width >= WIDTH_FOR_ALL_CHOICES { FilterStyle::Full } else { FilterStyle::StatesOnly },
            summary: summary_style(list_width, height),
            details: place,
            usage: if has_usage { UsagePanel::Shown } else { UsagePanel::Hidden },
        }
    }
}

fn details_place(width: f32, height: f32) -> DetailsPlace {
    if width >= WIDTH_FOR_DETAILS_BESIDE {
        DetailsPlace::Beside
    } else if height >= HEIGHT_FOR_DETAILS_BELOW {
        DetailsPlace::Below
    } else {
        DetailsPlace::InsteadOfList
    }
}

fn list_style(list_width: f32) -> ListStyle {
    if list_width >= WIDTH_FOR_ALL_COLUMNS {
        ListStyle::AllColumns
    } else if list_width >= WIDTH_FOR_TRACK_COLUMN {
        ListStyle::FewerColumns
    } else {
        ListStyle::Stacked
    }
}

fn summary_style(list_width: f32, height: f32) -> SummaryStyle {
    if height < HEIGHT_FOR_SUMMARY {
        SummaryStyle::Hidden
    } else if list_width >= WIDTH_FOR_ALL_FACTS {
        SummaryStyle::Full
    } else {
        SummaryStyle::Short
    }
}
