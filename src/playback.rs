// SPDX-License-Identifier: GPL-3.0-or-later
//! Walk a theme's state graph on a monotonic clock without accumulating frame delays.
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::graph::{Goal, Graph, When};
use crate::theme::Pose;

const SECOND: usize = 1_000_000_000;
/// Moves further apart than this start a new burst of travel.
const BURST: f64 = 0.15;
/// How long a click or a scroll waits for a state that can answer it.
const LATCH: f64 = 0.7;
/// Smoothing of the ball's velocity and of the tilt, in seconds.
const VELOCITY: f64 = 0.04;
const TILT: f64 = 0.12;
/// The steepest tilt, in radians. Horizontal speed below `LEVEL` px/s counts as `LEVEL`.
const STEEP: f64 = 0.42;
const LEVEL: f64 = 130.;
/// The ball has to roll back this far before a runner turns.
const RETURN: f64 = 24.;
/// The gallop as drawn fits this speed in px/s. It slows down and speeds up within limits.
const CRUISE: f64 = 380.;
const PACE: (f64, f64) = (0.75, 1.35);
/// Scrolling adds this much excitement per notch, up to a maximum, and loses it every second.
const NOTCH: f64 = 0.4;
const THRILL: f64 = 3.2;
const FADE: f64 = 0.9;
const KEEN: f64 = 2.6;
/// Every rule has a deadline, so the walk settles into a loop long before this many seconds.
pub const HORIZON: usize = 60;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Input {
    /// The ball rolled this far.
    Move(f64, f64),
    Press,
    /// Wheel notches. Touchpads send fractions.
    Scroll(f64),
}

/// Where the kitten wants to be, seen from where it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bearing {
    pub goal: Goal,
    /// Pixels to go.
    pub far: f64,
    /// Which side it faces on the way, and which once it is there.
    pub way_left: bool,
    pub end_left: bool,
    /// The goal itself is on the move.
    pub rolling: bool,
}

/// One pointer's animation state. Only input handlers write it.
#[derive(Clone)]
pub struct Player {
    graph: Arc<Graph>,
    epoch: Instant,
    tick: usize,
    state: usize,
    entry: usize,
    /// The tick at which the current state would have shown its first frame.
    start: isize,
    left: bool,
    target_left: bool,
    opposite: f64,
    velocity: [f64; 2],
    moved_at: Option<Instant>,
    /// Ticks of the most recent inputs.
    moved: Option<usize>,
    scrolled: Option<usize>,
    any: usize,
    travel: f64,
    press: Option<usize>,
    scroll: Option<usize>,
    excitement: f64,
    tilt: f64,
    /// Frames a runner is ahead of the clock, less than one.
    ahead: f64,
    bearing: Option<Bearing>,
}

impl Player {
    pub fn new(graph: Arc<Graph>, now: Instant) -> Self {
        let start = graph.start;
        Self::starting(graph, start, true, now)
    }

    pub fn starting(
        graph: Arc<Graph>,
        state: usize,
        left: bool,
        now: Instant,
    ) -> Self {
        Self {
            state,
            graph,
            epoch: now,
            tick: 0,
            entry: 0,
            start: 0,
            left,
            target_left: left,
            opposite: 0.,
            velocity: [0.; 2],
            moved_at: None,
            moved: None,
            scrolled: None,
            any: 0,
            travel: 0.,
            press: None,
            scroll: None,
            excitement: 0.,
            tilt: 0.,
            ahead: 0.,
            bearing: None,
        }
    }

    fn at(&self, now: Instant) -> usize {
        let hz = usize::from(self.graph.fps);
        let d = now.saturating_duration_since(self.epoch);
        d.as_secs() as usize * hz + d.subsec_nanos() as usize * hz / SECOND
    }

    fn deadline(&self, tick: usize) -> Instant {
        let hz = usize::from(self.graph.fps);
        self.epoch
            + Duration::new(
                (tick / hz) as u64,
                (tick % hz * SECOND).div_ceil(hz) as u32,
            )
    }

    /// The user is there, even if the ball has not moved.
    pub fn touch(&mut self, now: Instant) {
        self.advance(self.at(now));
        self.any = self.tick;
    }

    /// The ball is about to roll. A resting kitten sets off to the right side at once.
    pub fn set_off(&mut self, left: bool, now: Instant) {
        self.advance(self.at(now));
        let on = &self.graph.states[self.state].on;
        if on.iter().all(|rule| rule.when != When::Back) {
            self.target_left = left;
            self.opposite = 0.;
        }
    }

