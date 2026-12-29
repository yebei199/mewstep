// SPDX-License-Identifier: GPL-3.0-or-later
//! Local scheduling probe. Does not measure scanout or compositor rendering.
use cat_cursor::{Cat, Input, pixels};
use std::io::{self, Write};
use std::time::{Duration, Instant};
use std::{hint, thread};

fn main() -> io::Result<()> {
    let mut cat = Cat::new(Instant::now());
    let warm = Instant::now();
    let mut now = warm;
    let mut steps = 0;
    while now - warm < Duration::from_secs(1) {
        cat.react(Input::Move(-1.), now);
        let (pose, left, next) = cat.sample(now);
        hint::black_box(pixels(pose, left));
        thread::sleep(next.saturating_duration_since(Instant::now()));
        now = Instant::now();
    }
    let start = now;
    let mut costs = Vec::new();
    let mut missed = 0;
    while now - start < Duration::from_secs(5) {
        cat.react(Input::Move(-1.), now);
        let (pose, left, next) = cat.sample(now);
        hint::black_box(pixels(pose, left));
        costs.push(now.elapsed().as_nanos());
        steps += 1;
        thread::sleep(next.saturating_duration_since(Instant::now()));
        now = Instant::now();
        missed += (now.saturating_duration_since(next).as_nanos() * 120
            / 1_000_000_000) as u64;
    }
    costs.sort_unstable();
    writeln!(
        io::stdout().lock(),
        "{steps} samples in {:.3}s, {missed} missed ticks, p99 CPU path {} ns",
        (now - start).as_secs_f64(),
        costs[costs.len() * 99 / 100]
    )
}
