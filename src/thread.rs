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

/// The smallest and the largest value.
fn span(values: impl Iterator<Item = f64> + Clone) -> (f64, f64) {
    let low = values.clone().fold(f64::INFINITY, f64::min);
    (low, values.fold(f64::NEG_INFINITY, f64::max))
}
/// Width and height of the curve, without its own thickness.
pub fn size(knots: &[Point]) -> Point {
    let line = curve(knots);
    [0, 1].map(|i| {
        let (low, high) = span(line.iter().map(|p| p[i]));
        high - low
    })
}
/// The part of a line between two places along an axis.
fn cut(line: &[Point], axis: usize, from: f64, to: f64) -> Vec<Point> {
    let mut points = vec![];
    for ends in line.windows(2) {
        let (a, b) = (ends[0], ends[1]);
        let long = b[axis] - a[axis];
        let (start, end) = span([a[axis], b[axis]].into_iter());
        if end < from || start > to {
            continue;
        }
        if long == 0. {
            points.extend([a, b]);
            continue;
        }
        for place in [from, to] {
            let t = ((place - a[axis]) / long).clamp(0., 1.);
            points.push([0, 1].map(|i| a[i] + (b[i] - a[i]) * t));
        }
    }
    points
}

/// Strip number `part.0` of `part.1`, side by side along the longer side of the curve. Across the
/// screen they have far fewer pixels than one picture. `unit` widens the line along with the
/// kitten. The place of the picture is global.
pub fn draw(
    knots: &[Point],
    part: (usize, usize),
    unit: f64,
    scale: i32,
) -> Picture {
    let line = curve(knots);
    let reach = BORDER / 2. * unit + 1.;
    let wide = |points: &[Point], i: usize| {
        let (low, high) = span(points.iter().map(|p| p[i]));
        ((low - reach).floor() as i32, (high + reach).ceil() as i32)
    };
    let mut sides = [wide(&line, 0), wide(&line, 1)];
    let along = usize::from(sides[1].1 - sides[1].0 > sides[0].1 - sides[0].0);
    let (low, high) = sides[along];
    let parts = part.1 as i32;
    let long = (high - low).max(parts);
    let edge = |n: usize| low + long * n as i32 / parts;
    sides[along] = (edge(part.0), edge(part.0 + 1));
    let [from, to] = [part.0, part.0 + 1].map(|n| f64::from(edge(n)));
    let inside = cut(&line, along, from - reach, to + reach);
    sides[1 - along] = wide(&inside, 1 - along);
    let [(left, right), (top, bottom)] = sides;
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
            from..((a.max(b) + near).max(-1.) as i32 + 1).min(most)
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
    let mut pixels = vec![0; distance.len() * 4];
    for (pixel, d) in pixels.as_chunks_mut::<4>().0.iter_mut().zip(distance) {
        if d > near {
            continue;
        }
        let yarn = cover(d, WIDTH);
        let paper = cover(d, BORDER) * OPACITY * (1. - yarn);
        let all = [CORAL[0], CORAL[1], CORAL[2], 255.];
        for (channel, color) in pixel.iter_mut().zip(all) {
            *channel = (color * yarn + 255. * paper + 0.5) as u8;
        }
    }
    Picture {
        width,
        height,
        x: left,
        y: top,
        pixels,
    }
}
