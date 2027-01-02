// SPDX-License-Identifier: GPL-3.0-or-later
//! The artwork: a manifest and a file of small PNG frames, drawn at any size, side and tilt.
use std::borrow::Cow;
use std::io::Cursor;
use std::path::Path;
use std::sync::Arc;

use crate::graph::{Graph, Manifest, RawFrame};
use crate::needle::Needle;
use crate::perch::Outline;
use crate::yarn::{Gaps, Yarn};
use crate::{Result, ensure};

const SIDE: u32 = 1024;

pub struct Theme {
    pub graph: Arc<Graph>,
    /// The nominal height on screen.
    pub size: u32,
    pub needle: Needle,
    pub line: Option<Outline>,
    density: f64,
    frames: Vec<Frame>,
    pack: Cow<'static, [u8]>,
    decoded: Option<(usize, Image)>,
    yarn: Option<(Yarn, Gaps)>,
}
struct Frame {
    bytes: (usize, usize),
    hotspot: (f64, f64),
    /// Where the middle of the ball is from the hotspot, if the ball is in the picture.
    ball: Option<[f64; 2]>,
}
/// Premultiplied RGBA.
struct Image {
    size: (u32, u32),
    pixels: Vec<u8>,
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
    /// The kitten in this binary. The tests have checked its images. Looking at them here would
    /// bring all of them into memory, and most are never shown.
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
        let theme = Self::new(&manifest, Cow::Owned(pack))?;
        theme.check()?;
        Ok(theme)
    }

    /// Whether every frame is an image of a sensible size. The headers are enough here. Decoding
    /// every image would delay the start.
    pub fn check(&self) -> Result<()> {
        for (i, frame) in self.frames.iter().enumerate() {
            self.open(frame)
                .map_err(|err| format!("frame {i}: {err}"))?;
        }
        Ok(())
    }

    pub fn new(manifest: &[u8], pack: Cow<'static, [u8]>) -> Result<Self> {
        let manifest: Manifest = serde_json::from_slice(manifest)?;
        let graph = Arc::new(manifest.graph()?);
        let mut frames = Vec::with_capacity(manifest.frames.len());
        for (i, &RawFrame(start, x, y, turned, bx, by)) in
            manifest.frames.iter().enumerate()
        {
            let next = manifest.frames.get(i + 1);
            let end = next.map_or(pack.len() as u64, |next| next.0);
            ensure!(
                start < end && end <= pack.len() as u64,
                "frame {i} lies outside the file"
            );
            frames.push(Frame {
                bytes: (start as usize, end as usize),
                hotspot: (x, y),
                ball: turned.map(|_| [bx, by]),
            });
        }
        let mut theme = Self {
            graph,
            size: manifest.size.into(),
            needle: manifest.needle,
            line: manifest.line,
            density: manifest.density,
            frames,
            pack,
            decoded: None,
            yarn: None,
        };
        if let Some(yarn) = manifest.yarn {
            let frame = &theme.frames[yarn.frame];
            let image = theme.decode(frame)?;
            let pixels = image.pixels.as_chunks::<4>().0.iter();
            let gaps = Gaps {
                size: image.size,
                cover: pixels.map(|p| f32::from(p[3]) / 255.).collect(),
                hotspot: frame.hotspot,
            };
            theme.yarn = Some((yarn, gaps));
        }
        Ok(theme)
    }

    fn open(&self, frame: &Frame) -> Result<png::Reader<Cursor<&[u8]>>> {
        let data = &self.pack[frame.bytes.0..frame.bytes.1];
        let mut decoder = png::Decoder::new(Cursor::new(data));
        decoder.set_transformations(
            png::Transformations::ALPHA | png::Transformations::STRIP_16,
        );
        let reader = decoder.read_info()?;
        let (width, height) = reader.info().size();
        ensure!(width <= SIDE && height <= SIDE, "the image is too large");
        Ok(reader)
    }

    fn decode(&self, frame: &Frame) -> Result<Image> {
        let mut reader = self.open(frame)?;
        ensure!(
            reader.output_color_type()
                == (png::ColorType::Rgba, png::BitDepth::Eight),
            "expected a color image"
        );
        let bytes = reader.output_buffer_size().ok_or("frame too large")?;
        let mut pixels = vec![0; bytes];
        reader.next_frame(&mut pixels)?;
        for pixel in pixels.as_chunks_mut::<4>().0 {
            let alpha = u16::from(pixel[3]);
            for channel in &mut pixel[..3] {
                *channel = ((u16::from(*channel) * alpha + 127) / 255) as u8;
            }
        }
        Ok(Image {
            size: reader.info().size(),
            pixels,
        })
    }

    /// Draw a pose `zoom` times its nominal size with `scale` pixels per logical pixel.
    pub fn draw(
        &mut self,
        pose: &Pose,
        zoom: f64,
        scale: i32,
    ) -> Result<Picture> {
        let frame = &self.frames[pose.frame];
        let image = match self.decoded.take() {
            Some((shown, image)) if shown == pose.frame => image,
            _ => self.decode(frame)?,
        };
        let place = Placement::new(pose, zoom / self.density);
        let mut picture = place.draw(&image, frame.hotspot, scale);
        if let (Some((yarn, gaps)), Some(ball)) = (&self.yarn, frame.ball) {
            let scale = f64::from(scale);
            let [x, y] = place.point(ball.map(|v| v * self.density));
            let middle = [x - f64::from(picture.x), y - f64::from(picture.y)];
            gaps.lay(
                &mut picture.pixels,
                picture.width as usize,
                middle.map(|v| v * scale),
                yarn.radius * zoom * scale,
                yarn.zoom / (zoom * scale),
                pose.turned,
            );
        }
        self.decoded = Some((pose.frame, image));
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
    /// How far the ball is turned on screen, clockwise.
    pub turned: f64,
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

    /// Where a point of the image is in logical pixels, both seen from the hotspot.
    fn point(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        let [sx, sy] = self.shift;
        [
            sx + self.flip * (x * self.cos - y * self.sin) * self.zoom,
            sy + (x * self.sin + y * self.cos) * self.zoom,
        ]
    }

    /// The covered area in logical pixels: left, top, right and bottom.
    fn bounds(&self, (w, h): (u32, u32), (x, y): (f64, f64)) -> [i32; 4] {
        let (right, bottom) = (f64::from(w) - x, f64::from(h) - y);
        let [sx, sy] = self.shift;
        let (mut min, mut max) = ((sx, sy), (sx, sy));
        for (x, y) in [(-x, -y), (right, -y), (-x, bottom), (right, bottom)] {
            let [dx, dy] = self.point([x, y]);
            min = (min.0.min(dx), min.1.min(dy));
            max = (max.0.max(dx), max.1.max(dy));
        }
        [min.0.floor(), min.1.floor(), max.0.ceil(), max.1.ceil()]
            .map(|v| v as i32)
    }

    fn draw(&self, image: &Image, hotspot: (f64, f64), scale: i32) -> Picture {
        let [left, top, right, bottom] = self.bounds(image.size, hotspot);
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
                    let u = x * self.cos + y * self.sin + hotspot.0;
                    let v = y * self.cos - x * self.sin + hotspot.1;
                    tap(image, u, v, &mut sum);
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
fn tap(image: &Image, u: f64, v: f64, sum: &mut [f32; 4]) {
    let (w, h) = image.size;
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
                for (s, p) in sum.iter_mut().zip(&image.pixels[at..at + 4]) {
                    *s += wx * wy * f32::from(*p);
                }
            }
        }
    }
}
