//! Turns alerts into announcements, once for each.

#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::time::Duration;

use crate::alerts::{Alert, AlertKind};

/// Remembers what was already announced, so that every alert is announced once.
#[derive(Debug, Default)]
pub struct Announcer {
    known: HashSet<(AlertKind, Option<(u32, Duration)>)>,
}

impl Announcer {
    /// The alerts that were not active the last time.
    pub fn new_ones<'a>(&mut self, active: &'a [Alert]) -> Vec<&'a Alert> {
        let key = |alert: &Alert| (alert.kind, alert.process);
        let new = active.iter().filter(|alert| !self.known.contains(&key(alert))).collect();
        self.known = active.iter().map(key).collect();
        new
    }
}
