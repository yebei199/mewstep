// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the kitten and its ball are on the line that is being written: to the left of the caret,
//! on the upper edge of the line, clear of the text and of the input method's candidates.
use serde::Deserialize;

use crate::{Result, ensure};

// Lengths are in pixels at the size the artwork was made for, unless they measure the screen.
/// How far the caret may run ahead of a kitten that stays where it is, and how far back.
const AHEAD: f64 = 64.;
const BACK: f64 = 24.;
/// Once the caret rests, the kitten comes closer than this, about the width of a letter.
const CLOSE: f64 = 9.;
/// It stays on its line while the caret is no further above or below.
const LEVEL: f64 = 4.;
/// How large a list of candidates may be, in pixels of the screen: eight rows below the typed
/// letters, and English words with their Chinese glosses. Without room for it below the line it
/// opens above, and without room to the right of the caret it moves to the left.
const LIST_WIDTH: f64 = 540.;
const LIST_HEIGHT: f64 = 290.;
/// Above the line the kitten keeps this distance from the candidates.
const MARGIN: f64 = 6.;

/// An area of the screen in global logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}
impl Area {
    pub fn bottom(&self) -> f64 {
        self.y + self.height
    }
    fn right(&self) -> f64 {
        self.x + self.width
    }
    pub fn contains(&self, [x, y]: [f64; 2]) -> bool {
        (self.x..self.right()).contains(&x)
            && (self.y..self.bottom()).contains(&y)
    }
}

/// The kitten and its ball on a line, seen from the place that the program moves.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Outline {
    /// The left end, the upper end and the edge of the line.
    tail: f64,
    ears: f64,
    edge: f64,
    /// The left end of the ball and its right end, which is that of the whole picture.
    ball: f64,
    front: f64,
}
impl Outline {
    pub fn check(&self) -> Result<()> {
        let Self {
            tail,
            ears,
            edge,
            ball,
            front,
        } = *self;
        ensure!(
            [tail, ears, edge, ball, front]
                .iter()
                .all(|v| v.abs() <= 1000.),
            "the kitten does not fit beside the caret"
        );
        Ok(())
    }
}

/// Where the kitten belongs on the line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Perch {
    pub at: [f64; 2],
    /// Candidates may open above this line, from here to the right and down to the line.
    pub list: Option<[f64; 2]>,
    /// The lower end of the line.
    pub below: f64,
}

/// The caret of somebody who writes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub caret: Area,
    /// It has not moved for a while.
    pub rests: bool,
    /// The screen it is on, if it is known.
    pub screen: Option<Area>,
}

impl Outline {
    /// The best place. None if the ears would not fit on the screen.
    fn best(&self, spot: &Spot, unit: f64) -> Option<Perch> {
        let Spot { caret, screen, .. } = spot;
        // Where the candidates begin if they open above the line.
        let list = screen
            .filter(|s| s.bottom() - caret.bottom() < LIST_HEIGHT)
            .map(|s| caret.x.min(s.right() - LIST_WIDTH));
        let y = caret.y - self.edge * unit;
        if screen.is_some_and(|s| y + self.ears * unit < s.y) {
            return None;
        }
        // As far left as this part of the picture fits on the screen.
        let from =
            |part: f64| screen.map_or(f64::NEG_INFINITY, |s| s.x - part * unit);
        let x = if let Some(list) = list {
            // All of it stays left of them, if need be with the kitten past the edge.
            (list - (MARGIN + self.front) * unit).max(from(self.ball))
        } else {
            (caret.x - self.front * unit).max(from(self.tail))
        };
        Some(Perch {
            at: [x, y],
            list: list.map(|left| [left, caret.y - LIST_HEIGHT]),
            below: caret.bottom(),
        })
    }

    /// How high the kitten is above the place that the program moves.
    pub fn height(&self) -> f64 {
        -self.ears
    }
    /// Stay at `old` while the caret is near, otherwise move to the best place.
    pub fn perch(
        &self,
        old: Option<[f64; 2]>,
        spot: &Spot,
        unit: f64,
    ) -> Option<Perch> {
        let best = self.best(spot, unit)?;
        let stays = |at: [f64; 2]| {
            let ahead = (best.at[0] - at[0]) / unit;
            let near = if spot.rests {
                ahead.abs() <= CLOSE
            } else {
                // Candidates open right at the caret.
                let back = if best.list.is_some() { MARGIN } else { BACK };
                (-back..=AHEAD).contains(&ahead)
            };
            near && (best.at[1] - at[1]).abs() <= LEVEL * unit
        };
        let at = old.filter(|at| stays(*at)).unwrap_or(best.at);
        Some(Perch { at, ..best })
    }
}
