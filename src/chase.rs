// SPDX-License-Identifier: GPL-3.0-or-later
//! The needle follows the pointer exactly. A thread ties a ball to it, and the kitten follows the
//! ball. Slack in the thread absorbs small corrections, so aiming does not disturb the kitten.
use std::time::{Duration, Instant};

use crate::edge::{Axis, Edge};
use crate::needle::{Needle, Swing};
use crate::playback::{Input, Player, Sample};

type Point = [f64; 2];

/// Simulated time advances in steps of this length, whatever the event rate.
const STEP: Duration = Duration::from_millis(4);
const H: f64 = 0.004;
/// A longer absence is not replayed.
const ABSENCE: Duration = Duration::from_secs(5);

// Lengths are in pixels at the size the artwork was made for.
/// Where the ball rests next to the point of the needle when the kitten faces left and when it
/// faces right. Either way the kitten sits to the lower right and leaves the target visible.
const LEFT: f64 = 38.;
const RIGHT: f64 = 92.;
const BELOW: f64 = 56.;
/// How fast that place moves over when the kitten turns, in seconds.
const CROSSING: f64 = 0.18;
/// The ball stays while it is this close to its place, and never gets further away than `LONG`.
const SLACK: f64 = 26.;
const LONG: f64 = 92.;
/// Pull of the thread, per second. The ball is critically damped.
const PULL: f64 = 7.5;
/// The kitten does not run after a ball slower than this, in pixels per second.
const CREEP: f64 = 45.;

/// How the thread hangs between the needle and the ball.
const NODES: usize = 9;
const LENGTH: f64 = 34.;
const GRAVITY: f64 = 900.;
const DRAG: f64 = 7.;

