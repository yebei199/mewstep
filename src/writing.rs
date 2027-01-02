// SPDX-License-Identifier: GPL-3.0-or-later
//! Tell writing from a shortcut, and a caret that stands somewhere from one that flickers past.
use std::collections::VecDeque;
use std::time::{Duration, Instant};

use crate::perch::Area;

/// So many keys within so much time, with the caret on one line, are writing.
const KEYS: usize = 6;
const SPELL: Duration = Duration::from_secs(3);
/// A caret that leaves its place sooner was never there.
const STEADY: Duration = Duration::from_millis(80);
/// A caret that has not moved for this long rests.
const REST: Duration = Duration::from_millis(800);
/// Writing is over this long after the last key.
const PAUSE: Duration = Duration::from_secs(30);
/// Moving the pointer further than this, in pixels of the screen, is no tremble. It counts from
/// where the pointer last stood still for `STILL`.
const TREMBLE: f64 = 12.;
const STILL: Duration = Duration::from_secs(1);

#[derive(Default)]
pub struct Writing {
    /// The latest keys.
    keys: VecDeque<Instant>,
    /// The caret as last reported and since when, and the last one that proved steady.
    heard: Option<(Area, Instant)>,
    steady: Option<Area>,
    goes_on: bool,
    pointer: Option<Pointer>,
    /// The pointer has moved, and nobody has typed since it has come to rest.
    sought: bool,
}
struct Pointer {
    /// Where it last stood still.
    stood: [f64; 2],
    at: [f64; 2],
    moved: Instant,
}

impl Writing {
    pub fn key(&mut self, now: Instant) {
        self.update(now);
        if self.pointer.as_ref().is_none_or(|p| p.moved + STILL <= now) {
            self.sought = false;
        }
        self.keys.push_back(now);
        if self.keys.len() > KEYS {
            self.keys.pop_front();
        }
        self.update(now);
    }

    pub fn caret(&mut self, caret: Option<Area>, now: Instant) {
        self.update(now);
        if caret.is_none() {
            // The keys still count if it comes back at once.
            self.steady = None;
            self.goes_on = false;
        }
        if self.heard.map(|(area, _)| area) != caret {
            self.heard = caret.map(|area| (area, now));
        }
    }

    pub fn pointer(&mut self, to: [f64; 2], now: Instant) {
        let stood = match &self.pointer {
            Some(p) if p.at == to => return,
            Some(p) if p.moved + STILL <= now => p.at,
            Some(p) => p.stood,
            None => to,
        };
        self.sought = true;
        self.pointer = Some(Pointer {
            stood,
            at: to,
            moved: now,
        });
        if (to[0] - stood[0]).hypot(to[1] - stood[1]) > TREMBLE {
            self.mouse();
        }
    }

    /// Whether the user looks for the pointer, even if only to push it aside.
    pub fn seeks_pointer(&self) -> bool {
        self.sought
    }

    /// The user has gone over to the mouse.
    pub fn mouse(&mut self) {
        self.goes_on = false;
        self.keys.clear();
    }

    fn update(&mut self, now: Instant) {
        if let Some((area, since)) = self.heard
            && since + STEADY <= now
            && self.steady != Some(area)
        {
            if !self.goes_on && self.steady.is_some_and(|s| !level(s, area)) {
                // Keys that move from line to line read or navigate.
                self.keys.retain(|key| *key >= since);
            }
            self.steady = Some(area);
        }
        if self.keys.back().is_some_and(|last| *last + PAUSE <= now) {
            self.mouse();
        }
        let spell = self.keys.front().is_some_and(|key| now <= *key + SPELL);
        if self.steady.is_some() && self.keys.len() == KEYS && spell {
            self.goes_on = true;
        }
    }

    /// The caret while somebody writes, and whether it rests.
    pub fn now(&mut self, now: Instant) -> Option<(Area, bool)> {
        self.update(now);
        let caret = self.steady.filter(|_| self.goes_on)?;
        let rests = self.heard.is_some_and(|(_, since)| since + REST <= now);
        Some((caret, rests))
    }

    /// When the answer may change by itself.
    pub fn due(&self, now: Instant) -> Option<Instant> {
        if !self.goes_on && self.keys.len() < KEYS {
            return None;
        }
        let since = self.heard.map(|(_, since)| since);
        let times = [
            since.map(|t| t + STEADY),
            since.map(|t| t + REST).filter(|_| self.goes_on),
            self.keys
                .back()
                .map(|t| *t + PAUSE)
                .filter(|_| self.goes_on),
        ];
        times.into_iter().flatten().filter(|t| *t > now).min()
    }
}

/// Whether two carets are on one line.
fn level(a: Area, b: Area) -> bool {
    (a.y - b.y).abs() < a.height.max(b.height) / 2.
}
