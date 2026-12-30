// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the pointer has just been, to tell where it will be when a picture appears.
use std::collections::VecDeque;
use std::time::{Duration, Instant};

type Point = [f64; 2];

/// The speed is taken over this long. Motions can arrive in bunches, so the time between two of
/// them says nothing.
const WINDOW: Duration = Duration::from_millis(20);
/// A pointer that has not moved for this long has stopped.
const STOPPED: Duration = Duration::from_millis(30);
/// The usual time between two motions of a slow mouse. A longer silence counts as slowing down.
const SILENCE: Duration = Duration::from_millis(10);

#[derive(Default)]
pub struct Trail {
    points: VecDeque<(Instant, Point)>,
}

impl Trail {
    pub fn add(&mut self, at: Instant, to: Point) {
        if self.silence(at).is_some_and(|gap| gap > STOPPED) {
            self.points.clear();
        }
        self.points.push_back((at, to));
        while self.points.get(1).is_some_and(|p| p.0 + WINDOW <= at) {
            self.points.pop_front();
        }
    }

    fn silence(&self, now: Instant) -> Option<Duration> {
        let last = self.points.back()?;
        Some(now.saturating_duration_since(last.0))
    }

    /// How far the pointer will go in this time if it keeps its speed.
    pub fn ahead(&self, now: Instant, time: Duration) -> Point {
        let (Some(first), Some(last), Some(silence)) =
            (self.points.front(), self.points.back(), self.silence(now))
        else {
            return [0.; 2];
        };
        let took = last.0.saturating_duration_since(first.0)
            + silence.saturating_sub(SILENCE);
        if silence > STOPPED || took < Duration::from_millis(1) {
            return [0.; 2];
        }
        let share = time.as_secs_f64() / took.as_secs_f64();
        [0, 1].map(|i| (last.1[i] - first.1[i]) * share)
    }
}
