// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures niri holds for this program, one above the other. Only what changed is drawn and
//! sent again.
use serde_json::json;

use crate::chase::needle_zoom;
use crate::theme::{Picture, Pose, Theme};
use crate::{Result, thread};

/// niri's limit for the side of a picture, and how much wider than high the kitten gets.
const SIDE: u32 = 2048;
/// A thread that leads to a ball far away comes in so many pictures side by side.
const STRIPS: usize = 6;
/// On a fine screen it gets one pixel for four rather than more than this in all. Each costs four
/// bytes in every refresh.
const MOST: f64 = 2e5;
const STRETCH: u32 = 4;
/// Positions are compared and drawn in this fraction of a pixel.
const FINE: f64 = 8.;
/// The kitten, the thread and the needle. niri has no more layers than that.
const LAYERS: usize = STRIPS + 2;

/// A picture, described by all that it depends on.
#[derive(Clone, Debug, PartialEq)]
pub enum Card {
    /// The kitten and its ball away from the needle. At the `caret` they are shown even if the
    /// pointer is hidden.
    Kitten { pose: Pose, at: Place, caret: bool },
    /// A strip of the thread to a ball that is away.
    Thread { yarn: Vec<Place>, strip: usize },
    /// The thread with the ball and the kitten. They share a picture, or a refresh between two
    /// would tear them apart.
    Scene {
        yarn: Vec<Place>,
        pose: Pose,
        at: Place,
    },
    /// niri itself moves it along with the pointer.
    Needle { frame: usize },
}

/// A place on the screen in fractions of a pixel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place([i64; 2]);
impl From<[f64; 2]> for Place {
    fn from(at: [f64; 2]) -> Self {
        Self(at.map(|v| (v * FINE).round() as i64))
    }
}
impl From<Place> for [f64; 2] {
    fn from(place: Place) -> Self {
        place.0.map(|v| v as f64 / FINE)
    }
}

impl Card {
    pub fn kitten(pose: Pose, at: [f64; 2], caret: bool) -> Self {
        let at = at.into();
        Self::Kitten { pose, at, caret }
    }
    /// The thread from left to right or from top to bottom.
    pub fn thread(yarn: &[[f64; 2]]) -> impl Iterator<Item = Self> {
        let yarn: Vec<_> = yarn.iter().map(|knot| (*knot).into()).collect();
        (0..STRIPS).map(move |strip| Self::Thread {
            yarn: yarn.clone(),
            strip,
        })
    }
    pub fn scene(yarn: &[[f64; 2]], pose: Pose, at: [f64; 2]) -> Self {
        let yarn = yarn.iter().map(|knot| (*knot).into()).collect();
        let at = at.into();
        Self::Scene { yarn, pose, at }
    }

    fn draw(&self, brush: &mut Brush, scale: i32) -> Result<Picture> {
        let unit = brush.unit();
        match self {
            Self::Kitten { pose, at, .. } => brush.figure(pose, *at, scale),
            Self::Thread { yarn, strip } => {
                let part = (*strip, STRIPS);
                Ok(thread::draw(&knots(yarn), part, unit, scale))
            }
            Self::Scene { yarn, pose, at } => {
                let ball = brush.figure(pose, *at, scale)?;
                let yarn = thread::draw(&knots(yarn), (0, 1), unit, scale);
                Ok(yarn.under(&ball, scale))
            }
            Self::Needle { frame } => {
                let pose = Pose {
                    frame: *frame,
                    ..Pose::default()
                };
                brush.theme.draw(&pose, needle_zoom(unit), scale)
            }
        }
    }
}

fn knots(yarn: &[Place]) -> Vec<[f64; 2]> {
    yarn.iter().map(|knot| (*knot).into()).collect()
}

