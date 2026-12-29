// SPDX-License-Identifier: GPL-3.0-or-later
//! Sample baked poses on an absolute clock. Missed deadlines skip frames.
#[path = "cat/art.rs"]
mod art;
pub use art::{DOT, Pose, SIZE, dot, pixels};
use art::{ENTRIES, LIE, RUN, SIT, TAP, TURN, VIEWS};
use std::time::{Duration, Instant};

const HZ: usize = 120;
const SECOND: usize = 1_000_000_000;
const SETTLE: usize = 14;
const QUIET: usize = 378;
const ENTRY: usize = RUN / ENTRIES;

/// Horizontal motion sets facing; a button press starts a single bat.
#[derive(Clone, Copy)]
pub enum Input {
    Move(f64),
    Press,
}

#[derive(Clone, Copy)]
enum Action {
    Sleep,
    Lie,
    Rise(usize),
    Idle,
    Tap,
    Sit,
    Stand(usize),
    Run(usize),
    Pivot(usize),
}

/// One pointer's animation state. Only input handlers write it.
#[derive(Clone, Copy)]
pub struct Cat {
    epoch: Instant,
    start: usize,
    last: usize,
    action: Action,
    left: bool,
    target_left: bool,
    opposite: f64,
}
impl Cat {
    /// Load the atlas before the first cursor draw.
    pub fn new(now: Instant) -> Self {
        art::prepare();
        Self {
            epoch: now,
            start: 0,
            last: 0,
            action: Action::Sleep,
            left: true,
            target_left: true,
            opposite: 0.,
        }
    }
    fn tick(&self, now: Instant) -> usize {
        let d = now.saturating_duration_since(self.epoch);
        d.as_secs() as usize * HZ + d.subsec_nanos() as usize * HZ / SECOND
    }
    fn deadline(&self, tick: usize) -> Instant {
        self.epoch
            + Duration::new(
                (tick / HZ) as u64,
                ((tick % HZ * SECOND).div_ceil(HZ)) as u32,
            )
    }
    fn enter(&mut self, action: Action, start: usize) {
        self.action = action;
        self.start = start;
    }
    /// Preserve stride across bursts and finish a committed turn before changing direction.
    pub fn react(&mut self, input: Input, now: Instant) {
        let tick = self.tick(now);
        self.advance(tick);
        let elapsed = tick - self.start;
        self.last = tick;
        if matches!(input, Input::Press) {
            self.enter(Action::Tap, tick);
            return;
        }
        let Input::Move(dx) = input else { return };
        if dx != 0. {
            if (dx < 0.) == self.target_left {
                self.opposite = 0.;
            } else {
                self.opposite += dx.abs();
                if self.opposite >= 3.
                    || matches!(self.action, Action::Sleep | Action::Idle)
                {
                    self.target_left = dx < 0.;
                    self.opposite = 0.;
                }
            }
        }
        match self.action {
            Action::Sleep => self.enter(Action::Rise(LIE - 1), tick),
            Action::Lie => self.enter(Action::Rise(elapsed), tick),
            Action::Idle => self.enter(Action::Stand(SIT - 1), tick),
            Action::Sit => self.enter(Action::Stand(elapsed), tick),
            _ => {}
        }
    }
    fn next_action(&self) -> Option<(usize, Action)> {
        let start = self.start;
        Some(match self.action {
            Action::Sleep => return None,
            Action::Lie => (start + LIE, Action::Sleep),
            Action::Idle => (start.max(self.last + QUIET), Action::Lie),
            Action::Sit => (start + SIT, Action::Idle),
            Action::Rise(from) => {
                (start + from.div_ceil(4), Action::Stand(SIT - 1))
            }
            Action::Stand(from) => (start + from.div_ceil(3), Action::Run(0)),
            Action::Tap => {
                let next = if self.last + SETTLE >= start + TAP {
                    Action::Stand(SIT - 1)
                } else {
                    Action::Idle
                };
                (start + TAP, next)
            }
            Action::Pivot(i) => (start + TURN, Action::Run(i * ENTRY + TURN)),
            Action::Run(phase) => {
                if self.target_left != self.left {
                    let step = phase + (self.last.max(start) - start);
                    let boundary = step.div_ceil(ENTRY) * ENTRY;
                    (
                        start + boundary - phase,
                        Action::Pivot(boundary % RUN / ENTRY),
                    )
                } else {
                    let end = self.last.saturating_sub(start) + SETTLE;
                    let boundary = (phase + end).div_ceil(RUN) * RUN;
                    (start + boundary - phase, Action::Sit)
                }
            }
        })
    }
    fn advance(&mut self, tick: usize) {
        while let Some((at, next)) = self.next_action() {
            if at > tick {
                break;
            }
            if matches!(self.action, Action::Pivot(_)) {
                self.left = !self.left;
            }
            self.enter(next, at);
        }
    }
    fn pose(&self, i: usize) -> Pose {
        match self.action {
            Action::Sleep => Pose::sleep(i / 4),
            Action::Lie => Pose::lie(i),
            Action::Rise(from) => Pose::lie(from.saturating_sub(i * 4)),
            Action::Idle => Pose::idle(i / 2),
            Action::Tap => Pose::tap(i),
            Action::Sit => Pose::sit(i),
            Action::Stand(from) => Pose::sit(from.saturating_sub(i * 3)),
            Action::Pivot(entry) => Pose::turn(entry, i),
            Action::Run(phase) => {
                let braking = self.start + i >= self.last + SETTLE;
                let view = if self.left != self.target_left {
                    VIEWS - 1
                } else if braking {
                    (RUN - 1 - (phase + i) % RUN).min(VIEWS - 1)
                } else if phase == 0 {
                    i.min(VIEWS - 1)
                } else {
                    VIEWS - 1
                };
                Pose::run(phase + i, view)
            }
        }
    }
    /// Round up to an output boundary without accumulating per-frame rounding error.
    pub fn repaint_at(
        &self,
        now: Instant,
        period: Option<Duration>,
    ) -> Instant {
        let next = self.sample(now).2;
        let Some(period) = period.filter(|p| !p.is_zero()) else {
            return next;
        };
        let grid = period.as_nanos();
        let offset = (next - self.epoch).as_nanos();
        let delay = (grid - offset % grid) % grid;
        next + Duration::from_nanos(delay as u64)
    }

    /// Return a texture, reflection and the first pending sample time.
    pub fn sample(&self, now: Instant) -> (Pose, bool, Instant) {
        let mut state = *self;
        let tick = self.tick(now);
        state.advance(tick);
        let i = tick - state.start;
        let stride = match state.action {
            Action::Sleep => 4,
            Action::Idle => 2,
            _ => 1,
        };
        let mut next = tick + stride - i % stride;
        if let Some((at, _)) = state.next_action() {
            next = next.min(at);
        }
        (state.pose(i), state.left, self.deadline(next))
    }
}
