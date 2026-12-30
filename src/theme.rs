// SPDX-License-Identifier: GPL-3.0-or-later
//! The artwork: a manifest and a file of small PNG frames, drawn at any size, side and tilt.
use std::borrow::Cow;
use std::io::Cursor;
use std::path::Path;
use std::sync::Arc;

use crate::graph::{Graph, Manifest};
use crate::needle::Needle;
use crate::{Result, ensure};

const SIDE: u32 = 1024;

pub struct Theme {
    pub graph: Arc<Graph>,
    /// The nominal height on screen.
    pub size: u32,
    pub needle: Needle,
    density: f64,
    frames: Vec<Frame>,
    pack: Cow<'static, [u8]>,
    decoded: Option<(usize, Vec<u8>)>,
}
struct Frame {
    bytes: (usize, usize),
    size: (u32, u32),
    hotspot: (f64, f64),
}

/// Premultiplied RGBA. The position is that of the top left corner next to the hotspot, in
/// logical pixels.
pub struct Picture {
    pub width: i32,
    pub height: i32,
    pub x: i32,
    pub y: i32,
    pub pixels: Vec<u8>,
}

impl Picture {
    pub fn at(self, [x, y]: [i32; 2]) -> Self {
        Self {
            x: self.x + x,
            y: self.y + y,
            ..self
        }
    }

    /// One picture that shows both, with `top` covering this one.
    pub fn under(&self, top: &Self, scale: i32) -> Self {
        let (x, y) = (self.x.min(top.x), self.y.min(top.y));
        let right = |p: &Self| (p.x - x) * scale + p.width;
        let bottom = |p: &Self| (p.y - y) * scale + p.height;
        let width = right(self).max(right(top));
        let height = bottom(self).max(bottom(top));
        let mut pixels = vec![0; (width * height * 4) as usize];
        for part in [self, top] {
            let long = part.width as usize * 4;
            let rows = part.pixels.chunks_exact(long);
            for (row, from) in rows.enumerate() {
                let line = ((part.y - y) * scale + row as i32) * width;
                let start = (line + (part.x - x) * scale) as usize * 4;
                let onto = pixels[start..start + long].as_chunks_mut::<4>().0;
                for (below, above) in
                    onto.iter_mut().zip(from.as_chunks::<4>().0)
                {
                    let rest = 255 - u16::from(above[3]);
                    for (b, a) in below.iter_mut().zip(above) {
                        *b = a.saturating_add(
                            ((u16::from(*b) * rest + 127) / 255) as u8,
                        );
                    }
                }
            }
        }
        Self {
            width,
            height,
            x,
            y,
            pixels,
        }
    }
}

impl Theme {
    /// The kitten in this binary.
    pub fn builtin() -> Result<Self> {
        Self::new(
            include_bytes!("../theme/kitten.json"),
            Cow::Borrowed(include_bytes!("../theme/kitten.frames")),
        )
    }

    /// A manifest and the `.frames` file next to it.
    pub fn read(path: &Path) -> Result<Self> {
        let manifest = std::fs::read(path)?;
        let pack = std::fs::read(path.with_extension("frames"))?;
        Self::new(&manifest, Cow::Owned(pack))
    }

    pub fn new(manifest: &[u8], pack: Cow<'static, [u8]>) -> Result<Self> {
        let manifest: Manifest = serde_json::from_slice(manifest)?;
        let graph = Arc::new(manifest.graph()?);
        let mut frames = Vec::with_capacity(manifest.frames.len());
        for (i, &(start, x, y)) in manifest.frames.iter().enumerate() {
            let next = manifest.frames.get(i + 1);
            let end = next.map_or(pack.len() as u64, |next| next.0);
            ensure!(
                start < end && end <= pack.len() as u64,
                "frame {i} lies outside the file"
            );
            let bytes = (start as usize, end as usize);
            // The header is enough here. Decoding every image would delay the start.
            let size = png::Decoder::new(Cursor::new(&pack[bytes.0..bytes.1]))
                .read_info()
                .map_err(|err| format!("frame {i}: {err}"))?
                .info()
                .size();
            ensure!(size.0 <= SIDE && size.1 <= SIDE, "frame {i} is too large");
            frames.push(Frame {
                bytes,
                size,
                hotspot: (x, y),
            });
        }
        Ok(Self {
            graph,
            size: manifest.size.into(),
            needle: manifest.needle,
            density: manifest.density,
            frames,
            pack,
            decoded: None,
        })
    }

    /// Premultiplied RGBA.
    fn decode(&self, frame: &Frame) -> Result<Vec<u8>> {
        let data = &self.pack[frame.bytes.0..frame.bytes.1];
        let mut decoder = png::Decoder::new(Cursor::new(data));
        decoder.set_transformations(
            png::Transformations::ALPHA | png::Transformations::STRIP_16,
        );
        let mut reader = decoder.read_info()?;
        ensure!(
            reader.output_color_type()
                == (png::ColorType::Rgba, png::BitDepth::Eight),
            "expected a color image"
        );
        let size = reader.output_buffer_size().ok_or("frame too large")?;
        let mut rgba = vec![0; size];
        reader.next_frame(&mut rgba)?;
        for pixel in rgba.as_chunks_mut::<4>().0 {
            let alpha = u16::from(pixel[3]);
            for channel in &mut pixel[..3] {
                *channel = ((u16::from(*channel) * alpha + 127) / 255) as u8;
            }
        }
        Ok(rgba)
    }

