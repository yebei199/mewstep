// SPDX-License-Identifier: GPL-3.0-or-later
//! The conversation with niri: hear about the pointer, answer with pictures.
use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::playback::{Input, Player, Sample};
use crate::theme::Theme;
use crate::{Result, settings};

/// How often to look for a new size chosen on the command line.
const CHECK: Duration = Duration::from_secs(1);
/// niri's limit for the side of a picture, and how much wider than high the kitten gets.
const SIDE: u32 = 2048;
const STRETCH: u32 = 4;

/// The companion socket next to niri's own.
pub fn socket() -> Result<PathBuf> {
    let niri =
        std::env::var_os("NIRI_SOCKET").ok_or("NIRI_SOCKET is not set")?;
    Ok(PathBuf::from(niri).with_extension("companion.sock"))
}

pub enum End {
    /// Another companion took over.
    Replaced,
    /// niri quit or dropped the connection.
    Lost,
}

pub struct Companion {
    stream: UnixStream,
    theme: Theme,
    player: Player,
    inbox: Vec<u8>,
    /// niri's clock at one instant of ours.
    clock: Option<(Instant, u64)>,
    visible: bool,
    scale: i32,
    size: u32,
    checked: Option<Instant>,
    /// What is on the screen: frame, side, tilt, size and scale.
    shown: Option<(usize, bool, f64, u32, i32)>,
}

impl Companion {
    pub fn new(stream: UnixStream, theme: Theme) -> Self {
        Self {
            stream,
            player: Player::new(theme.graph.clone(), Instant::now()),
            size: theme.size,
            theme,
            inbox: Vec::new(),
            clock: None,
            visible: false,
            scale: 1,
            checked: None,
            shown: None,
        }
    }

    pub fn run(mut self) -> Result<End> {
        loop {
            let wake = self.show(Instant::now())?;
            // A zero timeout would mean forever.
            let patience = wake
                .map(|at| at.saturating_duration_since(Instant::now()))
                .map(|d| d.max(Duration::from_millis(1)));
            self.stream.set_read_timeout(patience)?;
            let mut chunk = [0; 16 * 1024];
            match self.stream.read(&mut chunk) {
                Ok(0) => return Ok(End::Lost),
                Ok(n) => self.inbox.extend_from_slice(&chunk[..n]),
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => continue,
                Err(err) if err.kind() == io::ErrorKind::Interrupted => {
                    continue;
                }
                Err(err) if err.kind() == io::ErrorKind::ConnectionReset => {
                    return Ok(End::Lost);
                }
                Err(err) => return Err(err.into()),
            }
            let complete = self.inbox.iter().rposition(|b| *b == b'\n');
            let rest = self.inbox.split_off(complete.map_or(0, |end| end + 1));
            let lines = std::mem::replace(&mut self.inbox, rest);
            for line in lines.split(|b| *b == b'\n').filter(|l| !l.is_empty()) {
                let message: Value = serde_json::from_slice(line)?;
                if message.get("bye").is_some() {
                    return Ok(End::Replaced);
                }
                self.hear(&message);
            }
        }
    }

    /// Our time for a moment on niri's clock.
    fn when(&mut self, body: &Value) -> Instant {
        let now = Instant::now();
        let Some(t) = body["t"].as_u64() else {
            return now;
        };
        let (instant, start) = *self.clock.get_or_insert((now, t));
        let at = instant + Duration::from_micros(t.saturating_sub(start));
        at.min(now)
    }

    fn hear(&mut self, message: &Value) {
        if let Some(look) = message.get("look") {
            self.visible = look["visible"] == true;
        }
        if let Some(output) = message.get("output") {
            let scale = output["scale"].as_f64().unwrap_or(1.);
            self.scale = (scale.ceil() as i32).clamp(1, 8);
        }
        let number = |v: &Value| v.as_f64().unwrap_or(0.);
        let (body, input) = if let Some(body) = message.get("motion") {
            (body, Input::Move(number(&body["dx"]), number(&body["dy"])))
        } else if let Some(body) = message.get("scroll") {
            // A notch of a wheel, or as far on a touchpad.
            let notches = |v120: &Value, px: &Value| {
                v120.as_f64().map_or(number(px) / 15., |v| v / 120.)
            };
            let x = notches(&body["x120"], &body["x"]);
            let y = notches(&body["y120"], &body["y"]);
            (body, Input::Scroll(x.hypot(y)))
        } else if let Some(body) =
            message.get("button").filter(|b| b["down"] == true)
        {
            (body, Input::Press)
        } else {
            return;
        };
        let at = self.when(body);
        self.player.react(input, at);
    }

    /// Send a picture if it differs from the last. Returns when to look again.
    fn show(&mut self, now: Instant) -> Result<Option<Instant>> {
        if !self.visible {
            return Ok(None);
        }
        if self.checked.is_none_or(|at| now >= at + CHECK) {
            self.size = settings::size()?.unwrap_or(self.theme.size);
            self.checked = Some(now);
        }
        let check = now + CHECK;
        if self.size == 0 {
            if self.shown.take().is_some() {
                self.write(b"{\"clear\": {}}\n")?;
            }
            return Ok(Some(check));
        }
        let sample = self.player.sample(now);
        let key = (
            sample.frame,
            sample.mirror,
            sample.tilt,
            self.size,
            self.scale,
        );
        if self.shown != Some(key) {
            self.send(&sample)?;
            self.shown = Some(key);
        }
        Ok(Some(sample.deadline.min(check)))
    }

    fn send(&mut self, sample: &Sample) -> Result<()> {
        let most = SIDE / (self.size * STRETCH);
        let scale = self.scale.min(most as i32).max(1);
        let picture = self.theme.draw(sample, self.size, scale)?;
        let header = json!({
            "bytes": picture.pixels.len(),
            "image": {
                "width": picture.width, "height": picture.height, "scale": scale,
                "x": picture.x, "y": picture.y,
            },
        });
        let mut message = header.to_string().into_bytes();
        message.push(b'\n');
        message.extend(picture.pixels);
        self.write(&message)
    }

    /// A closed connection is no error here: niri's last words may still wait to be read.
    fn write(&mut self, message: &[u8]) -> Result<()> {
        match self.stream.write_all(message) {
            Err(err)
                if !matches!(
                    err.kind(),
                    io::ErrorKind::BrokenPipe | io::ErrorKind::ConnectionReset
                ) =>
            {
                Err(err.into())
            }
            _ => Ok(()),
        }
    }
}
