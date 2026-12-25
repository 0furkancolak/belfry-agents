//! Draws the activity of one agent: when it worked, when it waited, and its tokens.

use gpui::{App, Bounds, Hsla, Pixels, Window, canvas, fill, point, prelude::*, px, size};

use crate::gui::theme::Theme;
use crate::gui::timeline::{Block, TokenBar};

const WORKING_OPACITY: f32 = 0.22;
const WAITING_OPACITY: f32 = 0.4;
/// A single line would be invisible at its true width.
const THINNEST_BLOCK: f32 = 3.0;
const BAR_GAP: f32 = 1.0;
/// Bars stay clearly below the top of their block.
const HIGHEST_BAR: f32 = 0.9;
const LOWEST_BAR: f32 = 1.0;

pub struct Track {
    /// From the start of the process to now.
    pub running: Option<Block>,
    pub working: Vec<Block>,
    /// From the last activity to now, when the user may have to do something.
    pub waiting: Option<Block>,
    pub tokens: Vec<TokenBar>,
    pub most_tokens: u64,
    pub ticks: Vec<f32>,
}

pub fn working_color(theme: &Theme) -> Hsla {
    theme.muted.opacity(WORKING_OPACITY)
}

pub fn waiting_color(theme: &Theme) -> Hsla {
    theme.warning.opacity(WAITING_OPACITY)
}

impl Track {
    pub fn draw(self, theme: Theme) -> impl IntoElement {
        let paint = move |track: Bounds<Pixels>, _: (), window: &mut Window, _: &mut App| {
            for tick in &self.ticks {
                let line = Bounds::new(
                    point(track.left() + track.size.width * *tick, track.top()),
                    size(px(1.0), track.size.height),
                );
                window.paint_quad(fill(line, theme.border));
            }
            let mut paint_block = |block: &Block, color: Hsla| {
                window.paint_quad(fill(area(track, block, 1.0), color));
            };
            self.working.iter().for_each(|block| paint_block(block, working_color(&theme)));
            self.waiting.iter().for_each(|block| paint_block(block, waiting_color(&theme)));
            if let Some(block) = &self.running {
                window.paint_quad(fill(area(track, block, 0.0), theme.muted));
            }
            for bar in &self.tokens {
                window.paint_quad(fill(self.bar_area(track, bar), theme.accent));
            }
        };
        canvas(|_, _, _| (), paint).size_full()
    }

    fn bar_area(&self, track: Bounds<Pixels>, bar: &TokenBar) -> Bounds<Pixels> {
        let share = bar.new_tokens as f32 / self.most_tokens.max(1) as f32;
        let mut area = area(track, &bar.place, share * HIGHEST_BAR);
        if area.size.width > px(THINNEST_BLOCK) {
            area.size.width -= px(BAR_GAP);
        }
        area
    }
}

/// `height` is a share of the track, counted from its bottom.
fn area(track: Bounds<Pixels>, block: &Block, height: f32) -> Bounds<Pixels> {
    let width = (track.size.width * (block.end - block.start)).max(px(THINNEST_BLOCK));
    let left = (track.left() + track.size.width * block.start).min(track.right() - width);
    let height = (track.size.height * height).max(px(LOWEST_BAR));
    Bounds::new(point(left, track.bottom() - height), size(width, height))
}
