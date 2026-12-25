//! Places times on the axis of the lanes. Positions go from 0 at the left to 1 at now.

#[cfg(test)]
mod tests;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use jiff::Timestamp;
use jiff::tz::TimeZone;

use crate::sessions::activity::{Span, TokenMinute};

const MINUTE: Duration = Duration::from_secs(60);
const HOUR: Duration = Duration::from_secs(60 * 60);
/// Labels closer together than this would touch.
const SMALLEST_TICK_DISTANCE: f32 = 64.0;

/// How much of the past the lanes show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeRange {
    HalfHour,
    TwoHours,
    EightHours,
    Day,
}

impl TimeRange {
    pub const ALL: [Self; 4] = [Self::HalfHour, Self::TwoHours, Self::EightHours, Self::Day];

    pub fn name(self) -> &'static str {
        match self {
            Self::HalfHour => "30m",
            Self::TwoHours => "2h",
            Self::EightHours => "8h",
            Self::Day => "24h",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::HalfHour => Self::TwoHours,
            Self::TwoHours => Self::EightHours,
            Self::EightHours => Self::Day,
            Self::Day => Self::HalfHour,
        }
    }

    fn length(self) -> Duration {
        match self {
            Self::HalfHour => MINUTE * 30,
            Self::TwoHours => HOUR * 2,
            Self::EightHours => HOUR * 8,
            Self::Day => HOUR * 24,
        }
    }

    /// Tokens of this much time share one bar.
    fn bar_time(self) -> Duration {
        match self {
            Self::HalfHour => MINUTE,
            Self::TwoHours => MINUTE * 2,
            Self::EightHours => MINUTE * 5,
            Self::Day => MINUTE * 15,
        }
    }

    fn tick_times(self) -> [Duration; 3] {
        match self {
            Self::HalfHour => [MINUTE * 5, MINUTE * 10, MINUTE * 15],
            Self::TwoHours => [MINUTE * 15, MINUTE * 30, HOUR],
            Self::EightHours => [HOUR, HOUR * 2, HOUR * 4],
            Self::Day => [HOUR * 3, HOUR * 6, HOUR * 12],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Block {
    pub start: f32,
    pub end: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TokenBar {
    pub place: Block,
    pub new_tokens: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tick {
    pub position: f32,
    pub label: String,
}

#[derive(Debug, Clone, Copy)]
pub struct Axis {
    pub range: TimeRange,
    pub now: SystemTime,
}

impl Axis {
    /// `None` when the span lies outside.
    pub fn block(&self, span: Span) -> Option<Block> {
        let (start, end) = (self.position(span.start), self.position(span.end));
        (end > 0.0 && start < 1.0).then(|| Block { start: start.max(0.0), end: end.min(1.0) })
    }

    pub fn token_bars(&self, minutes: &[TokenMinute]) -> Vec<TokenBar> {
        let bar_time = self.range.bar_time();
        let mut bars: Vec<TokenBar> = Vec::new();
        for minute in minutes {
            let start = round_down(minute.start, bar_time);
            let Some(place) = self.block(Span { start, end: start + bar_time }) else { continue };
            match bars.last_mut() {
                Some(last) if last.place == place => {
                    last.new_tokens = last.new_tokens.saturating_add(minute.new_tokens);
                }
                _ => bars.push(TokenBar { place, new_tokens: minute.new_tokens }),
            }
        }
        bars
    }

    /// Whole local times, as many as there is room for.
    pub fn ticks(&self, width: f32, zone: &TimeZone) -> Vec<Tick> {
        let length = self.range.length();
        let distance = |time: &Duration| width * time.as_secs_f32() / length.as_secs_f32();
        let has_room = |time: &Duration| distance(time) >= SMALLEST_TICK_DISTANCE;
        let Some(step) = self.range.tick_times().into_iter().find(has_room) else { return Vec::new() };
        let count = (length.as_secs() / step.as_secs()) as u32;
        let last = self.last_local_multiple(step, zone);
        let times = (0..=count).rev().filter_map(|index| last.checked_sub(step * index));
        times.filter_map(|time| self.tick(time, zone)).collect()
    }

    fn tick(&self, time: SystemTime, zone: &TimeZone) -> Option<Tick> {
        let position = self.position(time);
        let label = Timestamp::try_from(time).ok()?.to_zoned(zone.clone()).strftime("%H:%M").to_string();
        (0.0..=1.0).contains(&position).then_some(Tick { position, label })
    }

    /// Time zones differ from UTC by hours and minutes, so whole hours have to be found in local time.
    fn last_local_multiple(&self, step: Duration, zone: &TimeZone) -> SystemTime {
        let offset = Timestamp::try_from(self.now).map_or(0, |now| zone.to_offset(now).seconds());
        let seconds = self.now.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
        let past_step = (seconds + i64::from(offset)).rem_euclid(step.as_secs() as i64);
        UNIX_EPOCH + Duration::from_secs((seconds - past_step).max(0) as u64)
    }

    fn position(&self, time: SystemTime) -> f32 {
        let seconds_ago = match self.now.duration_since(time) {
            Ok(past) => past.as_secs_f64(),
            Err(future) => -future.duration().as_secs_f64(),
        };
        (1.0 - seconds_ago / self.range.length().as_secs_f64()) as f32
    }
}

fn round_down(time: SystemTime, step: Duration) -> SystemTime {
    let seconds = time.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    UNIX_EPOCH + Duration::from_secs(seconds - seconds % step.as_secs())
}
