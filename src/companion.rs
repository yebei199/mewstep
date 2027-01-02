// SPDX-License-Identifier: GPL-3.0-or-later
//! The conversation with niri: hear about the pointer, answer with pictures.
use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::chase::Chase;
use crate::edge::Axis;
use crate::layers::{Brush, Card, Layers};
use crate::perch::{Area, Spot};
use crate::playback::{Input, Player, Sample};
use crate::theme::Theme;
use crate::trail::Trail;
use crate::writing::Writing;
use crate::{Result, settings};

/// How often to look for a new size chosen on the command line.
const CHECK: Duration = Duration::from_secs(1);
/// A longer time between two refreshes means that nothing moved.
const STALL: Duration = Duration::from_millis(60);
/// Assumed until niri tells the refresh interval.
const REFRESH: Duration = Duration::from_micros(16_667);

/// The companion socket next to niri's own.
pub fn socket() -> Result<PathBuf> {
    let niri =
        std::env::var_os("NIRI_SOCKET").ok_or("NIRI_SOCKET is not set")?;
    Ok(PathBuf::from(niri).with_extension("companion"))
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
    chase: Option<Chase>,
    /// The resize cursor the application asks for.
    axis: Option<Axis>,
    inbox: Vec<u8>,
    /// niri's clock at one instant of ours.
    clock: Option<(Instant, u64)>,
    visible: bool,
    scale: i32,
    size: u32,
    checked: Option<Instant>,
    refresh: Duration,
    /// When niri last announced a refresh. The first version of the protocol did not.
    drawn: Option<Instant>,
    /// The time between the last two refreshes: a busy computer skips some.
    pace: Option<Duration>,
    /// The next picture has to wait until then.
    due: Option<Instant>,
    trail: Trail,
    writing: Writing,
    /// Every screen the pointer has been on.
    screens: HashMap<String, Area>,
    /// Like `scale`, for the screen with the caret.
    caret_scale: i32,
    layers: Layers,
}

