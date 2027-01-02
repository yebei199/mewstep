// SPDX-License-Identifier: GPL-3.0-or-later
//! The needle follows the pointer exactly. A thread ties a ball to it, and the kitten follows the
//! ball. Slack in the thread absorbs small corrections, so aiming does not disturb the kitten.
//! While the user writes, the kitten takes the ball along to the caret, and the thread gets longer.
use std::collections::VecDeque;
use std::time::{Duration, Instant};

use crate::edge::{Axis, Edge};
use crate::graph::{Goal, Line};
use crate::needle::{Needle, Swing};
use crate::outing::{LEAN, Outing, Way, Weight};
use crate::perch::{Area, Outline, Perch, Spot};
use crate::playback::{Bearing, Input, Legs, Player, Sample};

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

/// A goal this close to straight above or below is on neither side.
const ASIDE: f64 = 24.;

/// How the thread hangs between the needle and the ball.
const NODES: usize = 9;
const LENGTH: f64 = 34.;
const GRAVITY: f64 = 900.;
const DRAG: f64 = 7.;
/// A taut thread is this much longer than the way, as a share of it, but no more than `SAG`.
const EASE: f64 = 0.03;
const SAG: f64 = 4.;
/// A ball that comes home follows the thread again once it is this close to its place and no
/// faster than it, in pixels and pixels per second.
const HOME: (f64, f64) = (8., 200.);

/// Keys after a pause as long as this call the kitten at once. Otherwise it waits for some letters.
const PAUSE: Duration = Duration::from_millis(1100);
/// A new place further away than this takes a run.
const FAR: f64 = 96.;
/// How far a runner keeps away from candidates above or below it: a run is higher than a crouch.
const CLEAR: f64 = 30.;
/// How far to the left of its place it comes around them. Its body trails behind the ball.
const AROUND: f64 = 150.;
/// How close it comes to a place on the way before it makes for the next.
const PASS: f64 = 60.;