    /// Draw a pose `zoom` times its nominal size with `scale` pixels per logical pixel.
    pub fn draw(
        &mut self,
        pose: &Pose,
        zoom: f64,
        scale: i32,
    ) -> Result<Picture> {
        let frame = &self.frames[pose.frame];
        let pixels = match self.decoded.take() {
            Some((shown, pixels)) if shown == pose.frame => pixels,
            _ => self.decode(frame)?,
        };
        let picture = Placement::new(pose, zoom / self.density)
            .draw(frame, &pixels, scale);
        self.decoded = Some((pose.frame, pixels));
        Ok(picture)
    }
}

/// A frame and how to lay it down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub frame: usize,
    pub mirror: bool,
    /// Clockwise on screen for a sprite that faces right.
    pub tilt: f64,
    /// Move the hotspot by a fraction of a logical pixel.
    pub shift: [f64; 2],
}

/// Turn, then mirror, then scale around the hotspot, then shift.
struct Placement {
    /// Logical pixels per stored pixel.
    zoom: f64,
    sin: f64,
    cos: f64,
    flip: f64,
    shift: [f64; 2],
}
impl Placement {
    fn new(pose: &Pose, zoom: f64) -> Self {
        let (sin, cos) = pose.tilt.sin_cos();
        let flip = if pose.mirror { -1. } else { 1. };
        Self {
            zoom,
            sin,
            cos,
            flip,
            shift: pose.shift,
        }
    }

    /// The covered area in logical pixels: left, top, right and bottom.
    fn bounds(&self, frame: &Frame) -> [i32; 4] {
        let ((w, h), (x, y)) = (frame.size, frame.hotspot);
        let (right, bottom) = (f64::from(w) - x, f64::from(h) - y);
        let [sx, sy] = self.shift;
        let (mut min, mut max) = ((sx, sy), (sx, sy));
        for (x, y) in [(-x, -y), (right, -y), (-x, bottom), (right, bottom)] {
            let dx = sx + self.flip * (x * self.cos - y * self.sin) * self.zoom;
            let dy = sy + (x * self.sin + y * self.cos) * self.zoom;
            min = (min.0.min(dx), min.1.min(dy));
            max = (max.0.max(dx), max.1.max(dy));
        }
        [min.0.floor(), min.1.floor(), max.0.ceil(), max.1.ceil()]
            .map(|v| v as i32)
    }

    fn draw(&self, frame: &Frame, src: &[u8], scale: i32) -> Picture {
        let [left, top, right, bottom] = self.bounds(frame);
        let (width, height) = ((right - left) * scale, (bottom - top) * scale);
        let mut pixels = vec![0; (width * height * 4) as usize];
        let step = 1. / (self.zoom * f64::from(scale));
        // Shrinking averages four points per pixel. At half size these are exactly the four pixels.
        let taps: &[f64] = if step > 1.3 { &[-0.25, 0.25] } else { &[0.] };
        let share = 1. / (taps.len() * taps.len()) as f32;
        let corner = [(left, self.shift[0]), (top, self.shift[1])]
            .map(|(edge, shift)| (f64::from(edge) - shift) * f64::from(scale));
        for (i, out) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let column = (i % width as usize) as f64 + corner[0] + 0.5;
            let row = (i / width as usize) as f64 + corner[1] + 0.5;
            let mut sum = [0f32; 4];
            for ty in taps {
                for tx in taps {
                    let x = self.flip * (column + tx) * step;
                    let y = (row + ty) * step;
                    let u = x * self.cos + y * self.sin + frame.hotspot.0;
                    let v = y * self.cos - x * self.sin + frame.hotspot.1;
                    tap(src, frame.size, u, v, &mut sum);
                }
            }
            for (out, value) in out.iter_mut().zip(sum) {
                *out = (value * share + 0.5) as u8;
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
}

/// Add the bilinear sample at (u, v). Outside the image everything is transparent.
fn tap(src: &[u8], (w, h): (u32, u32), u: f64, v: f64, sum: &mut [f32; 4]) {
    let (u, v) = (u - 0.5, v - 0.5);
    let (left, top) = (u.floor(), v.floor());
    let (fx, fy) = ((u - left) as f32, (v - top) as f32);
    let (left, top) = (left as i64, top as i64);
    let inside = |x: i64, y: i64| {
        (0..i64::from(w)).contains(&x) && (0..i64::from(h)).contains(&y)
    };
    for (y, wy) in [(top, 1. - fy), (top + 1, fy)] {
        for (x, wx) in [(left, 1. - fx), (left + 1, fx)] {
            if inside(x, y) {
                let at = (y as usize * w as usize + x as usize) * 4;
                for (s, p) in sum.iter_mut().zip(&src[at..at + 4]) {
                    *s += wx * wy * f32::from(*p);
                }
            }
        }
    }
}
