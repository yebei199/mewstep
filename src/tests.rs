// SPDX-License-Identifier: GPL-3.0-or-later
use std::borrow::Cow;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::*;
use crate::graph::{Manifest, When};
use crate::playback::{Input, Player, Sample};

fn png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Rgba);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(rgba).unwrap();
    writer.finish().unwrap();
    out
}

fn theme(manifest: Value, images: &[Vec<u8>]) -> Result<Theme> {
    Theme::new(manifest.to_string().as_bytes(), Cow::Owned(images.concat()))
}

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

/// One image, red on the left and blue on the right, with the hotspot in the middle.
fn pair(density: f64) -> (Value, Vec<Vec<u8>>) {
    let manifest = json!({
        "version": 2, "fps": 10, "size": 8, "density": density, "start": "a",
        "states": {"a": {"first": 0, "count": 1, "then": {"go": "a"}}},
        "frames": [[0, 4, 4]],
    });
    let pixels: Vec<u8> = (0..64)
        .flat_map(|i| if i % 8 < 4 { RED } else { BLUE })
        .collect();
    (manifest, vec![png(8, 8, &pixels)])
}

/// The drawn pixel at this offset from the hotspot.
fn pixel(
    theme: &mut Theme,
    size: u32,
    scale: i32,
    sample: &Sample,
    x: f64,
    y: f64,
) -> [u8; 4] {
    let p = theme.draw(sample, size, scale).unwrap();
    let at = |v: f64, corner: i32| {
        ((v - f64::from(corner)) * f64::from(scale)).floor() as i32
    };
    let (x, y) = (at(x, p.x), at(y, p.y));
    if !(0..p.width).contains(&x) || !(0..p.height).contains(&y) {
        return [0; 4];
    }
    let i = ((y * p.width + x) * 4) as usize;
    p.pixels[i..i + 4].try_into().unwrap()
}

fn sample(mirror: bool, tilt: f64) -> Sample {
    let (manifest, images) = pair(1.);
    let theme = theme(manifest, &images).unwrap();
    let now = Instant::now();
    let mut sample = Player::new(theme.graph.clone(), now).sample(now);
    sample.mirror = mirror;
    sample.tilt = tilt;
    sample
}

#[test]
fn sprites_mirror_scale_and_tilt_around_the_hotspot() {
    for (size, scale) in [(8, 1), (8, 2), (4, 1), (16, 1), (24, 3)] {
        let (manifest, images) = pair(1.);
        let mut theme = theme(manifest, &images).unwrap();
        let near = f64::from(size) / 4.;
        let mut look = |sample: &Sample, x, y| {
            pixel(&mut theme, size, scale, sample, x, y)
        };
        let plain = sample(false, 0.);
        assert_eq!(look(&plain, -near, 0.), RED);
        assert_eq!(look(&plain, near, 0.), BLUE);
        assert_eq!(look(&plain, f64::from(size) * 0.5 + 0.5, 0.), [0; 4]);
        let mirrored = sample(true, 0.);
        assert_eq!(look(&mirrored, -near, 0.), BLUE);
        assert_eq!(look(&mirrored, near, 0.), RED);
        // Tilting a sprite that faces right by a quarter turn points it down, and its mirror
        // image points down as well.
        for mirror in [false, true] {
            let down = sample(mirror, std::f64::consts::FRAC_PI_2);
            assert_eq!(look(&down, 0., near), BLUE);
            assert_eq!(look(&down, 0., -near), RED);
        }
        // Nothing of the earlier poses is left behind.
        assert_eq!(look(&plain, -near, 0.), RED);
    }
}

#[test]
fn stored_density_does_not_change_the_size_on_screen() {
    let (manifest, images) = pair(2.);
    let mut theme = theme(manifest, &images).unwrap();
    let p = theme.draw(&sample(false, 0.), 8, 1).unwrap();
    assert_eq!((p.width, p.height, p.x, p.y), (4, 4, -2, -2));
}

