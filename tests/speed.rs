// SPDX-License-Identifier: GPL-3.0-or-later
//! The kitten keeps up with fast screens and costs next to nothing. Real time and a release build
//! are part of the claim, so an ordinary `cargo test` leaves this out:
//! `cargo test --release --test speed -- --nocapture`
use std::f64::consts::TAU;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::mpsc::{Receiver, channel};
use std::thread::sleep;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// The fastest common screens.
const HERTZ: u32 = 240;
/// Reports of the mouse during one refresh, about a thousand per second.
const REPORTS: u32 = 4;
/// Poses of the sitting kitten per second, and some patience.
const POSES: usize = 30 + 3;
/// The same for a kitten that plays with its ball on a line, and for one that sleeps there.
const PLAYING: usize = 60 + 6;
const NAPPING: usize = 15 + 3;
const SECOND: Duration = Duration::from_secs(1);
/// The kitten moves in steps of this length. Looking twice during one shows the same picture.
const STEP: Duration = Duration::from_millis(4);

/// What the kitten said.
enum Said {
    Scene,
    Needle,
    /// It waits for the next refresh since then.
    Ready(Instant),
}

/// The real program in front of an imitation of niri.
struct Stage {
    dir: PathBuf,
    kitten: Child,
    niri: UnixStream,
    said: Receiver<Said>,
    start: Instant,
}

/// Processor time and wake-ups of the program so far.
#[derive(Clone, Copy)]
struct Cost {
    cpu: Duration,
    wakes: u64,
}

fn listen(stream: UnixStream) -> Receiver<Said> {
    let (tell, said) = channel();
    std::thread::spawn(move || {
        let mut stream = BufReader::new(stream);
        let mut line = String::new();
        while stream.read_line(&mut line).is_ok_and(|n| n > 0) {
            let header: Value = serde_json::from_str(&line).unwrap();
            line.clear();
            let mut pixels =
                vec![0; header["bytes"].as_u64().unwrap_or(0) as usize];
            stream.read_exact(&mut pixels).unwrap();
            let what = match header["image"]["layer"].as_u64() {
                Some(0) => Said::Scene,
                Some(_) => Said::Needle,
                None => Said::Ready(Instant::now()),
            };
            if tell.send(what).is_err() {
                return;
            }
        }
    });
    said
}

