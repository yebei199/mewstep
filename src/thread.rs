// SPDX-License-Identifier: GPL-3.0-or-later
//! Draw the yarn as a smooth line with a white border.
use crate::theme::Picture;

type Point = [f64; 2];

const WIDTH: f64 = 1.7;
const BORDER: f64 = 3.4;
const CORAL: [f32; 3] = [242., 112., 95.];
const OPACITY: f32 = 0.85;
/// Straight pieces between two knots.
const PIECES: usize = 4;

/// A curve that starts at the first knot, ends at the last and rounds the ones between.
fn curve(knots: &[Point]) -> Vec<Point> {
    let middle = |a: Point, b: Point| [0, 1].map(|i| (a[i] + b[i]) / 2.);
    let mut line = vec![knots[0]];
    if let [_, end] = knots {
        line.push(*end);
    }
    for i in 1..knots.len() - 1 {
        let start = line[line.len() - 1];
        let end = if i + 2 == knots.len() {
            knots[i + 1]
        } else {
            middle(knots[i], knots[i + 1])
        };
        for piece in 1..=PIECES {
            let t = piece as f64 / PIECES as f64;
            let u = 1. - t;
            line.push([0, 1].map(|j| {
                u * u * start[j] + 2. * u * t * knots[i][j] + t * t * end[j]
            }));
        }
    }
    line
}

/// `unit` widens the line along with the kitten. The picture's position is global.
pub fn draw(knots: &[Point], unit: f64, scale: i32) -> Picture {
    let line = curve(knots);
    let reach = BORDER / 2. * unit + 1.;
    let span = |i: usize| {
        let values = line.iter().map(|p| p[i]);
        let low = values.clone().fold(f64::INFINITY, f64::min);
        let high = values.fold(f64::NEG_INFINITY, f64::max);
        ((low - reach).floor() as i32, (high + reach).ceil() as i32)
    };
    let ((left, right), (top, bottom)) = (span(0), span(1));
    let (width, height) = ((right - left) * scale, (bottom - top) * scale);
    let k = f64::from(scale);
    let place = |p: Point| {
        [
            ((p[0] - f64::from(left)) * k) as f32,
            ((p[1] - f64::from(top)) * k) as f32,
        ]
    };

    // The distance of every pixel near the line. Only a narrow box around each piece is visited.
    let mut distance = vec![f32::INFINITY; (width * height) as usize];
    let near = (reach * k) as f32;
    for ends in line.windows(2) {
        let (a, b) = (place(ends[0]), place(ends[1]));
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let long = (dx * dx + dy * dy).max(1e-6);
        let range = |a: f32, b: f32, most: i32| {
            let from = (a.min(b) - near).max(0.) as i32;
            from..((a.max(b) + near) as i32 + 1).min(most)
        };
        for y in range(a[1], b[1], height) {
            for x in range(a[0], b[0], width) {
                let (px, py) = (x as f32 + 0.5 - a[0], y as f32 + 0.5 - a[1]);
                let t = ((px * dx + py * dy) / long).clamp(0., 1.);
                let d = (px - dx * t).hypot(py - dy * t);
                let slot = &mut distance[(y * width + x) as usize];
                *slot = slot.min(d);
            }
        }
    }

    let cover = |d: f32, wide: f64| {
        ((wide * unit * k / 2.) as f32 - d + 0.5).clamp(0., 1.)
    };
    let mut pixels = Vec::with_capacity(distance.len() * 4);
    for d in distance {
        let yarn = cover(d, WIDTH);
        let paper = cover(d, BORDER) * OPACITY * (1. - yarn);
        for channel in CORAL {
            pixels.push((channel * yarn + 255. * paper + 0.5) as u8);
        }
        pixels.push((255. * (yarn + paper) + 0.5) as u8);
    }
    Picture {
        width,
        height,
        x: left,
        y: top,
        pixels,
    }
}