#[test]
fn broken_themes_are_rejected() {
    let (good, images) = pair(1.);
    assert!(theme(good.clone(), &images).is_ok());
    for (pointer, value) in [
        ("/version", json!(1)),
        ("/fps", json!(0)),
        ("/size", json!(0)),
        ("/density", json!(0)),
        ("/start", json!("b")),
        ("/states/a/count", json!(0)),
        ("/states/a/count", json!(2)),
        ("/states/a/first", json!(u64::MAX)),
        ("/states/a/hold", json!(0)),
        ("/states/a/then/go", json!("b")),
        (
            "/states/a/on",
            json!([{"if": "press", "go": "b", "entries": 1}]),
        ),
        (
            "/states/a/on",
            json!([{"if": "press", "go": "a", "entries": 0}]),
        ),
        (
            "/states/a/on",
            json!([{"if": "press", "go": "a", "entries": 2}]),
        ),
        (
            "/states/a/on",
            json!([{"if": "sneeze", "go": "a", "entries": 1}]),
        ),
        (
            "/states/a/on",
            json!([{"if": "quiet", "ms": u32::MAX, "go": "a", "entries": 1}]),
        ),
        ("/frames", json!([])),
        ("/frames", json!([[0, 4, 4], [0, 4, 4]])),
        ("/frames", json!([[1_000_000, 4, 4]])),
        ("/frames", json!([[3, 4, 4]])),
    ] {
        let mut bad = good.clone();
        if let Some(slot) = bad.pointer_mut(pointer) {
            *slot = value.clone();
        } else {
            let (parent, key) = pointer.rsplit_once('/').unwrap();
            bad.pointer_mut(parent).unwrap()[key] = value.clone();
        }
        assert!(theme(bad, &images).is_err(), "{pointer} = {value}");
    }
}

/// Ten ticks per second. `walk` has two copies, one for each half of `rest`.
fn walker() -> (Player, Instant) {
    let manifest = json!({
        "version": 2, "fps": 10, "size": 8, "density": 1, "start": "rest",
        "states": {
            "rest": {"first": 0, "count": 4, "hold": 5, "then": {"go": "rest"}, "on": [
                {"if": "move", "travel": 5, "go": "walk", "entries": 2},
                {"if": "press", "go": "tap", "entries": 1},
                {"if": "keen", "go": "spin", "entries": 1},
                {"if": "quiet", "ms": 10000, "go": "nap", "entries": 1}]},
            "walk": {"first": 4, "count": 3, "then": {"go": "run", "at": 1, "step": 2}, "lean": true},
            "run": {"first": 10, "count": 6, "then": {"go": "run"}, "lean": true, "on": [
                {"if": "back", "go": "turn", "entries": 1},
                {"if": "still", "ms": 300, "go": "tap", "entries": 1}]},
            "turn": {"first": 16, "count": 2, "flip": true, "then": {"go": "run"}},
            "tap": {"first": 18, "count": 2, "then": {"go": "rest"}},
            "spin": {"first": 20, "count": 2, "then": {"go": "spin"}, "on": [
                {"if": "calm", "ms": 500, "go": "rest", "entries": 1}]},
            "nap": {"first": 22, "count": 1, "then": {"go": "nap"}, "on": [
                {"if": "move", "travel": 0, "go": "walk", "entries": 2}]},
        },
        "frames": (0..23).map(|_| (0, 0., 0.)).collect::<Vec<_>>(),
    });
    let manifest: Manifest = serde_json::from_value(manifest).unwrap();
    let now = Instant::now();
    (Player::new(manifest.graph().unwrap().into(), now), now)
}
const MS: Duration = Duration::from_millis(1);

/// Move this many pixels per 10 ms between two times.
fn travel(
    p: &mut Player,
    epoch: Instant,
    from: u32,
    to: u32,
    dx: f64,
    dy: f64,
) {
    for ms in (from..to).step_by(10) {
        p.react(Input::Move(dx, dy), epoch + MS * ms);
    }
}

#[test]
fn a_rule_enters_the_copy_nearest_to_the_visible_pose() {
    // `rest` shows each of its four frames for 500 ms. The copies start at frames 0 and 2.
    for (ms, first) in [(100, 4), (900, 7), (1300, 7), (1900, 4)] {
        let (mut p, epoch) = walker();
        travel(&mut p, epoch, ms, ms + 60, -2., 0.);
        assert_eq!(p.sample(epoch + MS * (ms + 100)).frame, first, "{ms}");
    }
}

