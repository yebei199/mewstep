// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the kitten lies on the line that is being written: to the left of the caret, its belly on
//! the upper edge of the line, clear of the text and of the input method's candidates.
use serde::Deserialize;

use crate::{Result, ensure};

// Lengths are in pixels at the size the artwork was made for, unless they measure the screen.
/// How far the caret may run ahead of a kitten that stays where it is, and how far back.
const AHEAD: f64 = 64.;
const BACK: f64 = 24.;
/// Once the caret rests, the kitten comes closer than this. No way is shorter.
const CLOSE: f64 = 4.;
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

/// What the artwork has to say about a kitten without its ball.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Apart {
    /// The state that shows the ball alone.
    pub ball: String,
    /// How far the middle of the kitten is from the ball when they are together.
    pub beside: f64,
    pub lie: Lying,
}
impl Apart {
    pub fn check(&self) -> Result<()> {
        let Lying {
            tail,
            ears,
            edge,
            caret,
            cheek,
            face,
        } = self.lie;
        ensure!(
            [self.beside, tail, ears, edge, caret, cheek, face]
                .iter()
                .all(|v| v.abs() <= 1000.),
            "the kitten does not fit beside the caret"
        );
        Ok(())
    }
}

/// The lying kitten, seen from its middle.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lying {
    /// The left end, the upper end and the edge of the line it lies on.
    tail: f64,
    ears: f64,
    edge: f64,
    /// Where the right side of the caret belongs.
    caret: f64,
    /// The head, whose right end is that of the kitten.
    cheek: f64,
    face: f64,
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

impl Lying {
    /// The best place for its middle. None if the ears would not fit on the screen.
    fn best(&self, spot: &Spot, unit: f64) -> Option<[f64; 2]> {
        let Spot { caret, screen, .. } = spot;
        // Where the candidates begin if they open above the line.
        let list = screen
            .filter(|s| s.bottom() - caret.bottom() < LIST_HEIGHT)
            .map(|s| caret.x.min(s.right() - LIST_WIDTH));
        let y = caret.y - self.edge * unit;
        if screen.is_some_and(|s| y + self.ears * unit < s.y) {
            return None;
        }
        // As far left as this part of the kitten fits on the screen.
        let from =
            |part: f64| screen.map_or(f64::NEG_INFINITY, |s| s.x - part * unit);
        let x = if let Some(list) = list {
            // All of it stays left of them, if need be with its back past the edge.
            (list - (MARGIN + self.face) * unit).max(from(self.cheek))
        } else {
            (spot.end() - self.caret * unit).max(from(self.tail))
        };
        Some([x, y])
    }

    /// Stay at `old` while the caret is near, otherwise move to the best place.
    pub fn perch(
        &self,
        old: Option<[f64; 2]>,
        spot: &Spot,
        unit: f64,
    ) -> Option<[f64; 2]> {
        let best = self.best(spot, unit)?;
        let stays = |at: [f64; 2]| {
            let ahead = (best[0] - at[0]) / unit;
            let near = if spot.rests {
                ahead.abs() <= CLOSE
            } else {
                (-BACK..=AHEAD).contains(&ahead)
            };
            near && (best[1] - at[1]).abs() <= CLOSE * unit
        };
        old.filter(|at| stays(*at)).or(Some(best))
    }
}

impl Spot {
    /// The right side of the caret. Some applications report a whole word.
    fn end(&self) -> f64 {
        self.caret.x + self.caret.width.min(self.caret.height)
    }
}