fn apart(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The needle grows less than the kitten: it has to stay a precise pointer.
pub fn needle_zoom(unit: f64) -> f64 {
    unit.powf(0.6)
}

pub struct Chase {
    player: Player,
    /// Set while kitten and ball are away from the needle.
    outing: Option<Outing>,
    /// What the artwork needs for an outing.
    outline: Option<Outline>,
    /// Where they are wanted on the line that is being written, and places on the way there.
    perch: Option<Perch>,
    route: VecDeque<Point>,
    caret: Option<Area>,
    typed: Option<Instant>,
    /// Somebody types again after a pause.
    resumed: bool,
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
    /// The ball, or during an outing the place where it belongs.
    ball: Weight,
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
            outing: None,
            outline: None,
            perch: None,
            route: VecDeque::new(),
            caret: None,
            typed: None,
            resumed: false,
            swing: Swing::new(&needle, tip[0]),
            needle,
            edge: Edge::default(),
            along: None,
            unit,
            clock: now,
            tip,
            place: LEFT,
            ball: Weight::default(),
            speed: 0.,
            pulled: false,
            thread: [tip; NODES],
            before: [tip; NODES],
            settled: false,
        };
        chase.ball = Weight::resting(chase.goal());
        chase.lay();
        chase
    }
    /// Artwork with an outline for it lets the kitten go to the caret.
    pub fn with_outings(mut self, outline: Option<Outline>) -> Self {
        self.outline = outline;
        self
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
        let (from, to) = (self.knot(), self.end(self.player.yarn()));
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
            self.ball = Weight::resting(self.goal());
            self.perch = None;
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

    /// Somebody types, no matter what.
    pub fn key(&mut self, now: Instant) {
        self.advance(now);
        self.resumed |= self.typed.is_some_and(|last| last + PAUSE <= now);
        self.typed = Some(now);
        if self.called() {
            self.player.react(Input::Key, now);
            self.settled = false;
        }
    }
    /// Somebody writes here, or nobody writes any more.
    pub fn call(&mut self, spot: Option<&Spot>, now: Instant) {
        self.advance(now);
        let caret = spot.map(|spot| spot.caret);
        let resumes = self.resumed && self.caret != caret;
        // Once it crawls it goes along with the caret until it has caught up.
        let crawls = matches!(self.player.legs(), Legs::Walk(_));
        let old = self.perch.filter(|_| !crawls && !resumes);
        let perch = self.outline.zip(spot).and_then(|(outline, spot)| {
            outline.perch(old.map(|old| old.at), spot, self.unit)
        });
        if self.caret != caret {
            self.resumed = false;
            self.caret = caret;
        }
        if self.perch != perch {
            self.settled = false;
            self.plan(perch);
            self.perch = perch;
        }
    }
    /// Choose a way to a new place that does not lead over the candidates, which may cover
    /// everything between the new line and some height above it. From higher up the way leads
    /// around their left corner. From beside them it leads below the line and comes up on their
    /// left, which on the last line of a screen is out of sight.
    fn plan(&mut self, next: Option<Perch>) {
        let at = self.outing.as_ref().map_or(self.ball.at, |o| o.at.at);
        let leaps = self.perch.zip(next).is_none_or(|(old, new)| {
            let [dx, dy] = [0, 1].map(|i| (new.at[i] - old.at[i]).abs());
            dx > FAR * self.unit || dy > LEAN * self.unit
        });
        if !leaps {
            return;
        }
        self.route.clear();
        let Some((next, outline)) = next.zip(self.outline) else {
            return;
        };
        let [x, y] = next.at;
        // At the beginning of a new line that is in the same place no list is open yet.
        let along = (y - at[1]).abs() <= LEAN * self.unit;
        if let Some([_, top]) = next.list.filter(|_| at[0] > x && !along) {
            let left = x - AROUND * self.unit;
            let over = top - CLEAR * self.unit;
            if at[1] <= over {
                self.route.push_back([left, over]);
            } else {
                let under = next.below + (outline.height() + CLEAR) * self.unit;
                self.route.extend([[at[0], under], [left, under]]);
            }
            // Turn round there and come from the left.
            self.route.push_back([left, y]);
        }
    }
    /// Whether the kitten is wanted at the caret.
    pub fn called(&self) -> bool {
        self.perch.is_some()
    }
    /// Nobody watches: a kitten on an outing is back beside the needle at once.
    pub fn home(&mut self, now: Instant) {
        self.advance(now);
        if self.outing.take().is_some() {
            let left = self.player.faces_left(self.clock);
            self.player = self.player.anew(left, self.clock);
            self.lay();
        }
    }
    /// Where kitten and ball are while they are away from the needle.
    pub fn away(&self) -> Option<Point> {
        self.outing.as_ref().map(|outing| outing.at.at)
    }

    /// Whether anything but the pose changes by itself.
    pub fn moves(&self) -> bool {
        !self.settled
    }
    pub fn ball(&self) -> Point {
        self.ball.at
    }
    /// The frame that shows the needle.
    pub fn needle(&self) -> usize {
        self.needle.look(self.along, self.swing.x()).frame
    }
    /// The thread once the needle has moved on by `lead`, to a ball that is this far from the
    /// hotspot of the kitten. A kitten that plays moves it without making the thread swing.
    pub fn yarn(&self, lead: Point, ball: Point) -> [Point; NODES] {
        let (end, tied) = (self.end(ball), self.thread[NODES - 1]);
        let mut yarn = self.thread;
        for (i, node) in yarn.iter_mut().enumerate() {
            let k = 1. - i as f64 / (NODES - 1) as f64;
            let pulled = [0, 1].map(|j| (end[j] - tied[j]) * (1. - k));
            *node = [0, 1].map(|j| node[j] + lead[j] * k * k + pulled[j]);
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
        let clock = self.clock;
        let left = self.player.faces_left(clock);
        let place = if left { LEFT } else { RIGHT };
        self.place += (place - self.place) * (1. - (-H / CROSSING).exp());
        let before = self.ball.at;
        self.pull();
        let moved = [0, 1].map(|i| self.ball.at[i] - before[i]);
        let speed = moved[0].hypot(moved[1]) / H;
        self.speed += (speed - self.speed) * (1. - (-H / 0.03f64).exp());
        if self.outing.is_none() && self.speed >= CREEP * self.unit {
            let [dx, dy] = moved.map(|d| d / self.unit);
            self.player.react(Input::Move(dx, dy), clock);
        }
        let there = self.walk(moved.map(|d| d / H));
        let calm = self.swing.step(self.tip[0], needle_zoom(self.unit), H);
        let sway = self.hang();
        self.settled = !self.pulled
            && there
            && calm
            && sway < 0.004
            && (place - self.place).abs() < 0.5
            && self.speed < 1.;
    }

    /// Go on with an outing. The place of the ball beside the needle moves at this velocity.
    /// Returns whether kitten and ball are where they should be.
    fn walk(&mut self, velocity: Point) -> bool {
        let clock = self.clock;
        let starts = self.outing.is_none();
        let mut outing = match self.outing.take() {
            Some(outing) => outing,
            None if self.perch.is_none() => {
                self.player.seek(None, clock);
                return true;
            }
            None => Outing::new(self.ball),
        };
        let (goal, way, to) = match self.perch {
            Some(perch) => {
                let pass = PASS * self.unit;
                self.route
                    .pop_front_if(|by| apart(*by, outing.at.at) < pass);
                let by = self.route.front().copied();
                let way = Way::Line { to: perch.at, by };
                (Goal::Caret, way, by.unwrap_or(perch.at))
            }
            None => {
                let at = self.ball.at;
                (Goal::Needle, Way::Needle(Weight { at, velocity }), at)
            }
        };
        let [x, _] = outing.way(to);
        if starts && x.abs() > ASIDE * self.unit {
            self.player.set_off(x < 0., clock);
        }
        let moved = outing.step(&mut self.player, way, self.unit, H);
        let free = self.player.legs() == Legs::Free;
        if free && moved[0].hypot(moved[1]) >= CREEP * self.unit * H {
            let [dx, dy] = moved.map(|d| d / self.unit);
            self.player.react(Input::Move(dx, dy), clock);
        }
        let left = outing.way(to);
        let far = left[0].hypot(left[1]) / self.unit;
        // A place on the way is no place to stay.
        let bearing = Bearing {
            goal,
            far: if self.route.is_empty() {
                far
            } else {
                f64::INFINITY
            },
            way_left: left[0] < -ASIDE * self.unit,
            // On a line of text the kitten always faces the caret.
            end_left: false,
            line: if left[1].abs() <= LEAN * self.unit {
                Line::Same
            } else {
                Line::Other
            },
        };
        self.player.seek(Some(bearing), clock);
        let slip = [0, 1].map(|i| outing.at.velocity[i] - velocity[i]);
        let (near, slow) = HOME;
        if goal == Goal::Needle
            && free
            && far < near
            && slip[0].hypot(slip[1]) < slow * self.unit
        {
            self.ball = outing.at;
            self.pulled = true;
            return false;
        }
        // At its place it has no way to make, whatever it plays there.
        let plays = self.player.legs() == Legs::Still && far <= LEAN;
        let there = !outing.moves() && (plays || self.player.stays());
        self.outing = Some(outing);
        goal == Goal::Caret && there
    }

    /// Move the ball towards its place once the slack is used up.
    fn pull(&mut self) {
        let goal = self.goal();
        let way = [0, 1].map(|i| goal[i] - self.ball.at[i]);
        let far = way[0].hypot(way[1]);
        if !self.pulled {
            if far <= SLACK * self.unit {
                return;
            }
            self.pulled = true;
            // Mostly up or down: stay on this side.
            if way[0].abs() > 0.3 * far && self.outing.is_none() {
                self.player.set_off(way[0] < 0., self.clock);
            }
        }
        self.ball.pull(goal, [0.; 2], PULL, H);
        // A taut thread drags the ball along without giving it any swing.
        let (far, most) = (apart(self.ball.at, goal), LONG * self.unit);
        if far > most {
            self.ball.at = [0, 1]
                .map(|i| goal[i] + (self.ball.at[i] - goal[i]) * most / far);
        }
        let [vx, vy] = self.ball.velocity;
        if far < 4. * self.unit && vx.hypot(vy) < 30. * self.unit {
            self.pulled = false;
            self.ball.velocity = [0.; 2];
        }
    }

    /// Where the thread is tied to a ball that is this far from the hotspot of the kitten.
    fn end(&self, yarn: Point) -> Point {
        let at = self.away().unwrap_or(self.ball.at);
        [0, 1].map(|i| at[i] + yarn[i] * self.unit)
    }

    /// Let the thread hang between the needle and the ball, wherever that is. Returns the largest
    /// movement of a node.
    fn hang(&mut self) -> f64 {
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
        let (from, to) = (self.knot(), self.end(self.player.yarn()));
        let way = apart(from, to);
        let taut = way + (way * EASE).min(SAG * self.unit);
        let link = (LENGTH * self.unit).max(taut) / (NODES - 1) as f64;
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
