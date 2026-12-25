//! Draws one lane: when the agent worked, when it waited, and its tokens.

use gpui::{App, Bounds, Hsla, Pixels, Window, canvas, fill, point, prelude::*, px, size};

use crate::gui::theme::Theme;
use crate::gui::timeline::{Block, TokenBar};

const BLOCK_OPACITY: f32 = 0.22;
const WAITING_OPACITY: f32 = 0.16;
const BASE_OPACITY: f32 = 0.45;
const CORNER: Pixels = px(3.0);
/// A single line would be invisible at its true width.
const THINNEST_BLOCK: f32 = 3.0;
const BAR_GAP: f32 = 1.0;
/// Bars stay clearly below the top of their block.
const HIGHEST_BAR: f32 = 0.86;
const LOWEST_BAR: f32 = 2.0;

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

impl Track {
    pub fn draw(self, theme: Theme) -> impl IntoElement {
        let paint = move |lane: Bounds<Pixels>, _: (), window: &mut Window, _: &mut App| {
            let mut paint_block = |block: &Block, color: Hsla| {
                window.paint_quad(fill(area(lane, block, 1.0), color).corner_radii(CORNER));
            };
            self.running.iter().for_each(|block| paint_block(block, theme.border.opacity(BASE_OPACITY)));
            self.waiting.iter().for_each(|block| paint_block(block, theme.waiting.opacity(WAITING_OPACITY)));
            self.working.iter().for_each(|block| paint_block(block, theme.working.opacity(BLOCK_OPACITY)));
            for tick in &self.ticks {
                let line = Bounds::new(
                    point(lane.left() + lane.size.width * *tick, lane.top()),
                    size(px(1.0), lane.size.height),
                );
                window.paint_quad(fill(line, theme.border));
            }
            for bar in &self.tokens {
                window.paint_quad(fill(self.bar_area(lane, bar), theme.accent));
            }
        };
        canvas(|_, _, _| (), paint).size_full()
    }

    fn bar_area(&self, lane: Bounds<Pixels>, bar: &TokenBar) -> Bounds<Pixels> {
        let share = bar.new_tokens as f32 / self.most_tokens.max(1) as f32;
        let mut area = area(lane, &bar.place, share * HIGHEST_BAR);
        if area.size.width > px(THINNEST_BLOCK) {
            area.size.width -= px(BAR_GAP);
        }
        area
    }
}

/// `height` is a share of the lane, counted from its bottom.
fn area(lane: Bounds<Pixels>, block: &Block, height: f32) -> Bounds<Pixels> {
    let width = (lane.size.width * (block.end - block.start)).max(px(THINNEST_BLOCK));
    let left = (lane.left() + lane.size.width * block.start).min(lane.right() - width);
    let height = (lane.size.height * height).max(px(LOWEST_BAR));
    Bounds::new(point(left, lane.bottom() - height), size(width, height))
}