    pub fn faces_left(&mut self, now: Instant) -> bool {
        self.advance(self.at(now));
        self.left
    }

    /// Somebody else on the same clock, in this state.
    pub fn other(&self, state: &str, left: bool, now: Instant) -> Self {
        let state = self.graph.find(state).unwrap_or(self.graph.start);
        Self::starting(Arc::clone(&self.graph), state, left, now)
    }
    /// The same kitten as in the beginning.
    pub fn anew(&self, left: bool, now: Instant) -> Self {
        let graph = Arc::clone(&self.graph);
        Self::starting(graph, self.graph.start, left, now)
    }

    /// Whether the picture shows the kitten without its ball.
    pub fn apart(&mut self, now: Instant) -> bool {
        self.advance(self.at(now));
        self.graph.states[self.state].apart
    }

    /// Whether the kitten sits or lies where it is, so that it cannot change its place.
    pub fn rests(&self) -> bool {
        let state = &self.graph.states[self.state];
        state.loops() && !state.lean
    }
    /// Whether it rests and has no reason to get up yet.
    pub fn stays(&self) -> bool {
        let on = &self.graph.states[self.state].on;
        self.rests() && !on.iter().any(|rule| self.holds(rule.when))
    }
    /// It has come back to a resting ball. How it got there is no reason to run.
    pub fn arrive(&mut self) {
        self.moved = None;
        self.travel = 0.;
    }

    pub fn tilt(&self) -> f64 {
        self.tilt
    }

    /// Tell the kitten where it wants to be.
    pub fn seek(&mut self, bearing: Option<Bearing>, now: Instant) {
        self.advance(self.at(now));
        self.bearing = bearing;
        if let Some(bearing) = bearing
            && self.graph.states[self.state].apart
        {
            self.target_left = bearing.way_left;
            self.opposite = 0.;
        }
    }

    pub fn react(&mut self, input: Input, now: Instant) {
        self.advance(self.at(now));
        let tick = self.tick;
        let hz = f64::from(self.graph.fps);
        match input {
            Input::Move(dx, dy) => {
                if dx == 0. && dy == 0. {
                    return;
                }
                let gap = self.moved_at.map_or(f64::INFINITY, |at| {
                    now.saturating_duration_since(at).as_secs_f64()
                });
                if gap > BURST {
                    self.travel = 0.;
                    self.velocity = [0.; 2];
                }
                self.travel += dx.hypot(dy);
                let dt = gap.clamp(0.001, 1. / hz);
                let k = 1. - (-dt / VELOCITY).exp();
                for (v, d) in self.velocity.iter_mut().zip([dx, dy]) {
                    *v += (d / dt - *v) * k;
                }
                self.moved_at = Some(now);
                self.moved = Some(tick);
                // A jittering ball must not reverse the gait.
                if dx != 0. && (dx < 0.) != self.target_left {
                    self.opposite += dx.abs();
                    if self.opposite >= RETURN {
                        self.target_left = dx < 0.;
                        self.opposite = 0.;
                    }
                } else {
                    self.opposite = (self.opposite - dx.abs()).max(0.);
                }
            }
            Input::Press => self.press = Some(tick),
            // Lifting the fingers off a touchpad sends an empty scroll.
            Input::Scroll(0.) => return,
            Input::Scroll(notches) => {
                self.scroll = Some(tick);
                self.scrolled = Some(tick);
                self.excitement =
                    (self.excitement + NOTCH * notches.abs()).min(THRILL);
            }
        }
        self.any = tick;
    }

    fn since(&self, at: Option<usize>) -> f64 {
        at.map_or(f64::INFINITY, |at| {
            self.tick.saturating_sub(at) as f64 / f64::from(self.graph.fps)
        })
    }

    fn holds(&self, when: When) -> bool {
        match when {
            When::Move { travel, about } => {
                self.since(self.moved) <= BURST
                    && self.travel >= travel
                    && (!about || self.left != self.target_left)
            }
            When::Still { ms } => {
                self.since(self.moved) * 1000. >= f64::from(ms)
            }
            When::Back => self.left != self.target_left,
            When::Press => self.since(self.press) <= LATCH,
            When::Scroll => self.since(self.scroll) <= LATCH,
            When::Keen => self.excitement >= KEEN,
            When::Calm { ms } => {
                self.since(self.scrolled) * 1000. >= f64::from(ms)
            }
            When::Quiet { ms } => {
                self.since(Some(self.any)) * 1000. >= f64::from(ms)
            }
            When::Off { .. } | When::Near { .. } | When::Caught { .. } => {
                self.bearing.is_some_and(|b| self.leads(b, when))
            }
        }
    }

