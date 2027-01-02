// SPDX-License-Identifier: GPL-3.0-or-later
//! The manifest: which frames make up a state, and what leads from one state to another.
use std::collections::BTreeMap;

use serde::Deserialize;

use crate::needle::Needle;
use crate::perch::Apart;
use crate::{Result, ensure};

/// What the kitten runs to.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Goal {
    /// The line that is being written, while the user types.
    Caret,
    /// The ball, while the kitten is away from it.
    Ball,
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
    /// The goal is at least this many pixels away. With `about`, only if it is behind the kitten.
    Off {
        goal: Goal,
        by: f64,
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
    /// The kitten runs beside the rolling ball, this close to its place.
    Caught {
        by: f64,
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
    /// What a kitten needs to leave its ball. Without it, it stays.
    pub apart: Option<Apart>,
    states: BTreeMap<String, RawState>,
    /// Byte offset of each PNG in the frame file, then its hotspot in image pixels.
    pub frames: Vec<(u64, f64, f64)>,
}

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
    apart: bool,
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
}
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub name: String,
    pub first: usize,
    pub count: usize,
    pub hold: u8,
    pub lean: bool,
    pub flip: bool,
    /// Shows the kitten without its ball.
    pub apart: bool,
    pub then: Then,
    pub on: Vec<Rule>,
    repeats: bool,
}
impl State {
    pub fn loops(&self) -> bool {
        self.repeats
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
                .all(|f| f.1.is_finite() && f.2.is_finite()),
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
                    | When::Near { by: far, .. }
                    | When::Caught { by: far } = rule.when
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
            states.push(State {
                repeats: raw.then.go == *name,
                name: name.clone(),
                first: raw.first,
                count: raw.count,
                hold: raw.hold,
                lean: raw.lean,
                flip: raw.flip,
                apart: raw.apart,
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
        ensure!(!states[start].apart, "the kitten starts at its ball");
        if let Some(apart) = &self.apart {
            apart.check()?;
            let ball = find(&apart.ball)?;
            ensure!(!states[ball].apart, "the ball cannot leave itself");
            let called = |rule: &Rule| {
                matches!(
                    rule.when,
                    When::Off {
                        goal: Goal::Caret,
                        ..
                    }
                )
            };
            ensure!(
                states[start].on.iter().any(called),
                "nothing leads from {:?} to the caret",
                self.start
            );
        }
        Ok(Graph {
            fps: self.fps,
            start,
            states,
        })
    }
}

impl Graph {
    pub fn find(&self, name: &str) -> Option<usize> {
        self.states.iter().position(|state| state.name == name)
    }
}
