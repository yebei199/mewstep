// SPDX-License-Identifier: GPL-3.0-or-later
//! The needle and the scarf on it. The scarf swings like a small pendulum when the pointer sets
//! off or stops. The point of the needle is part of the picture and never swings.
use serde::Deserialize;

use crate::{Result, ensure};

/// Pull back to the middle and friction, per second, and how much a change of speed pushes.
const SPRING: f64 = 190.;
const FRICTION: f64 = 7.5;
const PUSH: f64 = 0.055;
/// The speed of the pointer is averaged over this many seconds.
const BLEND: f64 = 0.02;
/// Closer to the middle than this, and slower than this per second, is at rest.
const CLOSE: f64 = 0.12;
const SLOW: f64 = 1.5;

/// Pictures of the needle with the scarf on its way from the left to the right.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Needle {
    first: usize,
    /// How far the end of the scarf is from the middle in the outer pictures.
    swing: f64,
    /// Where the thread is tied to the scarf in each picture, seen from the point.
    knots: Vec<[f64; 2]>,
}

impl Needle {
    pub fn check(&self, frames: usize) -> Result<()> {
        let end = self.first.checked_add(self.knots.len());
        ensure!(
            !self.knots.is_empty() && end.is_some_and(|end| end <= frames),
            "the needle is missing"
        );
        ensure!(
            (0. ..=100.).contains(&self.swing),
            "the scarf swings too far"
        );
        Ok(())
    }

    /// The picture for this swing.
    fn nearest(&self, swing: f64) -> usize {
        let last = (self.knots.len() - 1) as f64;
        let k = (swing / self.swing.max(1e-9)).clamp(-1., 1.);
        ((k + 1.) / 2. * last).round() as usize
    }
    pub fn frame(&self, swing: f64) -> usize {
        self.first + self.nearest(swing)
    }
    pub fn knot(&self, swing: f64) -> [f64; 2] {
        self.knots[self.nearest(swing)]
    }
}

/// The swing of the scarf in pixels at the size the artwork was made for.
pub struct Swing {
    most: f64,
    /// Where the pointer was, and its average speed.
    at: f64,
    speed: f64,
    x: f64,
    velocity: f64,
}

impl Swing {
    pub fn new(needle: &Needle, at: f64) -> Self {
        Self {
            most: needle.swing,
            at,
            speed: 0.,
            x: 0.,
            velocity: 0.,
        }
    }
    pub fn x(&self) -> f64 {
        self.x
    }

    /// The pointer is now at `to`, `h` seconds later. Returns whether the scarf is at rest.
    pub fn step(&mut self, to: f64, zoom: f64, h: f64) -> bool {
        let speed = (to - self.at) / zoom / h;
        self.at = to;
        let change = (speed - self.speed) * (1. - (-h / BLEND).exp());
        self.speed += change;
        self.velocity -= change * PUSH;
        self.velocity -= (SPRING * self.x + FRICTION * self.velocity) * h;
        self.x += self.velocity * h;
        if self.x.abs() > self.most {
            self.x = self.x.clamp(-self.most, self.most);
            self.velocity *= 0.4;
        }
        let rests = self.speed.abs() < 1.
            && self.x.abs() < CLOSE
            && self.velocity.abs() < SLOW;
        if rests {
            (self.speed, self.x, self.velocity) = (0., 0., 0.);
        }
        rests
    }
}
