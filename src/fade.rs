// SPDX-License-Identifier: GPL-3.0-or-later
//! The kitten turns faint while somebody types, so that it does not hide the text, and returns at
//! the first use of the mouse. Only the time of the events counts, not how often someone looks.
use std::time::{Duration, Instant};

type Point = [f64; 2];

/// This many key presses, each this soon after the one before, are typing. A lone shortcut is
/// two presses.
const KEYS: u32 = 3;
const PAUSE: Duration = Duration::from_secs(1);
/// Less motion than this, in logical pixels, is a bumped desk.
const BUMP: f64 = 3.;
const OPAQUE: f64 = 1.;
const FAINT: f64 = 0.3;
/// The time for the whole way down and for the whole way back.
const LEAVING: Duration = Duration::from_millis(200);
const RETURNING: Duration = Duration::from_millis(120);

/// A steady change of the opacity towards a goal.
#[derive(Clone, Copy)]
struct Ramp {
    since: Instant,
    from: f64,
    to: f64,
    /// How long it takes between faint and opaque.
    whole: Duration,
}

impl Ramp {
    fn at(&self, now: Instant) -> f64 {
        let time = now.saturating_duration_since(self.since);
        let way = (OPAQUE - FAINT) * time.div_duration_f64(self.whole);
        if self.to < self.from {
            (self.from - way).max(self.to)
        } else {
            (self.from + way).min(self.to)
        }
    }
}

#[derive(Default)]
pub struct Fade {
    /// How many keys were pressed in a row, and when the last one was.
    keys: Option<(u32, Instant)>,
    pointer: Option<Point>,
    /// Where the pointer was at the last key press. Motion is measured from there.
    anchor: Option<Point>,
    ramp: Option<Ramp>,
}

impl Fade {
    /// Some key was pressed.
    pub fn key(&mut self, at: Instant) {
        let row = match self.keys {
            Some((row, last))
                if at.saturating_duration_since(last) <= PAUSE =>
            {
                row.saturating_add(1)
            }
            _ => 1,
        };
        self.keys = Some((row, at));
        self.anchor = self.pointer;
        if row >= KEYS {
            self.head(FAINT, LEAVING, at);
        }
    }

    /// The pointer is here now.
    pub fn point(&mut self, to: Point, at: Instant) {
        self.pointer = Some(to);
        let from = *self.anchor.get_or_insert(to);
        if (to[0] - from[0]).hypot(to[1] - from[1]) > BUMP {
            self.mouse(at);
        }
    }

    /// Somebody uses the mouse, which ends any typing.
    pub fn mouse(&mut self, at: Instant) {
        self.keys = None;
        self.anchor = None;
        self.head(OPAQUE, RETURNING, at);
    }

    /// Change from the present opacity towards this one.
    fn head(&mut self, to: f64, whole: Duration, at: Instant) {
        if self.ramp.map_or(OPAQUE, |ramp| ramp.to) != to {
            let from = self.opacity(at);
            self.ramp = Some(Ramp {
                since: at,
                from,
                to,
                whole,
            });
        }
    }

    fn opacity(&self, now: Instant) -> f64 {
        self.ramp.map_or(OPAQUE, |ramp| ramp.at(now))
    }

    /// The opacity as the alpha of an opaque pixel.
    pub fn alpha(&self, now: Instant) -> u8 {
        (self.opacity(now) * 255.).round() as u8
    }

    /// Whether the opacity is still changing.
    pub fn runs(&self, now: Instant) -> bool {
        self.ramp.is_some_and(|ramp| ramp.at(now) != ramp.to)
    }
}
