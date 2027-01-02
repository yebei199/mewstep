// SPDX-License-Identifier: GPL-3.0-or-later
//! The kitten away from its ball: on the way to the caret, lying there, or on the way back.
use crate::playback::Player;

type Point = [f64; 2];

/// Something heavy on an elastic line, critically damped.
#[derive(Clone, Copy, Debug, Default)]
pub struct Weight {
    pub at: Point,
    pub velocity: Point,
}
impl Weight {
    pub fn resting(at: Point) -> Self {
        Self {
            at,
            velocity: [0.; 2],
        }
    }
    /// Pull it to a place that moves with `drift`, for `h` seconds.
    pub fn pull(&mut self, to: Point, drift: Point, strength: f64, h: f64) {
        for i in [0, 1] {
            let force = strength * strength * (to[i] - self.at[i])
                - 2. * strength * (self.velocity[i] - drift[i]);
            self.velocity[i] += force * h;
            self.at[i] += self.velocity[i] * h;
        }
    }
}

/// How hard the kitten pulls itself to its goal, per second. A way takes about six times the
/// inverse, whatever its length, and a shuffle is over sooner than a run.
const RUN: f64 = 9.;
const SHUFFLE: f64 = 14.;
/// The same for a ball that rolls away.
const CHASE: f64 = 16.;
/// A way up to this long is a shuffle, in pixels at the size the artwork was made for.
const SHORT: f64 = 96.;
/// Nothing runs faster than this, in the same pixels per second.
const FASTEST: f64 = 3000.;

pub struct Outing {
    /// The ball on its own.
    pub yarn: Player,
    /// The middle of the kitten.
    pub kitten: Weight,
    /// Set while the kitten changes its place.
    strength: Option<f64>,
}

impl Outing {
    pub fn new(yarn: Player, at: Point) -> Self {
        Self {
            yarn,
            kitten: Weight::resting(at),
            strength: None,
        }
    }

    /// Where the goal is from here.
    pub fn way(&self, goal: Point) -> Point {
        [0, 1].map(|i| goal[i] - self.kitten.at[i])
    }
    pub fn moves(&self) -> bool {
        self.strength.is_some()
    }

    /// Move on for `h` seconds. A kitten that `rests` finishes its way but starts no new one.
    /// Returns how far it got.
    pub fn step(
        &mut self,
        goal: &Weight,
        rests: bool,
        unit: f64,
        h: f64,
    ) -> Point {
        let [dx, dy] = self.way(goal.at);
        let far = dx.hypot(dy) / unit;
        let rolls = goal.velocity != [0.; 2];
        let strength = match self.strength {
            None if rests => return [0.; 2],
            _ if rolls => CHASE,
            Some(strength) => strength,
            None if far <= SHORT => SHUFFLE,
            None => RUN,
        };
        self.strength = Some(strength);
        let before = self.kitten.at;
        self.kitten.pull(goal.at, goal.velocity, strength, h);
        let moved = [0, 1].map(|i| self.kitten.at[i] - before[i]);
        let (long, most) = (moved[0].hypot(moved[1]), FASTEST * unit * h);
        if long > most {
            self.kitten.at = [0, 1].map(|i| before[i] + moved[i] * most / long);
            self.kitten.velocity =
                self.kitten.velocity.map(|v| v * most / long);
        }
        if far < 0.4 && long < 8. * unit * h && !rolls {
            self.kitten = Weight::resting(goal.at);
            self.strength = None;
        }
        [0, 1].map(|i| self.kitten.at[i] - before[i])
    }
}
