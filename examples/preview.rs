// SPDX-License-Identifier: GPL-3.0-or-later
//! Stream one 120 Hz sequence of native premultiplied textures.
use cat_cursor::{Cat, Input, pixels};
use std::io::{self, Write};
use std::time::{Duration, Instant};
fn main() -> io::Result<()> {
    let epoch = Instant::now();
    let mut cat = Cat::new(epoch);
    let mut out = io::BufWriter::new(io::stdout().lock());
    for tick in 0..960u64 {
        let now =
            epoch + Duration::from_nanos((tick * 1_000_000_000).div_ceil(120));
        if tick < 240 {
            cat.react(Input::Move(if tick < 120 { -1. } else { 1. }), now);
        }
        if tick == 360 {
            cat.react(Input::Press, now);
        }
        let (pose, left, _) = cat.sample(now);
        out.write_all(&pixels(pose, left))?;
    }
    out.flush()
}
