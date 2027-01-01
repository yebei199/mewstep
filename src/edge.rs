// SPDX-License-Identifier: GPL-3.0-or-later
//! niri names the cursor an application wants. Over an edge that can be resized the needle grows a
//! second point and lies along the way the edge moves.
use std::time::{Duration, Instant};

/// How long the first resize cursor has to last, so that crossing an edge does not flash.
const WAIT: Duration = Duration::from_millis(60);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Axis {
    /// Left and right.
    Ew,
    /// Up and down.
    Ns,
    /// From upper left to lower right.
    Nwse,
    /// From upper right to lower left.
    Nesw,
}

impl Axis {
    /// The direction of a CSS cursor name, `None` for any cursor that resizes nothing.
    pub fn of(shape: &str) -> Option<Self> {
        Some(match shape {
            "ew-resize" | "e-resize" | "w-resize" | "col-resize" => Self::Ew,
            "ns-resize" | "n-resize" | "s-resize" | "row-resize" => Self::Ns,
            "nwse-resize" | "nw-resize" | "se-resize" => Self::Nwse,
            "nesw-resize" | "ne-resize" | "sw-resize" => Self::Nesw,
            _ => return None,
        })
    }
}

/// The resize cursor wanted now and the time from which the needle shows it.
#[derive(Default)]
pub struct Edge {
    wanted: Option<(Axis, Instant)>,
}

impl Edge {
    /// Back to the ordinary needle at once, and from one direction to another at once. Only the
    /// way from the ordinary needle to a double one takes `WAIT`.
    pub fn want(&mut self, axis: Option<Axis>, now: Instant) {
        self.wanted = axis.map(|axis| match self.wanted {
            Some((old, from)) if old == axis || from <= now => (axis, from),
            _ => (axis, now + WAIT),
        });
    }

    /// What the needle lies along, `None` for the ordinary one.
    pub fn shown(&self, now: Instant) -> Option<Axis> {
        self.wanted
            .filter(|(_, from)| *from <= now)
            .map(|(axis, _)| axis)
    }

    /// A direction that a needle showing `shown` has yet to take, and from when.
    pub fn pending(&self, shown: Option<Axis>) -> Option<(Axis, Instant)> {
        self.wanted.filter(|(axis, _)| Some(*axis) != shown)
    }
}