fn apart(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The needle grows less than the kitten: it has to stay a precise pointer.
pub fn needle_zoom(unit: f64) -> f64 {
    unit.powf(0.6)
}

pub struct Chase {
    player: Player,
    needle: Needle,
    swing: Swing,
    edge: Edge,
    /// The direction of the double needle on screen, which the thread is tied to.
    along: Option<Axis>,
    /// Screen pixels per pixel at the size the artwork was made for.
    unit: f64,
    clock: Instant,
    tip: Point,
    /// The ball's place to the right of the point, on its way between `LEFT` and `RIGHT`.
    place: f64,
    ball: Point,
    velocity: Point,
    speed: f64,
    pulled: bool,
    thread: [Point; NODES],
    before: [Point; NODES],
    settled: bool,
}

impl Chase {
    pub fn new(
        player: Player,
        needle: Needle,
        unit: f64,
        tip: Point,
        now: Instant,
    ) -> Self {
        let mut chase = Self {
            player,
            swing: Swing::new(&needle, tip[0]),
            needle,
            edge: Edge::default(),
            along: None,
            unit,
            clock: now,
            tip,
            place: LEFT,
            ball: tip,
            velocity: [0.; 2],
            speed: 0.,
            pulled: false,
            thread: [tip; NODES],
            before: [tip; NODES],
            settled: false,
        };
        chase.ball = chase.goal();
        chase.lay();
        chase
    }

    fn goal(&self) -> Point {
        let [x, y] = self.tip;
        [x + self.place * self.unit, y + BELOW * self.unit]
    }
    fn knot(&self) -> Point {
        let zoom = needle_zoom(self.unit);
        let knot = self.needle.look(self.along, self.swing.x()).knot;
        [0, 1].map(|i| self.tip[i] + knot[i] * zoom)
    }
    /// Stretch the thread straight from the needle to the ball.
    fn lay(&mut self) {
        let (from, to) = (self.knot(), self.ball);
        for (i, node) in self.thread.iter_mut().enumerate() {
            let k = i as f64 / (NODES - 1) as f64;
            *node = [0, 1].map(|i| from[i] + (to[i] - from[i]) * k);
        }
        self.before = self.thread;
        self.settled = false;
    }

    pub fn resize(&mut self, unit: f64) {
        if self.unit != unit {
            self.unit = unit;
            self.ball = self.goal();
            self.velocity = [0.; 2];
            self.lay();
        }
    }

    pub fn point(&mut self, tip: Point, now: Instant) {
        self.advance(now);
        if self.tip != tip {
            self.tip = tip;
            self.settled = false;
            self.player.touch(now);
        }
    }
    pub fn react(&mut self, input: Input, now: Instant) {
        self.advance(now);
        self.player.react(input, now);
    }

    /// The application asks for a resize cursor, or no longer does.
    pub fn want(&mut self, axis: Option<Axis>, now: Instant) {
        self.advance(now);
        // Artwork without a double needle has nothing to change to or to wait for.
        self.edge
            .want(axis.filter(|_| self.needle.has_double()), now);
        self.take(self.edge.shown(now));
    }
    /// When the needle is about to change by itself.
    pub fn due(&self) -> Option<Instant> {
        self.edge.pending(self.along).map(|(_, from)| from)
    }
    /// Tie the thread to another needle.
    fn take(&mut self, along: Option<Axis>) {
        if self.along != along {
            self.along = along;
            self.thread[0] = self.knot();
            self.settled = false;
        }
    }

    /// Whether anything but the pose changes by itself.
    pub fn moves(&self) -> bool {
        !self.settled
    }
    pub fn ball(&self) -> Point {
        self.ball
    }
    /// The frame that shows the needle.
    pub fn needle(&self) -> usize {
        self.needle.look(self.along, self.swing.x()).frame
    }
    /// The thread from the needle to the ball once the needle has moved on by `lead`.
    pub fn yarn(&self, lead: Point) -> [Point; NODES] {
        let mut yarn = self.thread;
        for (i, node) in yarn.iter_mut().enumerate() {
            let k = 1. - i as f64 / (NODES - 1) as f64;
            *node = [0, 1].map(|j| node[j] + lead[j] * k * k);
        }
        yarn
    }
    pub fn sample(&mut self, now: Instant) -> Sample {
        self.advance(now);
        self.player.sample(now)
    }

    #[cfg(test)]
    pub fn state(&mut self, now: Instant) -> String {
        self.advance(now);
        self.player.state(now)
    }

    fn advance(&mut self, now: Instant) {
        if !self.settled && now.saturating_duration_since(self.clock) > ABSENCE
        {
            self.clock = now - ABSENCE;
        }
        loop {
            // The double needle takes over at its own time, whoever asks and whenever.
            let next = self.edge.pending(self.along);
            if let Some((axis, from)) = next.filter(|(_, from)| *from <= now)
                && (self.settled || from <= self.clock + STEP)
            {
                if self.settled {
                    self.skip(from);
                }
                self.take(Some(axis));
            }
            if self.settled {
                return self.skip(now);
            }
            if self.clock + STEP > now {
                return;
            }
            self.clock += STEP;
            self.step();
        }
    }

    /// Pass over a time in which nothing moves.
    fn skip(&mut self, to: Instant) {
        // Whole steps keep the result independent of who asks when.
        let steps = to.saturating_duration_since(self.clock).as_nanos()
            / STEP.as_nanos();
        self.clock += STEP * steps.min(u128::from(u32::MAX)) as u32;
    }

    fn step(&mut self) {
        let left = self.player.faces_left(self.clock);
        let place = if left { LEFT } else { RIGHT };
        self.place += (place - self.place) * (1. - (-H / CROSSING).exp());
        let before = self.ball;
        self.pull();
        let moved = [0, 1].map(|i| self.ball[i] - before[i]);
        let speed = moved[0].hypot(moved[1]) / H;
        self.speed += (speed - self.speed) * (1. - (-H / 0.03f64).exp());
        if self.speed >= CREEP * self.unit {
            let [dx, dy] = moved.map(|d| d / self.unit);
            self.player.react(Input::Move(dx, dy), self.clock);
        }
        let calm = self.swing.step(self.tip[0], needle_zoom(self.unit), H);
        let sway = self.hang();
        self.settled = !self.pulled
            && calm
            && sway < 0.004
            && (place - self.place).abs() < 0.5
            && self.speed < 1.;
    }

    /// Move the ball towards its place once the slack is used up.
    fn pull(&mut self) {
        let goal = self.goal();
        let way = [0, 1].map(|i| goal[i] - self.ball[i]);
        let far = way[0].hypot(way[1]);
        if !self.pulled {
            if far <= SLACK * self.unit {
                return;
            }
            self.pulled = true;
            // Mostly up or down: stay on this side.
            if way[0].abs() > 0.3 * far {
                self.player.set_off(way[0] < 0., self.clock);
            }
        }
        for i in [0, 1] {
            let force = PULL * PULL * way[i] - 2. * PULL * self.velocity[i];
            self.velocity[i] += force * H;
            self.ball[i] += self.velocity[i] * H;
        }
        // A taut thread drags the ball along without giving it any swing.
        let (far, most) = (apart(self.ball, goal), LONG * self.unit);
        if far > most {
            self.ball =
                [0, 1].map(|i| goal[i] + (self.ball[i] - goal[i]) * most / far);
        }
        let [vx, vy] = self.velocity;
        if far < 4. * self.unit && vx.hypot(vy) < 30. * self.unit {
            self.pulled = false;
            self.velocity = [0.; 2];
        }
    }

    /// Let the thread hang between needle and ball. Returns the largest movement of a node.
    fn hang(&mut self) -> f64 {
        let (from, to) = (self.knot(), self.ball);
        let long = (LENGTH * self.unit).max(apart(from, to) * 1.03);
        let link = long / (NODES - 1) as f64;
        let keep = (-H * DRAG).exp();
        let old = self.thread;
        for (node, before) in self.thread.iter_mut().zip(&mut self.before) {
            let last = *node;
            for i in [0, 1] {
                node[i] += (node[i] - before[i]) * keep;
            }
            node[1] += GRAVITY * self.unit * H * H;
            *before = last;
        }
        for _ in 0..12 {
            self.thread[0] = from;
            self.thread[NODES - 1] = to;
            for i in 1..NODES {
                let (a, b) = (self.thread[i - 1], self.thread[i]);
                let d = apart(a, b).max(1e-9);
                let push = (d - link) / d / 2.;
                for j in [0, 1] {
                    let shift = (b[j] - a[j]) * push;
                    self.thread[i - 1][j] += shift;
                    self.thread[i][j] -= shift;
                }
            }
        }
        self.thread[0] = from;
        self.thread[NODES - 1] = to;
        let nodes = old.iter().zip(&self.thread);
        nodes.map(|(a, b)| apart(*a, *b)).fold(0., f64::max)
    }
}