#[test]
fn a_clip_hands_over_to_the_frame_that_matches_its_copy() {
    // The clip starts at tick 1 or 11 and lasts three frames. Its copies lead to run frames 1 and
    // 3.
    for (from, first, then) in [(0, 4, 11), (1000, 7, 13)] {
        let (mut p, epoch) = walker();
        travel(&mut p, epoch, from, from + 100, -2., 0.);
        for i in 0..3 {
            travel(
                &mut p,
                epoch,
                from + 100 * (i + 1),
                from + 100 * (i + 2),
                -2.,
                0.,
            );
            let now = epoch + MS * (from + 100 * (i + 1) + 90);
            assert_eq!(p.sample(now).frame, first + i as usize);
        }
        assert_eq!(p.sample(epoch + MS * (from + 400)).frame, then);
    }
}

#[test]
fn a_nudge_does_not_start_a_run_and_jitter_does_not_turn_it() {
    let (mut p, epoch) = walker();
    p.react(Input::Move(-4., 0.), epoch);
    p.react(Input::Move(-4., 0.), epoch + MS * 1000);
    assert_eq!(p.state(epoch + MS * 1200), "rest");
    travel(&mut p, epoch, 2000, 3000, -2., 0.);
    p.react(Input::Move(2., 0.), epoch + MS * 3000);
    p.react(Input::Move(-1., 0.), epoch + MS * 3010);
    p.react(Input::Move(2., 0.), epoch + MS * 3020);
    assert_eq!(p.state(epoch + MS * 3100), "run");
    p.react(Input::Move(2., 0.), epoch + MS * 3110);
    let turning = p.sample(epoch + MS * 3200);
    assert_eq!((turning.frame, turning.mirror), (16, true));
    let turned = p.sample(epoch + MS * 3400);
    assert_eq!((turned.frame, turned.mirror), (10, false));
}

#[test]
fn a_click_waits_for_a_state_that_answers_it_but_not_forever() {
    for (click, answered) in [(900, true), (500, false)] {
        let (mut p, epoch) = walker();
        travel(&mut p, epoch, 0, click, -2., 0.);
        p.react(Input::Press, epoch + MS * click);
        travel(&mut p, epoch, click, 1000, -2., 0.);
        // Stopping leads through `tap` to `rest`, which answers a click with another `tap`.
        assert_eq!(p.state(epoch + MS * 1300), "tap");
        assert_eq!(p.state(epoch + MS * 1400), "rest");
        let next = if answered { "tap" } else { "rest" };
        assert_eq!(p.state(epoch + MS * 1500), next);
        assert_eq!(p.state(epoch + MS * 1700), "rest");
    }
}

#[test]
fn only_sustained_scrolling_counts_as_keen() {
    let (mut p, epoch) = walker();
    for i in 0..20 {
        p.react(Input::Scroll(1.), epoch + MS * (i * 1000));
    }
    assert_eq!(p.state(epoch + MS * 20_000), "rest");
    for i in 0..8 {
        p.react(Input::Scroll(-1.), epoch + MS * (20_000 + i * 50));
    }
    assert_eq!(p.state(epoch + MS * 20_500), "spin");
    p.react(Input::Scroll(0.), epoch + MS * 20_800);
    assert_eq!(p.state(epoch + MS * 21_000), "rest");
}

#[test]
fn tilt_follows_the_pointer_and_levels_out_at_rest() {
    let (mut p, epoch) = walker();
    travel(&mut p, epoch, 0, 1000, -4., 4.);
    let tilt = p.sample(epoch + MS * 1000).tilt;
    assert!((0.3..=0.42).contains(&tilt), "{tilt}");
    travel(&mut p, epoch, 1000, 2000, -4., -4.);
    assert!(p.sample(epoch + MS * 2000).tilt < -0.3);
    assert_eq!(p.sample(epoch + MS * 4000).tilt, 0.);
}