impl Stage {
    fn new(name: &str, scale: u32) -> Self {
        let dir = std::env::temp_dir()
            .join(format!("mewstep-speed-{name}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let socket = UnixListener::bind(dir.join("niri.companion")).unwrap();
        let kitten = Command::new(env!("CARGO_BIN_EXE_mewstep"))
            .arg("run")
            .env("NIRI_SOCKET", dir.join("niri.sock"))
            .env("XDG_STATE_HOME", &dir)
            .spawn()
            .unwrap();
        let niri = socket.accept().unwrap().0;
        let said = listen(niri.try_clone().unwrap());
        let mut stage = Self {
            dir,
            kitten,
            niri,
            said,
            start: Instant::now(),
        };
        stage.say(json!({"output": {"scale": scale, "refresh_us": 1_000_000 / HERTZ}}));
        stage.say(json!({"look": {"visible": true}}));
        stage.point();
        stage
    }

    fn say(&mut self, message: Value) {
        writeln!(self.niri, "{message}").unwrap();
    }

    /// Lead the kitten around in a wide circle, once in two seconds.
    fn point(&mut self) {
        let time = self.start.elapsed();
        let (y, x) = (time.as_secs_f64() * TAU / 2.).sin_cos();
        let (x, y) = (900. + 400. * x, 600. + 400. * y);
        let motion = json!({"t": time.as_micros() as u64, "x": x, "y": y});
        self.say(json!({"motion": motion}));
    }

    fn cost(&self) -> Cost {
        let proc = PathBuf::from(format!("/proc/{}", self.kitten.id()));
        let read = |file: &str| fs::read_to_string(proc.join(file)).unwrap();
        let nanos = read("schedstat")
            .split(' ')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        Cost {
            cpu: Duration::from_nanos(nanos),
            wakes: field(&read("status"), "voluntary_ctxt_switches:"),
        }
    }

    /// Kilobytes in memory, and how many of them belong to the program alone. The rest is its
    /// file in the disk cache.
    fn memory(&self) -> (u64, u64) {
        let status =
            fs::read_to_string(format!("/proc/{}/status", self.kitten.id()))
                .unwrap();
        (field(&status, "VmRSS:"), field(&status, "RssAnon:"))
    }

    /// Wait until the kitten has shown itself.
    fn appear(&self) {
        while !matches!(
            self.said.recv_timeout(SECOND * 5).unwrap(),
            Said::Ready(_)
        ) {}
    }

    /// What a time of leaving it alone costs, and how many messages arrive meanwhile.
    fn watch(&self, time: Duration) -> (Cost, usize) {
        self.said.try_iter().count();
        let before = self.cost();
        sleep(time);
        let after = self.cost();
        let cost = Cost {
            cpu: after.cpu - before.cpu,
            wakes: after.wakes - before.wakes,
        };
        (cost, self.said.try_iter().count())
    }

    /// Move the pointer without a pause and return the processor time for one refresh. After a
    /// second to set off and to read the frames of the run, each refresh has to show a new scene.
    /// A step passes between two of them however late a busy computer makes either.
    fn run(&mut self, refreshes: u32) -> Duration {
        let mut before = self.cost().cpu;
        for i in 0..HERTZ + refreshes {
            if i == HERTZ {
                before = self.cost().cpu;
            }
            // It also draws by itself when a refresh is long in coming. On a busy computer its
            // scene may be here already and the request that belongs to it not yet.
            let drawn = self.said.try_iter();
            let mut scenes = drawn.filter(|s| matches!(s, Said::Scene)).count();
            self.say(json!({"frame": {}}));
            for _ in 0..REPORTS {
                self.point();
                sleep(SECOND / HERTZ / REPORTS);
            }
            let ready = loop {
                match self.said.recv_timeout(SECOND * 5).unwrap() {
                    Said::Scene => scenes += 1,
                    Said::Needle => {}
                    Said::Ready(at) => break at,
                }
            };
            assert!(scenes > 0 || i < HERTZ, "refresh {i} showed nothing new");
            sleep((ready + STEP).saturating_duration_since(Instant::now()));
        }
        (self.cost().cpu - before) / refreshes
    }

    /// Type on for this many refreshes, ten letters a second, with the kitten pushing its ball
    /// after the caret. Returns the processor time for one refresh.
    fn type_on(&mut self, caret: &mut Value, refreshes: u32) -> Duration {
        let before = self.cost().cpu;
        for i in 0..refreshes {
            if i % (HERTZ / 10) == 0 {
                caret["x"] = json!(caret["x"].as_f64().unwrap() + 8.);
                self.say(json!({"typing": {}}));
                self.say(json!({"caret": caret}));
            }
            self.say(json!({"frame": {}}));
            sleep(SECOND / HERTZ);
        }
        (self.cost().cpu - before) / refreshes
    }

    /// Move the pointer to and fro by a pixel, far from the kitten, in each of so many refreshes.
    /// Returns the processor time for one.
    fn tremble(&mut self, refreshes: u32) -> Duration {
        let before = self.cost().cpu;
        for i in 0..refreshes {
            let motion = json!({"x": 500 + i % 2, "y": 1100});
            self.say(json!({"motion": motion}));
            self.say(json!({"frame": {}}));
            sleep(SECOND / HERTZ);
        }
        (self.cost().cpu - before) / refreshes
    }
}
impl Drop for Stage {
    fn drop(&mut self) {
        let _ = self.kitten.kill();
        let _ = self.kitten.wait();
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn field(status: &str, name: &str) -> u64 {
    let line = status.lines().find_map(|line| line.strip_prefix(name));
    line.unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap()
}

/// On the fastest screen the kitten may ask for half of a processor core. With twice the pixels
/// per side it may ask for a whole one, because with more it could not keep up.
#[test]
fn the_kitten_keeps_up_and_costs_little() {
    for (scale, share) in [(1, 0.5), (2, 1.)] {
        let mut stage = Stage::new("run", scale);
        stage.appear();
        let (start, _) = stage.memory();
        println!("scale {scale}, just started: {start} kB");
        assert!(start < 6 * 1024, "{start} kB: are all frames in memory?");

        let each = stage.run(HERTZ * 4);
        let most = 1. / each.as_secs_f64();
        println!(
            "scale {scale}, running: {each:?} a refresh, enough for {most:.0} Hz"
        );
        assert!(each < (SECOND / HERTZ).mul_f64(share), "{each:?} a refresh");

        // Time to brake, sit down and let the thread hang still.
        sleep(SECOND * 3);
        let (cost, pictures) = stage.watch(SECOND * 3);
        println!(
            "scale {scale}, sitting: {pictures} pictures and {:?} in 3 s",
            cost.cpu
        );
        assert!(pictures <= POSES * 3, "{pictures} pictures in 3 s");
        assert!(cost.cpu < SECOND * 3 / 20, "{:?} in 3 s", cost.cpu);

        stage.say(json!({"look": {"visible": false}}));
        sleep(SECOND / 4);
        let (cost, messages) = stage.watch(SECOND);
        assert_eq!((messages, cost.wakes), (0, 0), "a hidden kitten sleeps");

        // Somebody writes without touching the mouse.
        let mut caret = json!({"x": 900, "y": 600, "width": 8, "height": 20, "scale": scale});
        stage.say(json!({"caret": &caret}));
        for _ in 0..6 {
            stage.say(json!({"typing": {}}));
        }
        // After five seconds it kicks its ball, after eleven it sleeps.
        for (game, pause, poses, share) in
            [("playing", 5, PLAYING, 10), ("napping", 3, NAPPING, 20)]
        {
            sleep(SECOND * pause);
            let (cost, pictures) = stage.watch(SECOND * 3);
            println!(
                "scale {scale}, {game}: {pictures} pictures and {:?} in 3 s",
                cost.cpu
            );
            let most = poses * 3;
            assert!((1..=most).contains(&pictures), "{pictures} in 3 s");
            assert!(cost.cpu < SECOND * 3 / share, "{:?} in 3 s", cost.cpu);
        }

        // Two seconds to set off and to read the frames of the push.
        stage.type_on(&mut caret, HERTZ * 2);
        stage.said.try_iter().count();
        let each = stage.type_on(&mut caret, HERTZ * 3);
        let pictures = stage.said.try_iter();
        let pictures = pictures.filter(|s| matches!(s, Said::Scene)).count();
        println!(
            "scale {scale}, pushing: {pictures} pictures in 3 s, {each:?} a refresh"
        );
        assert!(pictures > 200, "{pictures} pictures in 3 s: does it push?");
        assert!(each < (SECOND / HERTZ).mul_f64(share), "{each:?} a refresh");
        // The mouse trembles far away, and the thread leads all across the screen.
        stage.say(json!({"look": {"visible": true}}));
        let each = stage.tremble(HERTZ * 2);
        println!("scale {scale}, trembling: {each:?} a refresh");
        assert!(each < (SECOND / HERTZ).mul_f64(share), "{each:?} a refresh");
        stage.say(json!({"look": {"visible": false}}));
        stage.say(json!({"caret": null}));
        sleep(SECOND / 4);
        let (cost, messages) = stage.watch(SECOND);
        assert_eq!((messages, cost.wakes), (0, 0), "nobody to play beside");
        let (all, own) = stage.memory();
        println!("scale {scale}, at the end: {all} kB, {own} of its own");
        assert!(own < 4 * 1024, "{own} kB of its own");
    }
}
