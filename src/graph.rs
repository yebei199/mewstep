// SPDX-License-Identifier: GPL-3.0-or-later
//! The manifest: which frames make up a state, and what leads from one state to another.
use std::collections::BTreeMap;

use serde::Deserialize;

use crate::needle::Needle;
use crate::perch::Outline;
use crate::yarn::Yarn;
use crate::{Result, ensure};

/// Where the kitten and its ball belong.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Goal {
    /// On the line that is being written, while the user types.
    Caret,
    /// Beside the needle.
    Needle,
}

/// Whether the goal is as high on the screen as the kitten.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Line {
    Same,
    Other,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(tag = "if", rename_all = "lowercase", deny_unknown_fields)]
pub enum When {
    /// The ball is rolling and has covered this many pixels in one go. With `about`, only if it
    /// rolls away from the side the artwork faces.
    Move {
        travel: f64,
        #[serde(default)]
        about: bool,
    },
    /// The ball has not moved for this long.
    Still {
        ms: u32,
    },
    /// The ball rolls the other way.
    Back,
    Press,
    Scroll,
    /// A key went down a moment ago, while the kitten is on the line.
    Typing,
    /// Scrolling has gone on for a while.
    Keen,
    /// No scrolling for this long.
    Calm {
        ms: u32,
    },
    /// No input at all for this long.
    Quiet {
        ms: u32,
    },
    /// The goal is at least this many pixels away, and on this line if one is given. With
    /// `about`, only if it is behind the kitten.
    Off {
        goal: Goal,
        by: f64,
        #[serde(default)]
        line: Option<Line>,
        #[serde(default)]
        about: bool,
    },
    /// The goal rests and is at most this many pixels away. With `about`, only if the kitten has
    /// to face the other way there.
    Near {
        goal: Goal,
        by: f64,
        #[serde(default)]
        about: bool,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    version: u8,
    fps: u8,
    pub size: u8,
    pub density: f64,
    start: String,
    pub needle: Needle,
    /// How the ball turns. Without it the artwork has to draw that itself.
    pub yarn: Option<Yarn>,
    /// What the kitten needs to lie on a line of text. Without it, it stays at the needle.
    pub line: Option<Outline>,
    states: BTreeMap<String, RawState>,
    pub frames: Vec<RawFrame>,
}

/// Byte offset of a PNG in the frame file and its hotspot in image pixels. Then how far the ball
/// is turned, clockwise in radians, and where its middle is from the hotspot, in pixels at the
/// size the artwork was made for.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct RawFrame(
    pub u64,
    pub f64,
    pub f64,
    #[serde(default)] pub Option<f64>,
    #[serde(default)] pub f64,
    #[serde(default)] pub f64,
);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawState {
    first: usize,
    count: usize,
    #[serde(default = "one")]
    hold: u8,
    #[serde(default)]
    lean: bool,
    #[serde(default)]
    flip: bool,
    #[serde(default)]
    stride: Option<f64>,
    then: RawThen,
    #[serde(default)]
    on: Vec<RawRule>,
}
fn one() -> u8 {
    1
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawThen {
    go: String,
    #[serde(default)]
    at: usize,
    #[serde(default)]
    step: usize,
}

#[derive(Deserialize)]
struct RawRule {
    go: String,
    entries: usize,
    #[serde(flatten)]
    when: When,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Graph {
    pub fps: u8,
    pub start: usize,
    pub states: Vec<State>,
    /// How far the ball is turned in each frame, and where it is, seen from the hotspot.
    pub balls: Vec<(f64, [f64; 2])>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub name: String,
    pub first: usize,
    pub count: usize,
    pub hold: u8,
    pub lean: bool,
    pub flip: bool,
    /// On a line of text only the legs make the way: so many pixels in one round. Any other state
    /// goes along with the ball.
    pub stride: Option<f64>,
    pub then: Then,
    pub on: Vec<Rule>,
    repeats: bool,
}
impl State {
    pub fn loops(&self) -> bool {
        self.repeats
    }
    /// A loop whose frames follow the way.
    pub fn walks(&self) -> bool {
        self.stride.is_some_and(|stride| stride > 0.)
    }
    /// The kitten stays where it is.
    pub fn rests(&self) -> bool {
        self.repeats && !self.lean && !self.walks()
    }
    pub fn on_line(&self) -> bool {
        self.stride.is_some()
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Then {
    pub go: usize,
    pub at: usize,
    pub step: usize,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rule {
    pub when: When,
    pub go: usize,
    pub entries: usize,
}

impl Manifest {
    pub fn graph(&self) -> Result<Graph> {
        ensure!(self.version == 2, "unsupported cursor theme version");
        ensure!(
            self.fps > 0 && self.size > 0,
            "fps and size must be positive"
        );
        ensure!((0.25..=8.).contains(&self.density), "invalid density");
        ensure!(
            self.frames
                .iter()
                .flat_map(|f| [f.1, f.2, f.3.unwrap_or(0.), f.4, f.5])
                .all(|v| v.abs() < 1e6),
            "invalid hotspot"
        );
        self.needle.check(self.frames.len())?;
        let names: Vec<_> = self.states.keys().collect();
        let find = |name: &String| -> Result<usize> {
            names
                .binary_search(&name)
                .ok()
                .ok_or_else(|| format!("unknown state {name:?}").into())
        };
        let mut states = Vec::with_capacity(names.len());
        for (name, raw) in &self.states {
            ensure!(raw.count > 0 && raw.hold > 0, "empty clip {name:?}");
            let on = raw
                .on
                .iter()
                .map(|rule| {
                    ensure!(
                        rule.entries > 0,
                        "a rule of {name:?} has no entries"
                    );
                    if let When::Move { travel: far, .. }
                    | When::Off { by: far, .. }
                    | When::Near { by: far, .. } = rule.when
                    {
                        ensure!(
                            far.is_finite(),
                            "invalid distance in {name:?}"
                        );
                    }
                    let timeout = match rule.when {
                        When::Still { ms }
                        | When::Calm { ms }
                        | When::Quiet { ms } => ms,
                        _ => 0,
                    };
                    ensure!(
                        timeout as usize <= crate::playback::HORIZON * 500,
                        "a timeout of {name:?} is too long"
                    );
                    Ok(Rule {
                        when: rule.when,
                        go: find(&rule.go)?,
                        entries: rule.entries,
                    })
                })
                .collect::<Result<_>>()?;
            let go = find(&raw.then.go)?;
            let loops = raw.then.go == *name;
            ensure!(
                raw.stride.is_none_or(
                    |s| (0. ..=1000.).contains(&s) && (loops || s == 0.)
                ),
                "invalid stride of {name:?}"
            );
            states.push(State {
                repeats: loops,
                name: name.clone(),
                first: raw.first,
                count: raw.count,
                hold: raw.hold,
                lean: raw.lean,
                flip: raw.flip,
                stride: raw.stride,
                then: Then {
                    go,
                    at: raw.then.at,
                    step: raw.then.step,
                },
                on,
            });
        }
        // Each entry into a state has its own copy of the clip, stored one after another.
        let mut copies = vec![1; states.len()];
        for rule in states.iter().flat_map(|s| &s.on) {
            copies[rule.go] = copies[rule.go].max(rule.entries);
        }
        for (state, copies) in states.iter().zip(copies) {
            let end = state
                .count
                .checked_mul(copies)
                .and_then(|n| n.checked_add(state.first));
            ensure!(
                end.is_some_and(|end| end <= self.frames.len()),
                "{:?} needs frames the theme does not have",
                state.name
            );
        }
        let start = find(&self.start)?;
        ensure!(
            !states[start].on_line(),
            "the kitten starts beside the needle"
        );
        if let Some(line) = &self.line {
            line.check()?;
            ensure!(
                states.iter().any(State::on_line),
                "nothing happens on the line"
            );
        }
        if let Some(yarn) = &self.yarn {
            yarn.check(self.frames.len())?;
        }
        Ok(Graph {
            fps: self.fps,
            start,
            states,
            balls: self
                .frames
                .iter()
                .map(|f| (f.3.unwrap_or(0.), [f.4, f.5]))
                .collect(),
        })
    }
}