#[test]
fn the_same_motion_looks_the_same_at_every_event_rate() {
    let look = |every: u32| {
        let (mut p, epoch) = walker();
        let mut seen = vec![];
        for ms in (0..6000).step_by(every as usize) {
            if ms < 2000 || (3000..4000).contains(&ms) {
                let way = if ms < 2000 { -1. } else { 1. };
                p.react(
                    Input::Move(way * 0.4 * f64::from(every), 0.),
                    epoch + MS * ms,
                );
            }
            if ms % 100 == 0 {
                let s = p.sample(epoch + MS * ms);
                seen.push((s.frame, s.mirror));
            }
        }
        seen
    };
    let reference = look(1);
    for every in [2, 4, 5, 10] {
        let seen = look(every);
        let differ =
            reference.iter().zip(&seen).filter(|(a, b)| a != b).count();
        // A burst is noticed at most one tick later, which can also pick the neighbouring copy.
        assert!(differ <= 12, "{every}: {differ} of {}", seen.len());
        assert_eq!(reference.last(), seen.last());
    }
}

#[test]
fn a_long_absence_ends_where_waiting_would() {
    let (mut p, epoch) = walker();
    travel(&mut p, epoch, 0, 1000, -2., 0.);
    let day = MS * 86_400_000;
    let (jumped, began) = (p.sample(epoch + day), Instant::now());
    assert_eq!(jumped.frame, 22);
    p.react(Input::Move(-1., 0.), epoch + day);
    assert_eq!(p.state(epoch + day + MS * 100), "walk");
    assert!(began.elapsed() < Duration::from_secs(1));
}

#[test]
fn the_next_pose_is_announced_exactly_when_it_appears() {
    let (p, epoch) = walker();
    for ms in [0, 1, 499, 500, 1234] {
        let now = epoch + MS * ms;
        let shown = p.sample(now);
        // `rest` holds a frame for 500 ms.
        assert_eq!(shown.deadline, epoch + MS * ((ms / 500 + 1) * 500));
        assert_eq!(p.sample(shown.deadline - MS).frame, shown.frame);
        assert_ne!(p.sample(shown.deadline).frame, shown.frame);
    }
}

#[test]
fn the_shipped_kitten_answers_every_input() {
    let theme = Theme::builtin().unwrap();
    let states = &theme.graph.states;
    let has = |test: fn(&When) -> bool| {
        states.iter().flat_map(|s| &s.on).any(|r| test(&r.when))
    };
    assert!(
        has(|w| matches!(w, When::Move { .. }))
            && has(|w| matches!(w, When::Press))
    );
    assert!(
        has(|w| matches!(w, When::Scroll)) && has(|w| matches!(w, When::Keen))
    );

    let epoch = Instant::now();
    let mut p = Player::new(theme.graph.clone(), epoch);
    assert_eq!(p.state(epoch + MS * 100), "sit");
    travel(&mut p, epoch, 1000, 2000, 8., 0.);
    assert_eq!(p.state(epoch + MS * 2000), "run");
    assert!(!p.sample(epoch + MS * 2000).mirror);
    assert_eq!(p.state(epoch + MS * 4000), "sit");
    p.react(Input::Press, epoch + MS * 4000);
    assert_eq!(p.state(epoch + MS * 4300), "pat");
    assert_eq!(p.state(epoch + MS * 6000), "sit");
    for i in 0..12 {
        p.react(Input::Scroll(1.), epoch + MS * (6000 + i * 60));
        if i == 4 {
            assert_eq!(p.state(epoch + MS * 6240), "sit-hug");
        }
    }
    assert_eq!(p.state(epoch + MS * 7400), "back");
    assert_eq!(p.state(epoch + MS * 10_000), "sit");
    assert_eq!(p.state(epoch + MS * 20_000), "sleep");
    travel(&mut p, epoch, 20_000, 21_000, 0., -8.);
    assert_eq!(p.state(epoch + MS * 21_000), "run");
}

/// A kitten at work, and the end of the connection where niri would be.
fn kitten() -> (
    BufReader<UnixStream>,
    std::thread::JoinHandle<std::result::Result<End, String>>,
) {
    let (ours, theirs) = UnixStream::pair().unwrap();
    ours.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let companion = Companion::new(theirs, Theme::builtin().unwrap());
    let kitten =
        std::thread::spawn(move || companion.run().map_err(|e| e.to_string()));
    (BufReader::new(ours), kitten)
}