/// How the cards are drawn: the artwork, its height and the pixels of the screens.
pub struct Brush<'a> {
    pub theme: &'a mut Theme,
    pub size: u32,
    pub pointer_scale: i32,
    pub caret_scale: i32,
}
impl Brush<'_> {
    fn unit(&self) -> f64 {
        f64::from(self.size) / f64::from(self.theme.size)
    }
    /// A frame with its hotspot at this place.
    fn figure(
        &mut self,
        pose: &Pose,
        at: Place,
        scale: i32,
    ) -> Result<Picture> {
        let at: [f64; 2] = at.into();
        let pose = Pose {
            shift: at.map(|v| v - v.floor()),
            ..*pose
        };
        let picture = self.theme.draw(&pose, self.unit(), scale)?;
        Ok(picture.at(at.map(|v| v.floor() as i32)))
    }
    fn scale(&self, card: &Card) -> i32 {
        let most = SIDE / (self.size * STRETCH);
        let scale = match card {
            Card::Thread { yarn, .. } => {
                let [w, h] = thread::size(&knots(yarn));
                let all = w * h / STRIPS as f64;
                let most = (MOST / all.max(1.)).sqrt().min(64.);
                self.pointer_scale.min(most as i32)
            }
            Card::Kitten { caret: true, .. } => self.caret_scale,
            _ => self.pointer_scale,
        };
        scale.min(most as i32).max(1)
    }
}

#[derive(PartialEq)]
struct Shown {
    card: Card,
    size: u32,
    scale: i32,
}

/// What niri has in each layer, as far as this program put it there.
#[derive(Default)]
pub struct Layers([Option<Shown>; LAYERS]);

impl Layers {
    /// Messages that show these cards, from the bottom up, and nothing else.
    pub fn lay(
        &mut self,
        cards: Vec<Card>,
        brush: &mut Brush,
    ) -> Result<Vec<u8>> {
        let (count, before) = (cards.len(), self.0.iter().flatten().count());
        let mut cards: Vec<_> = cards.into_iter().enumerate().collect();
        // A card that moves up gets there before another takes its old layer.
        if (1..count).contains(&before) {
            cards.reverse();
        }
        let mut messages = Vec::new();
        for (layer, card) in cards {
            messages.push(self.put(layer, card, brush)?);
        }
        for (layer, shown) in self.0.iter_mut().enumerate().skip(count) {
            if shown.take().is_some() {
                messages.push(clear(layer));
            }
        }
        Ok(messages.concat())
    }

    /// While the pointer is hidden, only a kitten at the caret can be seen. niri keeps the rest.
    pub fn lay_lowest(
        &mut self,
        card: Card,
        brush: &mut Brush,
    ) -> Result<Vec<u8>> {
        self.put(0, card, brush)
    }

    pub fn show_needle(&self) -> bool {
        let needle = |s: &Shown| matches!(s.card, Card::Needle { .. });
        self.0.iter().flatten().any(needle)
    }

    /// Take away a kitten that does not need the pointer.
    pub fn take_from_caret(&mut self) -> Vec<u8> {
        let caret = |shown: &mut Shown| {
            matches!(shown.card, Card::Kitten { caret: true, .. })
        };
        let taken = self.0[0].take_if(caret);
        taken.map(|_| clear(0)).unwrap_or_default()
    }

    /// Take away everything.
    pub fn sweep(&mut self) -> Vec<u8> {
        let all = std::mem::take(&mut self.0);
        if all.iter().all(Option::is_none) {
            return Vec::new();
        }
        b"{\"clear\": {}}\n".to_vec()
    }

    fn put(
        &mut self,
        layer: usize,
        card: Card,
        brush: &mut Brush,
    ) -> Result<Vec<u8>> {
        let scale = brush.scale(&card);
        let new = Shown {
            card,
            size: brush.size,
            scale,
        };
        if self.0[layer].as_ref() == Some(&new) {
            return Ok(Vec::new());
        }
        let picture = new.card.draw(brush, scale)?;
        let message = show(layer, &new, &picture);
        self.0[layer] = Some(new);
        Ok(message)
    }
}

fn show(layer: usize, shown: &Shown, picture: &Picture) -> Vec<u8> {
    let anchor = match shown.card {
        Card::Needle { .. } => "pointer",
        _ => "screen",
    };
    let when = match shown.card {
        Card::Kitten { caret: true, .. } => "caret",
        _ => "pointer",
    };
    let header = json!({
        "bytes": picture.pixels.len(),
        "image": {
            "layer": layer, "anchor": anchor, "shown": when, "scale": shown.scale,
            "width": picture.width, "height": picture.height,
            "x": picture.x, "y": picture.y,
        },
    });
    let header = format!("{header}\n");
    [header.as_bytes(), &picture.pixels].concat()
}

fn clear(layer: usize) -> Vec<u8> {
    format!("{}\n", json!({"clear": {"layer": layer}})).into_bytes()
}
