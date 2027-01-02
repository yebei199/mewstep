// SPDX-License-Identifier: GPL-3.0-or-later
//! The kitten and its ball away from the needle: on the way to the caret, there, or on the way
//! back.
use crate::playback::{Gait, Legs, Player};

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

/// How hard the ball is pulled to its goal, per second. A way takes about six times the inverse,
/// whatever its length.
const RUN: f64 = 9.;
/// The same once the kitten crouches down beside it.
const LAND: f64 = 14.;
/// The same back to a place beside the needle, which may be moving, from far away and close to it.
/// The harder it is pulled, the less it lags behind in a bend.
const CHASE: (f64, f64) = (10., 20.);
/// It is close at a distance of much less than this, in the same pixels.
const CLOSE: f64 = 100.;
/// Nothing runs faster than this, in pixels per second at the size the artwork was made for.
const FASTEST: f64 = 3000.;

/// On the line the kitten can lean this far without a step, in the same pixels. A goal that is no
/// more above or below is on the same line.
pub const LEAN: f64 = 4.;
/// A crawl covers this share of the way in a second, within limits in pixels per second. Behind
/// somebody who types 60 pixels a second it stays 27 behind and keeps crawling.
const EAGER: f64 = 2.2;
const CRAWL: (f64, f64) = (40., 200.);
/// How soon it gets faster or slower, in seconds.
const INERTIA: f64 = 0.1;

/// Where the way leads.
#[derive(Clone, Copy, Debug)]
pub enum Way {
    /// To a place on a line of text, if need be by way of another place first.
    Line { to: Point, by: Option<Point> },
    /// Back to where the ball hangs on its thread, and how fast that place moves.
    Needle(Weight),
}

pub struct Outing {
    /// What the artwork turns around: the middle of the ball, except on a line.
    pub at: Weight,
    /// Set while it changes its place without any legs making the way.
    moves: bool,
    /// Where it comes to rest, once the kitten crouches down.
    landing: Option<Point>,
    /// Frames the crawl is ahead of the picture, less than one.
    ahead: f64,
}

impl Outing {
    pub fn new(at: Weight) -> Self {
        Self {
            at,
            moves: true,
            landing: None,
            ahead: 0.,
        }
    }

    /// Where a place is from here.
    pub fn way(&self, to: Point) -> Point {
        [0, 1].map(|i| to[i] - self.at.at[i])
    }
    pub fn moves(&self) -> bool {
        self.moves
    }

    /// Move on for `h` seconds, as far as the pose allows. Returns how far it got.
    pub fn step(
        &mut self,
        player: &mut Player,
        way: Way,
        unit: f64,
        h: f64,
    ) -> Point {
        let before = self.at.at;
        let legs = player.legs();
        if !player.lands() {
            self.landing = None;
        }
        match (legs, way) {
            (Legs::Walk(gait), Way::Line { to, .. }) => {
                let [x, _] = self.way(to);
                player.tread(self.crawl(gait, x / unit, unit, h));
                self.lean(1, to, unit, h);
            }
            (Legs::Still, Way::Line { to, .. }) => {
                let moved = [0, 1].map(|axis| self.lean(axis, to, unit, h));
                self.moves = moved.contains(&true);
            }
            (Legs::Free, Way::Line { to, by }) if player.lands() => {
                // The caret may run on meanwhile. Afterwards the kitten can crawl there.
                let to = *self.landing.get_or_insert(by.unwrap_or(to));
                self.run(&Weight::resting(to), LAND, unit, h);
            }
            (Legs::Free, Way::Line { to, by }) => {
                self.run(&Weight::resting(by.unwrap_or(to)), RUN, unit, h);
            }
            (Legs::Free, Way::Needle(goal)) => {
                let [dx, dy] = self.way(goal.at);
                let near = 1. - (dx.hypot(dy) / (CLOSE * unit)).min(1.);
                let strength = CHASE.0 + (CHASE.1 - CHASE.0) * near;
                self.run(&goal, strength, unit, h);
            }
            // It is about to get up.
            (_, Way::Needle(_)) => self.moves = true,
        }
        [0, 1].map(|i| self.at.at[i] - before[i])
    }

    /// Crawl towards the stop next to a goal `way` pixels ahead. Returns by how many frames.
    fn crawl(&mut self, gait: Gait, way: f64, unit: f64, h: f64) -> isize {
        self.moves = true;
        let (frame, stop) = (gait.frame as f64, gait.stop as f64);
        let left = ((frame + way / gait.step) / stop).round() * stop - frame;
        let haste = (left * gait.step * EAGER).abs().clamp(CRAWL.0, CRAWL.1);
        let velocity = &mut self.at.velocity[0];
        let change = haste * unit * left.signum() - *velocity;
        *velocity += change * (1. - (-h / INERTIA).exp());
        self.ahead += *velocity / unit * h / gait.step;
        if self.ahead * left >= left * left {
            self.ahead = left;
            *velocity = 0.;
        }
        let frames = self.ahead.trunc();
        self.ahead -= frames;
        self.at.at[0] += frames * gait.step * unit;
        frames as isize
    }

    /// Shift the body along one axis to a place that is very near. Returns whether it has to.
    fn lean(&mut self, axis: usize, to: Point, unit: f64, h: f64) -> bool {
        let mut next = self.at;
        let far = self.way(to)[axis].abs() / unit;
        let leans = far <= LEAN && (far > 0.02 || next.velocity[axis] != 0.);
        if leans {
            next.pull(to, [0.; 2], LAND, h);
            if far <= 0.02 {
                next = Weight::resting(to);
            }
        } else {
            next.velocity[axis] = 0.;
        }
        self.at.at[axis] = next.at[axis];
        self.at.velocity[axis] = next.velocity[axis];
        leans
    }

    /// Roll to the goal, with the kitten running behind.
    fn run(&mut self, goal: &Weight, strength: f64, unit: f64, h: f64) {
        let before = self.at.at;
        let [dx, dy] = self.way(goal.at);
        let far = dx.hypot(dy) / unit;
        self.at.pull(goal.at, goal.velocity, strength, h);
        let moved = [0, 1].map(|i| self.at.at[i] - before[i]);
        let (long, most) = (moved[0].hypot(moved[1]), FASTEST * unit * h);
        if long > most {
            self.at.at = [0, 1].map(|i| before[i] + moved[i] * most / long);
            self.at.velocity = self.at.velocity.map(|v| v * most / long);
        }
        self.moves = far >= 0.4 || long >= 8. * unit * h;
        if !self.moves {
            self.at = *goal;
        }
    }
}