/// Pictures sent to a pretended niri: their headers, with the payload checked and dropped.
fn next_header(niri: &mut BufReader<UnixStream>) -> Value {
    let mut line = String::new();
    niri.read_line(&mut line).unwrap();
    let header: Value = serde_json::from_str(&line).unwrap();
    let mut payload = vec![0; header["bytes"].as_u64().unwrap_or(0) as usize];
    niri.read_exact(&mut payload).unwrap();
    if let Some(image) = header.get("image") {
        let area = image["width"].as_u64().unwrap()
            * image["height"].as_u64().unwrap();
        assert_eq!(payload.len() as u64, area * 4);
        assert!(payload.iter().any(|b| *b > 0));
    }
    header
}

#[test]
fn the_kitten_talks_to_niri() {
    let (mut niri, kitten) = kitten();
    let say = |niri: &mut BufReader<UnixStream>, message: Value| {
        writeln!(niri.get_mut(), "{message}").unwrap();
    };
    say(&mut niri, json!({"hello": {"protocol": 1}}));
    say(&mut niri, json!({"news": {"from": "the future"}}));
    say(&mut niri, json!({"output": {"scale": 1.5}}));
    say(
        &mut niri,
        json!({"look": {"visible": true, "shape": "default"}}),
    );
    let sitting = next_header(&mut niri);
    assert_eq!(sitting["image"]["scale"], 2);
    let height = |h: &Value| h["image"]["height"].as_i64().unwrap() / 2;
    assert!((85..=110).contains(&height(&sitting)), "{sitting}");
    for i in 0..60 {
        say(
            &mut niri,
            json!({"motion": {"t": i * 10_000, "dx": 9, "dy": 0}}),
        );
        std::thread::sleep(MS * 10);
    }
    let mut widest = 0;
    for _ in 0..30 {
        let width =
            next_header(&mut niri)["image"]["width"].as_i64().unwrap() / 2;
        widest = widest.max(width);
    }
    assert!(widest > 170, "{widest}");
    // Nothing arrives while the pointer is hidden.
    say(&mut niri, json!({"look": {"visible": false}}));
    std::thread::sleep(MS * 200);
    niri.get_ref().set_read_timeout(Some(MS * 300)).unwrap();
    while !niri.buffer().is_empty() || niri.fill_buf().is_ok() {
        next_header(&mut niri);
    }
    say(&mut niri, json!({"bye": {"reason": "replaced"}}));
    assert!(matches!(kitten.join().unwrap(), Ok(End::Replaced)));
}

/// Failing here would make the service restart and take the pointer back.
#[test]
fn a_takeover_in_the_middle_of_a_picture_is_a_quiet_end() {
    let (mut niri, kitten) = kitten();
    let look = json!({"look": {"visible": true}});
    writeln!(
        niri.get_mut(),
        "{}\n{look}",
        json!({"output": {"scale": 8}})
    )
    .unwrap();
    let mut header = String::new();
    niri.read_line(&mut header).unwrap();
    // The rest does not fit into the socket, so the kitten is still writing.
    let header: Value = serde_json::from_str(&header).unwrap();
    assert!(header["bytes"].as_u64().unwrap() > 500_000, "{header}");
    writeln!(niri.get_mut(), "{}", json!({"bye": {"reason": "replaced"}}))
        .unwrap();
    drop(niri);
    assert!(matches!(kitten.join().unwrap(), Ok(End::Replaced)));
}

#[test]
fn commands_are_read_strictly() {
    assert_eq!(parse(&["run"]), Some(Command::Run(None)));
    assert_eq!(
        parse(&["run", "a.json"]),
        Some(Command::Run(Some(Path::new("a.json"))))
    );
    assert_eq!(parse(&["cat"]), Some(Command::Choose(None)));
    assert_eq!(parse(&["system"]), Some(Command::Choose(Some(0))));
    assert_eq!(parse(&["200"]), Some(Command::Choose(Some(200))));
    for bad in [
        &[][..],
        &["0"],
        &["513"],
        &["-1"],
        &["dog"],
        &["cat", "dog"],
        &["run", "a", "b"],
    ] {
        assert_eq!(parse(bad), None, "{bad:?}");
    }
}
