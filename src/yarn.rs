// SPDX-License-Identifier: GPL-3.0-or-later
//! The ball turns as far as it rolls. The artwork shows it without the gaps between its strands.
//! They are laid over it here, turned by any angle, wherever nothing covers the ball.
use serde::Deserialize;

use crate::{Result, ensure};

/// What the artwork has to say about its ball.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Yarn {
    /// The picture of the gaps, with its hotspot in the middle of the ball.
    pub frame: usize,
    /// In pixels at the size the artwork was made for.
    pub radius: f64,
    /// Pixels of that picture for each of these.
    pub zoom: f64,
}
impl Yarn {
    pub fn check(&self, frames: usize) -> Result<()> {
        ensure!(self.frame < frames, "the picture of the yarn is missing");
        ensure!(
            (1. ..=1000.).contains(&self.radius)
                && (0.01..=100.).contains(&self.zoom),
            "the ball has an impossible size"
        );
        Ok(())
    }
}

/// The colors of the ball and of its gaps.
const CORAL: [f32; 3] = [242., 112., 95.];
const CREAM: [f32; 3] = [255., 241., 222.];

/// How much of a premultiplied pixel is ball. Nothing else near it is much more red than blue.
fn coral(pixel: &[u8; 4]) -> f32 {
    let warmth = |[r, _, b]: [f32; 3]| r - b;
    let seen = f32::from(pixel[0]) - f32::from(pixel[2]);
    let (none, all) = (warmth(CREAM), warmth(CORAL));
    ((seen - none) / (all - none)).clamp(0., 1.)
}

/// The gaps, and how to find a point of theirs.
pub struct Gaps {
    pub size: (u32, u32),
    /// From 0 to 1.
    pub cover: Vec<f32>,
    pub hotspot: (f64, f64),
}
impl Gaps {
    /// The bilinear sample at this distance from the middle.
    fn at(&self, x: f64, y: f64) -> f32 {
        let (u, v) = (x + self.hotspot.0 - 0.5, y + self.hotspot.1 - 0.5);
        let (left, top) = (u.floor(), v.floor());
        let (fx, fy) = ((u - left) as f32, (v - top) as f32);
        let get = |x: f64, y: f64| {
            let (w, h) = (f64::from(self.size.0), f64::from(self.size.1));
            if (0. ..w).contains(&x) && (0. ..h).contains(&y) {
                self.cover[(y * w + x) as usize]
            } else {
                0.
            }
        };
        let row = |y| get(left, y) * (1. - fx) + get(left + 1., y) * fx;
        row(top) * (1. - fy) + row(top + 1.) * fy
    }

    /// Lay them over a ball in a picture `width` pixels wide. The middle and the radius are in
    /// pixels of the picture, and `zoom` is how many pixels of the gaps make one of those.
    pub fn lay(
        &self,
        pixels: &mut [u8],
        width: usize,
        [x, y]: [f64; 2],
        radius: f64,
        zoom: f64,
        angle: f64,
    ) {
        let height = pixels.len() / 4 / width.max(1);
        let (sin, cos) = angle.sin_cos();
        let taps = (zoom / 1.5).ceil().clamp(1., 6.) as usize;
        let range = |middle: f64, most: usize| {
            let from = (middle - radius).floor().max(0.) as usize;
            from..((middle + radius).ceil().max(0.) as usize).min(most)
        };
        for row in range(y, height) {
            for column in range(x, width) {
                let i = (row * width + column) * 4;
                let pixel: &mut [u8; 4] =
                    (&mut pixels[i..i + 4]).try_into().expect("four bytes");
                let ball = coral(pixel);
                if ball == 0. {
                    continue;
                }
                let mut gap = 0.;
                for tap in 0..taps * taps {
                    let part = |n: usize| (n as f64 + 0.5) / taps as f64;
                    let dx = column as f64 + part(tap % taps) - x;
                    let dy = row as f64 + part(tap / taps) - y;
                    gap += self.at(
                        (dx * cos + dy * sin) * zoom,
                        (dy * cos - dx * sin) * zoom,
                    );
                }
                let share = ball * gap / (taps * taps) as f32;
                for c in 0..3 {
                    let more = (CREAM[c] - CORAL[c]) * share;
                    pixel[c] = (f32::from(pixel[c]) + more + 0.5)
                        .min(f32::from(pixel[3]))
                        as u8;
                }
            }
        }
    }
}