    /// The conditions about the goal.
    fn leads(&self, b: Bearing, when: When) -> bool {
        match when {
            When::Off { goal, by, about } => {
                b.goal == goal
                    && b.far >= by
                    && (!about || self.left != b.way_left)
            }
            When::Near { goal, by, about } => {
                b.goal == goal
                    && !b.rolling
                    && b.far <= by
                    && (!about || self.left != b.end_left)
            }
            When::Caught { by } => {
                b.goal == Goal::Ball
                    && b.rolling
                    && b.far <= by
                    && self.left == b.end_left
            }
            _ => false,
        }
    }

    /// Whole frames shown since the current state began.
    fn local(&self) -> usize {
        (self.tick as isize - self.start) as usize
            / usize::from(self.graph.states[self.state].hold)
    }

    fn enter(&mut self, state: usize, entry: usize, at: usize) {
        self.state = state;
        self.entry = entry;
        self.start = self.tick as isize
            - (at * usize::from(self.graph.states[state].hold)) as isize;
    }

    /// One tick: follow at most one edge of the graph.
    fn step(&mut self) {
        self.tick += 1;
        let hz = f64::from(self.graph.fps);
        self.excitement = (self.excitement - FADE / hz).max(0.);
        let graph = Arc::clone(&self.graph);
        let state = &graph.states[self.state];
        if state.lean && state.loops() {
            let [x, y] = self.velocity;
            let pace = (x.hypot(y) / CRUISE).clamp(PACE.0, PACE.1);
            self.ahead += pace - 1.;
            self.start -= self.ahead.trunc() as isize;
            self.ahead = self.ahead.fract();
        }
        let local = self.local();
        if let Some(rule) = state.on.iter().find(|rule| self.holds(rule.when)) {
            match rule.when {
                When::Press => self.press = None,
                When::Scroll => self.scroll = None,
                _ => (),
            }
            // Take the entry baked for the pose nearest to the one on screen.
            let shown = if state.loops() {
                local % state.count
            } else {
                local.min(state.count)
            };
            let near = (shown * rule.entries + state.count / 2) / state.count;
            let entry = if state.loops() {
                near % rule.entries
            } else {
                near.min(rule.entries - 1)
            };
            self.enter(rule.go, entry, 0);
        } else if local >= state.count && !state.loops() {
            let then = state.then;
            self.left ^= state.flip;
            let count = graph.states[then.go].count;
            self.enter(then.go, 0, (then.at + then.step * self.entry) % count);
        }
        let want = if graph.states[self.state].lean
            && self.since(self.moved) <= BURST
        {
            let [x, y] = self.velocity;
            y.atan2(x.abs() + LEVEL).clamp(-STEEP, STEEP)
        } else {
            0.
        };
        self.tilt += (want - self.tilt) * (1. - (-1. / (hz * TILT)).exp());
        if want == 0. && self.tilt.abs() < 0.004 {
            self.tilt = 0.;
        }
    }

    fn advance(&mut self, tick: usize) {
        // After a long absence only the last stretch can matter, once every timeout has passed.
        let settle = HORIZON * usize::from(self.graph.fps);
        for _ in 0..tick.saturating_sub(self.tick).min(settle) {
            self.step();
        }
        let skipped = tick.saturating_sub(self.tick);
        self.tick += skipped;
        self.start += skipped as isize;
    }

    pub fn sample(&self, now: Instant) -> Sample {
        let mut p = self.clone();
        p.advance(self.at(now));
        let state = &p.graph.states[p.state];
        let hold = usize::from(state.hold);
        let local = p.local();
        let next = if p.tilt != 0. {
            1
        } else {
            hold - (p.tick as isize - p.start) as usize % hold
        };
        Sample {
            pose: Pose {
                frame: state.first
                    + p.entry * state.count
                    + local % state.count,
                mirror: p.left,
                tilt: p.tilt,
                ..Pose::default()
            },
            apart: state.apart,
            deadline: p.deadline(p.tick + next),
        }
    }

    #[cfg(test)]
    pub fn state(&self, now: Instant) -> String {
        let mut p = self.clone();
        p.advance(self.at(now));
        p.graph.states[p.state].name.clone()
    }
}

pub struct Sample {
    pub pose: Pose,
    /// The pose shows the kitten without its ball.
    pub apart: bool,
    /// When the next pose is due.
    pub deadline: Instant,
}
