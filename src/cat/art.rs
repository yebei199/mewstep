// SPDX-License-Identifier: GPL-3.0-or-later
//! Offline atlas, in the order written by unicat/native.mjs.
use std::io::Cursor;
use std::sync::OnceLock;

pub const SIZE: i32 = 72;
const WIDTH: usize = SIZE as usize;
const COLUMNS: usize = 4;
pub(super) const IDLE: usize = 192;
pub(super) const SLEEP: usize = 96;
pub(super) const LIE: usize = 104;
pub(super) const SIT: usize = 64;
pub(super) const TAP: usize = 64;
pub(super) const RUN: usize = 48;
pub(super) const TURN: usize = 32;
pub(super) const ENTRIES: usize = 8;
pub(super) const VIEWS: usize = 11;
const FIRST_RUN: usize = IDLE + SLEEP + LIE + SIT + TAP;
const SIDE_RUN: usize = FIRST_RUN + 2 * (VIEWS - 1);
const FIRST_TURN: usize = SIDE_RUN + RUN;
const COUNT: usize = FIRST_TURN + TURN * ENTRIES;
const ROW: usize = WIDTH * 4;
const BYTES: usize = COUNT * ROW * WIDTH;
static DATA: OnceLock<Vec<u8>> = OnceLock::new();

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Pose(usize);
impl Pose {
    pub(super) fn idle(i: usize) -> Self {
        Self(i % IDLE)
    }
    pub(super) fn sleep(i: usize) -> Self {
        Self(IDLE + i % SLEEP)
    }
    pub(super) fn lie(i: usize) -> Self {
        Self(IDLE + SLEEP + i)
    }
    pub(super) fn sit(i: usize) -> Self {
        Self(IDLE + SLEEP + LIE + i)
    }
    pub(super) fn tap(i: usize) -> Self {
        Self(FIRST_RUN - TAP + i)
    }
    pub(super) fn run(i: usize, view: usize) -> Self {
        let phase = i % RUN;
        if view == VIEWS - 1 {
            return Self(SIDE_RUN + phase);
        }
        let braking = phase >= RUN / 2;
        debug_assert_eq!(view, if braking { RUN - 1 - phase } else { phase });
        Self(FIRST_RUN + view * 2 + usize::from(braking))
    }
    /// Keep the target in front of the paws while rotating through a reversal.
    pub fn offset(self, left: bool) -> (f64, f64) {
        let reach = if self.0 >= FIRST_TURN {
            let phase =
                ((self.0 - FIRST_TURN) % TURN) as f64 / (TURN - 1) as f64;
            0.37 * (phase * std::f64::consts::PI).cos()
        } else if self.0 >= SIDE_RUN {
            0.37
        } else if self.0 >= FIRST_RUN {
            0.26 + 0.11 * ((self.0 - FIRST_RUN) / 2) as f64 / (VIEWS - 1) as f64
        } else {
            0.26
        };
        let x = if left { reach } else { -reach };
        ((x - 0.5) * f64::from(SIZE), -0.8 * f64::from(SIZE))
    }
    pub(super) fn turn(entry: usize, i: usize) -> Self {
        Self(FIRST_TURN + entry * TURN + i)
    }
}

/// A dark center with a white rim, both centered on the pointer.
pub const DOT: i32 = 10;
pub fn dot() -> [u8; (DOT * DOT * 4) as usize] {
    let mut data = [0; (DOT * DOT * 4) as usize];
    for (i, pixel) in data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let x = (i % DOT as usize) as f64 + 0.5 - f64::from(DOT) / 2.;
        let y = (i / DOT as usize) as f64 + 0.5 - f64::from(DOT) / 2.;
        let d = x.hypot(y);
        let alpha = (5. - d).clamp(0., 1.);
        let white = (d - 2.5).clamp(0., 1.);
        let level = ((20. + 235. * white) * alpha).round() as u8;
        *pixel = [level, level, level, (alpha * 255.).round() as u8];
    }
    data
}

fn decode() -> Vec<u8> {
    let png = include_bytes!("kitten.png");
    let mut decoder = png::Decoder::new(Cursor::new(png));
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().expect("embedded kitten header");
    let mut rgba = vec![0; BYTES];
    let info = reader
        .next_frame(&mut rgba)
        .expect("embedded kitten frames");
    assert_eq!(
        (info.width as usize, info.height as usize),
        (WIDTH * COLUMNS, WIDTH * COUNT / COLUMNS)
    );
    assert_eq!(info.color_type, png::ColorType::Rgba);
    assert_eq!(info.bit_depth, png::BitDepth::Eight);
    for p in rgba.as_chunks_mut::<4>().0 {
        let alpha = u16::from(p[3]);
        for v in &mut p[..3] {
            *v = ((u16::from(*v) * alpha + 127) / 255) as u8;
        }
    }
    rgba
}

pub(super) fn prepare() {
    DATA.get_or_init(decode);
}

/// Smithay expects premultiplied ABGR8888 (RGBA bytes on little endian hosts).
pub fn pixels(pose: Pose, left: bool) -> [u8; ROW * WIDTH] {
    let atlas = DATA.get_or_init(decode);
    let start = (pose.0 / COLUMNS * WIDTH * COLUMNS + pose.0 % COLUMNS) * ROW;
    let mut out = [0; ROW * WIDTH];
    for (y, dst) in out.as_chunks_mut::<ROW>().0.iter_mut().enumerate() {
        let base = start + y * ROW * COLUMNS;
        let src = &atlas[base..base + ROW];
        if left {
            for (a, b) in dst
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(src.as_chunks::<4>().0.iter().rev())
            {
                a.copy_from_slice(b);
            }
        } else {
            dst.copy_from_slice(src);
        }
    }
    out
}

#[test]
fn atlas_is_premultiplied_with_clear_margins() {
    for i in 0..COUNT {
        let rgba = pixels(Pose(i), false);
        let mirrored = pixels(Pose(i), true);
        let mut area = 0;
        for (j, p) in rgba.as_chunks::<4>().0.iter().enumerate() {
            let x = j % WIDTH;
            let y = j / WIDTH;
            let offset = (y * WIDTH + WIDTH - 1 - x) * 4;
            assert_eq!(p, &mirrored[offset..offset + 4]);
            assert!(p[..3].iter().all(|&v| v <= p[3]));
            if p[3] > 0 {
                assert!(
                    x > 0 && x < WIDTH - 1 && y > 0 && y < WIDTH - 1,
                    "clipped frame {i}"
                );
                area += 1;
            }
        }
        assert!(area > 0, "blank frame {i}");
    }
}