impl Companion {
    pub fn new(stream: UnixStream, theme: Theme) -> Self {
        Self {
            stream,
            chase: None,
            axis: None,
            size: theme.size,
            theme,
            inbox: Vec::new(),
            clock: None,
            visible: false,
            scale: 1,
            checked: None,
            refresh: REFRESH,
            drawn: None,
            pace: None,
            due: None,
            trail: Trail::default(),
            writing: Writing::default(),
            screens: HashMap::new(),
            caret_scale: 1,
            layers: Layers::default(),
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
            self.axis = look["shape"].as_str().and_then(Axis::of);
            if let Some(chase) = &mut self.chase {
                chase.want(self.axis, Instant::now());
            }
        }
        if let Some(output) = message.get("output") {
            self.scale = whole_scale(output);
            if let (Some(name), Some(screen)) =
                (output["name"].as_str(), area(output))
            {
                self.screens.insert(name.to_owned(), screen);
            }
            self.refresh = output["refresh_us"]
                .as_u64()
                .map_or(REFRESH, Duration::from_micros)
                .clamp(Duration::from_millis(2), Duration::from_millis(50));
        }
        if message.get("frame").is_some() {
            let now = Instant::now();
            let took = self.drawn.replace(now).map(|last| now - last);
            self.pace = took.filter(|took| *took < STALL);
            self.due = None;
        }
        if let Some(caret) = message.get("caret") {
            self.caret_scale = whole_scale(caret);
            self.writing.caret(area(caret), Instant::now());
        }
        if let Some(body) = message.get("typing") {
            let at = self.when(body);
            self.writing.key(at);
            if let Some(chase) = &mut self.chase {
                chase.key(at);
            }
        }
        let number = |v: &Value| v.as_f64().unwrap_or(0.);
        if let Some(body) = message.get("motion") {
            let at = self.when(body);
            let to = [number(&body["x"]), number(&body["y"])];
            let unit = self.unit();
            self.chase
                .get_or_insert_with(|| {
                    let player = Player::new(self.theme.graph.clone(), at);
                    let needle = self.theme.needle.clone();
                    let mut chase = Chase::new(player, needle, unit, to, at)
                        .with_outings(self.theme.line);
                    chase.want(self.axis, at);
                    chase
                })
                .point(to, at);
            self.trail.add(at, to);
            self.writing.pointer(to, at);
            self.hurry();
            return;
        }
        let (body, input) = if let Some(body) = message.get("scroll") {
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
        self.writing.mouse();
        if let Some(chase) = &mut self.chase {
            chase.react(input, at);
        }
        self.hurry();
    }

    /// Do not wait for a refresh before the needle is shown again.
    fn hurry(&mut self) {
        if !self.layers.show_needle() {
            self.due = None;
        }
    }

    /// Screen pixels per pixel at the size the artwork was made for.
    fn unit(&self) -> f64 {
        f64::from(self.size.max(1)) / f64::from(self.theme.size)
    }

    /// The caret if somebody writes there.
    fn spot(&mut self, now: Instant) -> Option<Spot> {
        let (caret, rests) = self.writing.now(now)?;
        let middle = [caret.x + caret.width / 2., caret.y + caret.height / 2.];
        let screen = self.screens.values().find(|s| s.contains(middle));
        Some(Spot {
            caret,
            rests,
            screen: screen.copied(),
        })
    }

    /// Bring the screen up to date. Returns when to look again.
    fn show(&mut self, now: Instant) -> Result<Option<Instant>> {
        let spot = self.spot(now);
        let due = self.writing.due(now);
        let unit = self.unit();
        if let Some(chase) = &mut self.chase {
            chase.resize(unit);
            chase.call(spot.as_ref(), now);
        }
        let called = self.chase.as_ref().is_some_and(Chase::called);
        if !self.visible && !called {
            self.vanish(now)?;
            return Ok(due);
        }
        if self.checked.is_none_or(|at| now >= at + CHECK) {
            self.size = settings::size()?.unwrap_or(self.theme.size);
            self.checked = Some(now);
        }
        let check = now + CHECK;
        let check = due.map_or(check, |at| at.min(check));
        if self.size == 0 {
            let message = self.layers.sweep();
            self.write(&message)?;
            return Ok(Some(check));
        }
        if let Some(due) = self.due.filter(|due| now < *due) {
            return Ok(Some(due));
        }
        let unit = self.unit();
        let Some(chase) = &mut self.chase else {
            return Ok(None);
        };
        chase.resize(unit);
        let sample = chase.sample(now);
        let (moves, edge) = (chase.moves(), chase.due());
        let next = self.draw(&sample, now)?;
        if !moves {
            self.due = None;
            let next = next.min(check);
            return Ok(Some(edge.map_or(next, |at| at.min(next))));
        }
        // In step with the screen if niri can tell, otherwise at the same rate. The timer also
        // covers a refresh that never comes.
        self.write(b"{\"frame\": {}}\n")?;
        let wait = self.refresh * if self.drawn.is_some() { 4 } else { 1 };
        let last = self.due.filter(|due| now < *due + self.refresh);
        self.due = Some(last.unwrap_or(now) + wait);
        Ok(self.due)
    }

    /// Nobody writes and the pointer is hidden: the kitten goes with it.
    fn vanish(&mut self, now: Instant) -> Result<()> {
        if let Some(chase) = &mut self.chase {
            chase.home(now);
        }
        let message = self.layers.take_from_caret();
        self.write(&message)
    }

    /// Draw what has changed. Returns when the next pose is due.
    fn draw(&mut self, sample: &Sample, now: Instant) -> Result<Instant> {
        // niri moves the needle at once but shows the yarn a refresh after the kitten drew it.
        let lead = self.trail.ahead(now, self.pace.unwrap_or(self.refresh));
        let Some(chase) = &self.chase else {
            return Ok(sample.deadline);
        };
        let (yarn, ball) = (chase.yarn(lead, sample.yarn), chase.ball());
        let needle = Card::Needle {
            frame: chase.needle(),
        };
        let mut brush = Brush {
            theme: &mut self.theme,
            size: self.size,
            pointer_scale: self.scale,
            caret_scale: self.caret_scale,
        };
        let messages = if let Some(place) = chase.away() {
            let caret = chase.called();
            let kitten = Card::kitten(sample.pose, place, caret);
            if !self.visible {
                self.layers.lay_lowest(kitten, &mut brush)
            } else if caret && !self.writing.seeks_pointer() {
                // Nobody looks at the pointer.
                self.layers.lay(vec![kitten], &mut brush)
            } else {
                let mut cards = vec![kitten];
                cards.extend(Card::thread(&yarn));
                cards.push(needle);
                self.layers.lay(cards, &mut brush)
            }
        } else if self.visible {
            let scene = Card::scene(&yarn, sample.pose, ball);
            self.layers.lay(vec![scene, needle], &mut brush)
        } else {
            return Ok(sample.deadline);
        }?;
        self.write(&messages)?;
        Ok(sample.deadline)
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

/// Whole pixels per logical pixel of a screen.
fn whole_scale(message: &Value) -> i32 {
    let scale = message["scale"].as_f64().unwrap_or(1.);
    (scale.ceil() as i32).clamp(1, 8)
}

/// The area in a message, unless it has none.
fn area(message: &Value) -> Option<Area> {
    let number = |name: &str| message[name].as_f64();
    Some(Area {
        x: number("x")?,
        y: number("y")?,
        width: number("width")?,
        height: number("height")?,
    })
}

#[cfg(test)]
mod tests {
    use std::thread::sleep;

    use serde_json::json;

    use super::*;
    use crate::tests::{png, theme};

    /// A pose lasts a second here, so nothing else asks to be woken within the wait.
    #[test]
    fn the_wait_for_a_resize_cursor_wakes_only_while_it_lasts() -> Result<()> {
        let look = json!({"frame": 0, "knot": [0, 0]});
        let manifest = json!({
            "version": 2, "fps": 1, "size": 8, "density": 1, "start": "a",
            "needle": {"first": 0, "swing": 0, "knots": [[0, 0]],
                "double": {"ew": look, "ns": look, "nwse": look, "nesw": look}},
            "states": {"a": {"first": 0, "count": 1, "then": {"go": "a"}}},
            "frames": [[0, 4, 4]],
        });
        // The far end stays open and takes the few small pictures.
        let (ours, _niri) = UnixStream::pair()?;
        let theme = theme(manifest, &[png(8, 8, &[255; 256])])?;
        let mut kitten = Companion::new(ours, theme);
        let say = |kitten: &mut Companion, visible: bool, shape: &str| {
            let look = json!({"visible": visible, "shape": shape});
            kitten.hear(&json!({"look": look}));
        };
        say(&mut kitten, true, "default");
        kitten.hear(&json!({"motion": {"x": 99, "y": 99}}));
        kitten.show(Instant::now())?;
        sleep(Duration::from_millis(2050));
        let far = Duration::from_millis(500);
        let now = Instant::now();
        assert!(kitten.show(now)?.is_some_and(|at| at > now + far));

        let before = Instant::now();
        say(&mut kitten, true, "ew-resize");
        let after = Instant::now();
        let wake = kitten.show(after)?.ok_or("no wake-up")?;
        let wait = Duration::from_millis(60);
        assert!((before + wait..=after + wait).contains(&wake));

        say(&mut kitten, false, "ew-resize");
        assert_eq!(kitten.show(Instant::now())?, None);

        say(&mut kitten, true, "default");
        let now = Instant::now();
        assert!(kitten.show(now)?.is_some_and(|at| at > now + wait));
        Ok(())
    }
}
