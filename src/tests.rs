// SPDX-License-Identifier: GPL-3.0-or-later
mod caret;

use std::borrow::Cow;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::*;
use crate::chase::Chase;
use crate::edge::Axis;
use crate::graph::{Manifest, When};
use crate::playback::{Input, Player};
use crate::theme::Pose;
use crate::trail::Trail;

pub(crate) fn png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Rgba);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(rgba).unwrap();
    writer.finish().unwrap();
    out
}

pub(crate) fn theme(manifest: Value, images: &[Vec<u8>]) -> Result<Theme> {
    let manifest = manifest.to_string();
    let theme = Theme::new(manifest.as_bytes(), Cow::Owned(images.concat()))?;
    theme.check()?;
    Ok(theme)
}

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

/// One image, red on the left and blue on the right, with the hotspot in the middle.
fn pair(density: f64) -> (Value, Vec<Vec<u8>>) {
    let manifest = json!({
        "version": 2, "fps": 10, "size": 8, "density": density, "start": "a", "needle": {"first": 0, "swing": 0, "knots": [[0, 0]]},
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
    zoom: f64,
    scale: i32,
    pose: &Pose,
    x: f64,
    y: f64,
) -> [u8; 4] {
    let p = theme.draw(pose, zoom, scale).unwrap();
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

fn pose(mirror: bool, tilt: f64) -> Pose {
    Pose {
        mirror,
        tilt,
        ..Pose::default()
    }
}

#[test]
fn sprites_mirror_scale_and_tilt_around_the_hotspot() {
    for (zoom, scale) in [(1., 1), (1., 2), (0.5, 1), (2., 1), (3., 3)] {
        let (manifest, images) = pair(1.);
        let mut theme = theme(manifest, &images).unwrap();
        let near = zoom * 2.;
        let mut look =
            |pose: &Pose, x, y| pixel(&mut theme, zoom, scale, pose, x, y);
        let plain = pose(false, 0.);
        assert_eq!(look(&plain, -near, 0.), RED);
        assert_eq!(look(&plain, near, 0.), BLUE);
        assert_eq!(look(&plain, zoom * 4. + 0.5, 0.), [0; 4]);
        let mirrored = pose(true, 0.);
        assert_eq!(look(&mirrored, -near, 0.), BLUE);
        assert_eq!(look(&mirrored, near, 0.), RED);
        // Tilting a sprite that faces right by a quarter turn points it down, and its mirror
        // image points down as well.
        for mirror in [false, true] {
            let down = pose(mirror, std::f64::consts::FRAC_PI_2);
            assert_eq!(look(&down, 0., near), BLUE);
            assert_eq!(look(&down, 0., -near), RED);
        }
        let moved = Pose {
            shift: [0.5, 0.],
            ..plain
        };
        assert_eq!(look(&moved, near, 0.), BLUE);
        assert_eq!(look(&moved, 0.5 - near, 0.), RED);
        // Nothing of the earlier poses is left behind.
        assert_eq!(look(&plain, -near, 0.), RED);
    }
}

#[test]
fn pictures_are_laid_over_each_other() {
    let (manifest, images) = pair(1.);
    let mut theme = theme(manifest, &images).unwrap();
    for scale in [1, 2] {
        let mut part = |at| {
            let p = theme.draw(&Pose::default(), 1., scale).unwrap();
            p.at(at)
        };
        // Each is 8 wide, red up to its hotspot and blue after it.
        let both = part([10, 5]).under(&part([13, 0]), scale);
        assert_eq!((both.x, both.y), (6, -4));
        assert_eq!((both.width, both.height), (11 * scale, 13 * scale));
        let pixel = |x: i32, y: i32| -> [u8; 4] {
            let i = ((y + 4) * scale * both.width + (x - 6) * scale) as usize;
            both.pixels[i * 4..i * 4 + 4].try_into().unwrap()
        };
        assert_eq!(pixel(7, 2), RED);
        assert_eq!(pixel(11, 2), RED);
        assert_eq!(pixel(11, 6), BLUE);
        assert_eq!(pixel(16, 2), BLUE);
        assert_eq!(pixel(7, -2), [0; 4]);
    }
}

#[test]
fn stored_density_does_not_change_the_size_on_screen() {
    let (manifest, images) = pair(2.);
    let mut theme = theme(manifest, &images).unwrap();
    let p = theme.draw(&pose(false, 0.), 1., 1).unwrap();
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
        ("/needle/first", json!(1)),
        ("/needle/knots", json!([])),
        ("/needle/swing", json!(1000)),
        (
            "/needle/double",
            json!({"ew": {"frame": 1, "knot": [0, 0]}, "ns": {"frame": 0, "knot": [0, 0]},
                "nwse": {"frame": 0, "knot": [0, 0]}, "nesw": {"frame": 0, "knot": [0, 0]}}),
        ),
        (
            "/needle/double",
            json!({"ew": {"frame": 0, "knot": [0, 0]}}),
        ),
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
        "version": 2, "fps": 10, "size": 8, "density": 1, "start": "rest", "needle": {"first": 0, "swing": 0, "knots": [[0, 0]]},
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
        assert_eq!(p.sample(epoch + MS * (ms + 100)).pose.frame, first, "{ms}");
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
            assert_eq!(p.sample(now).pose.frame, first + i as usize);
        }
        assert_eq!(p.sample(epoch + MS * (from + 400)).pose.frame, then);
    }
}

#[test]
fn a_nudge_does_not_start_a_run_and_jitter_does_not_turn_it() {
    let (mut p, epoch) = walker();
    p.react(Input::Move(-4., 0.), epoch);
    p.react(Input::Move(-4., 0.), epoch + MS * 1000);
    assert_eq!(p.state(epoch + MS * 1200), "rest");
    travel(&mut p, epoch, 2000, 3000, -2., 0.);
    p.react(Input::Move(20., 0.), epoch + MS * 3000);
    p.react(Input::Move(-8., 0.), epoch + MS * 3010);
    p.react(Input::Move(8., 0.), epoch + MS * 3020);
    assert_eq!(p.state(epoch + MS * 3100), "run");
    p.react(Input::Move(8., 0.), epoch + MS * 3110);
    let turning = p.sample(epoch + MS * 3200).pose;
    assert_eq!((turning.frame, turning.mirror), (16, true));
    let turned = p.sample(epoch + MS * 3400).pose;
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
    let tilt = p.sample(epoch + MS * 1000).pose.tilt;
    assert!((0.3..=0.42).contains(&tilt), "{tilt}");
    travel(&mut p, epoch, 1000, 2000, -4., -4.);
    assert!(p.sample(epoch + MS * 2000).pose.tilt < -0.3);
    assert_eq!(p.sample(epoch + MS * 4000).pose.tilt, 0.);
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
                let s = p.sample(epoch + MS * ms).pose;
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
    assert_eq!(jumped.pose.frame, 22);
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
        assert_eq!(p.sample(shown.deadline - MS).pose, shown.pose);
        assert_ne!(p.sample(shown.deadline).pose, shown.pose);
    }
}

#[test]
fn the_shipped_kitten_answers_every_input() {
    let theme = Theme::builtin().unwrap();
    theme.check().unwrap();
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
    assert!(!p.sample(epoch + MS * 2000).pose.mirror);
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

/// The shipped kitten next to a pointer that has rested long enough for it to sit.
fn resting() -> (Chase, Instant) {
    let theme = Theme::builtin().unwrap();
    let epoch = Instant::now();
    let player = Player::new(theme.graph, epoch);
    let mut chase = Chase::new(player, theme.needle, 1., [500., 500.], epoch)
        .with_outings(theme.line);
    chase.sample(epoch + MS * 2000);
    assert!(!chase.moves());
    (chase, epoch + MS * 2000)
}
fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[test]
fn aiming_does_not_disturb_the_kitten() {
    let (mut chase, epoch) = resting();
    let ball = chase.ball();
    for ms in (0..5000).step_by(8) {
        let a = f64::from(ms) / 70.;
        let to = [500. + 14. * a.sin(), 500. + 9. * (a * 1.7).cos()];
        chase.point(to, epoch + MS * ms);
    }
    assert_eq!(chase.ball(), ball);
    assert_eq!(chase.state(epoch + MS * 5000), "sit");
    // Somebody who aims for this long is there, so the kitten does not fall asleep yet.
    assert_eq!(chase.state(epoch + MS * 14_000), "sit");
    assert!(!chase.moves());
    assert_eq!(chase.state(epoch + MS * 17_000), "sleep");
}

#[test]
fn the_ball_stays_on_its_thread_and_comes_to_rest_beside_the_target() {
    for (x, y, left) in
        [(3000., 0., false), (-3000., 0., true), (0., -2000., true)]
    {
        let (mut chase, epoch) = resting();
        for ms in 0..500 {
            let k = f64::from(ms) / 500.;
            let tip = [500. + x * k, 500. + y * k];
            chase.point(tip, epoch + MS * ms);
            // The longest thread and the way from the point to the ball's place.
            let far = distance(chase.ball(), tip);
            assert!(far < 92. + 108. + 7., "{ms}: {far}");
        }
        assert_eq!(chase.state(epoch + MS * 480), "run");
        let end = chase.sample(epoch + MS * 4000);
        assert_eq!(end.pose.mirror, left);
        assert_eq!(chase.state(epoch + MS * 4000), "sit");
        assert!(!chase.moves());
        // To the lower right, with room for the kitten between needle and ball.
        let [bx, by] = chase.ball();
        let (dx, dy) = (bx - 500. - x, by - 500. - y);
        let place = if left { 38. } else { 92. };
        assert!((dx - place).abs() < 27. && (dy - 56.).abs() < 27.);
    }
}

#[test]
fn a_kitten_that_sets_off_the_other_way_turns_at_once() {
    let (mut chase, epoch) = resting();
    for ms in 0..300 {
        chase.point([500. + f64::from(ms), 500.], epoch + MS * ms);
    }
    assert_eq!(chase.state(epoch + MS * 300), "sit-about");
    let ended = chase.sample(epoch + MS * 600);
    assert!(!ended.pose.mirror);
}

#[test]
fn small_circles_leave_the_kitten_inside() {
    let (mut chase, epoch) = resting();
    let mut inside = 0f64;
    for ms in 0..4000 {
        let a = f64::from(ms) / 1000. * 2. * std::f64::consts::TAU;
        let tip = [500. + 90. * a.cos(), 500. + 90. * a.sin()];
        chase.point(tip, epoch + MS * ms);
        if ms > 2000 {
            let [x, y] = chase.ball();
            inside = inside.max(distance([x, y], [550., 556.]));
        }
    }
    assert!(inside < 80., "{inside}");
}

#[test]
fn the_chase_does_not_depend_on_who_looks_when() {
    let run = |every: u32| {
        let (mut chase, epoch) = resting();
        for ms in 0..3000 {
            if ms % 8 == 0 && ms < 1000 {
                let x = 500. + f64::from(ms);
                chase.point([x, 500.], epoch + MS * ms);
            }
            if ms % every == 0 {
                chase.sample(epoch + MS * ms);
            }
        }
        let pose = chase.sample(epoch + MS * 3000).pose;
        (chase.ball(), chase.yarn([0.; 2], [0.; 2]), pose)
    };
    let reference = run(1);
    for every in [3, 10, 17, 1000] {
        assert_eq!(run(every), reference, "{every}");
    }
}

#[test]
fn the_yarn_reaches_ahead_to_the_needle_but_stays_on_the_ball() {
    let (chase, _) = resting();
    let now = chase.yarn([0.; 2], [0.; 2]);
    let ahead = chase.yarn([30., -10.], [0.; 2]);
    assert!(distance(ahead[0], [now[0][0] + 30., now[0][1] - 10.]) < 1e-9);
    assert_eq!(ahead.last(), Some(&chase.ball()));
    let shift = |i: usize| distance(now[i], ahead[i]);
    assert!((1..now.len()).all(|i| shift(i) < shift(i - 1)));
}

#[test]
fn the_way_ahead_does_not_depend_on_how_motions_arrive() {
    let epoch = Instant::now();
    // Milliseconds between two motions, and how many of them arrive together.
    for (every, bunch) in [(1, 1), (8, 1), (2, 8), (1, 16), (16, 1)] {
        let mut trail = Trail::default();
        for i in 0..200 / every {
            let ms = i * every;
            let heard = epoch + MS * (ms / (every * bunch) * every * bunch);
            trail.add(heard, [f64::from(ms), 7.]);
        }
        let [x, y] = trail.ahead(epoch + MS * 201, MS * 10);
        assert!((x - 10.).abs() < 5. && y == 0., "{every} {bunch}: {x}");
        assert_eq!(trail.ahead(epoch + MS * 300, MS * 10), [0., 0.]);
        // A new motion after a rest says nothing about the speed yet.
        trail.add(epoch + MS * 400, [900., 7.]);
        assert_eq!(trail.ahead(epoch + MS * 400, MS * 10), [0., 0.]);
    }
}

/// The scarf swings back against the motion, then forth when the pointer stops, then hangs still.
#[test]
fn the_scarf_swings_but_the_point_and_the_thread_stay() {
    let mut theme = Theme::builtin().unwrap();
    let (mut chase, epoch) = resting();
    let middle = chase.needle();
    let mut seen = vec![middle];
    for ms in 0..2500 {
        let x = 500. + 1.5 * f64::from(ms.min(300));
        chase.point([x, 500.], epoch + MS * ms);
        let frame = chase.needle();
        if seen.last() != Some(&frame) {
            seen.push(frame);
        }
    }
    let start = seen.iter().position(|f| *f != middle).unwrap();
    assert!(seen[start] < middle, "{seen:?}");
    let (left, right) = (seen.iter().min(), seen.iter().max());
    assert!(*left.unwrap() + 15 < middle && middle + 15 < *right.unwrap());
    assert_eq!(chase.needle(), middle);
    assert!(!chase.moves());

    for swing in [-20., -9., -4., 0., 3., 9., 20.] {
        let frame = theme.needle.look(None, swing).frame;
        let pose = Pose {
            frame,
            ..Pose::default()
        };
        let still = Pose {
            frame: middle,
            ..Pose::default()
        };
        for at in [0.5, 1.5, 3.5, 6.5, 9.5] {
            assert_eq!(
                pixel(&mut theme, 1., 1, &pose, at, at),
                pixel(&mut theme, 1., 1, &still, at, at)
            );
        }
        let [x, y] = theme.needle.look(None, swing).knot;
        assert_eq!(pixel(&mut theme, 1., 2, &pose, x, y)[3], 255, "{swing}");
    }
}

#[test]
fn aiming_hardly_moves_the_scarf() {
    let (mut chase, epoch) = resting();
    let middle = chase.needle() as i32;
    for ms in (0..3000).step_by(8) {
        let x = 500. + 3. * (f64::from(ms) / 120.).sin();
        chase.point([x, 500.], epoch + MS * ms);
        // Four pictures are one pixel at the end of the scarf.
        assert!((chase.needle() as i32 - middle).abs() <= 4, "{ms}");
    }
}

#[test]
fn the_yarn_connects_its_ends_and_stays_thin() {
    let knots = [[10.25, 20.], [30., 60.], [70., 65.], [90.5, 30.75]];
    for (unit, scale) in [(1., 1), (1., 2), (3., 1)] {
        let p = thread::draw(&knots, (0, 1), unit, scale);
        let pixel = |[x, y]: [f64; 2]| -> [u8; 4] {
            let at = |v: f64, edge: i32| {
                ((v - f64::from(edge)) * f64::from(scale)) as i32
            };
            let i = (at(y, p.y) * p.width + at(x, p.x)) as usize * 4;
            p.pixels[i..i + 4].try_into().unwrap()
        };
        for end in [knots[0], knots[3]] {
            let [red, _, _, alpha] = pixel(end);
            assert!(red > 180 && alpha > 200, "{:?}", pixel(end));
        }
        let covered = p.pixels.as_chunks::<4>().0.iter();
        let area = covered.map(|p| f64::from(p[3]) / 255.).sum::<f64>()
            / f64::from(scale * scale);
        // About as long as the polygon and 3.4 wide.
        assert!((250. ..450.).contains(&(area / unit)), "{area}");
    }
}

#[test]
fn every_resize_cursor_has_its_direction_and_no_other_cursor_has_one() {
    for (names, axis) in [
        (
            ["ew-resize", "e-resize", "w-resize", "col-resize"],
            Axis::Ew,
        ),
        (
            ["ns-resize", "n-resize", "s-resize", "row-resize"],
            Axis::Ns,
        ),
    ] {
        for name in names {
            assert_eq!(Axis::of(name), Some(axis), "{name}");
        }
    }
    for (names, axis) in [
        (["nwse-resize", "nw-resize", "se-resize"], Axis::Nwse),
        (["nesw-resize", "ne-resize", "sw-resize"], Axis::Nesw),
    ] {
        for name in names {
            assert_eq!(Axis::of(name), Some(axis), "{name}");
        }
    }
    for name in [
        "default",
        "text",
        "pointer",
        "move",
        "all-resize",
        "all-scroll",
        "custom",
        "hidden",
        "resize",
        "EW-RESIZE",
        "",
    ] {
        assert_eq!(Axis::of(name), None, "{name}");
    }
}

/// The picture of the needle once the chase has got to this time.
fn needle_at(chase: &mut Chase, now: Instant) -> usize {
    chase.sample(now);
    chase.needle()
}

#[test]
fn a_resize_cursor_has_to_last_but_leaving_and_turning_do_not_wait() {
    let (mut chase, t) = resting();
    let scarf = chase.needle();
    assert_eq!(chase.due(), None);

    chase.want(Some(Axis::Ew), t);
    assert_eq!(chase.due(), Some(t + MS * 60));
    assert!(!chase.moves(), "waiting is no movement");
    assert_eq!(needle_at(&mut chase, t + MS * 59), scarf);
    // The same direction again does not start the wait anew.
    chase.want(Some(Axis::Ew), t + MS * 59);
    let ew = needle_at(&mut chase, t + MS * 60);
    assert_ne!(ew, scarf);
    assert_eq!(chase.due(), None);

    chase.want(Some(Axis::Ns), t + MS * 100);
    let ns = chase.needle();
    assert!(ns != ew && ns != scarf);
    chase.want(None, t + MS * 101);
    assert_eq!(chase.needle(), scarf);
    assert_eq!(chase.due(), None);

    // Crossing an edge: gone before the time is up.
    chase.want(Some(Axis::Ew), t + MS * 200);
    chase.want(None, t + MS * 259);
    assert_eq!(chase.due(), None);
    assert_eq!(needle_at(&mut chase, t + MS * 400), scarf);

    // Another direction during the wait has to last as long itself.
    chase.want(Some(Axis::Ew), t + MS * 500);
    chase.want(Some(Axis::Ns), t + MS * 530);
    assert_eq!(needle_at(&mut chase, t + MS * 589), scarf);
    assert_eq!(needle_at(&mut chase, t + MS * 590), ns);
}

#[test]
fn the_wait_does_not_depend_on_who_looks_when() {
    let run = |every: u32| {
        let (mut chase, t) = resting();
        chase.want(Some(Axis::Nesw), t);
        for ms in (every..200).step_by(every as usize) {
            chase.sample(t + MS * ms);
        }
        chase.sample(t + MS * 200);
        (chase.needle(), chase.yarn([0.; 2], [0.; 2]))
    };
    let reference = run(1);
    for every in [3, 59, 61, 1000] {
        assert_eq!(run(every), reference, "{every}");
    }
}

/// The winding of the artwork, turned by hand: the lower end of the last turn at (7.6, 3.2), its
/// upper end at (6.4, -2.6) for the upright needle and the lower end of the first turn at
/// (-8.6, 2.8) for the rising one.
#[test]
fn the_strips_of_a_long_thread_make_one_picture() {
    let flat = [[10.3, 20.], [200., 90.5], [420.7, 110.], [700., 60.2]];
    let steep = flat.map(|[x, y]| [y, -x]);
    let loose = [[5., 5.], [5., 30.], [20., 45.], [5., 60.]];
    let short = [[5., 5.], [5.5, 5.], [6., 5.]];
    let curves: [&[[f64; 2]]; 4] = [&flat, &steep, &loose, &short];
    for knots in curves {
        for scale in [1, 2] {
            let whole = thread::draw(knots, (0, 1), 1., scale);
            let mut pixels = vec![0u8; whole.pixels.len()];
            for strip in 0..6 {
                let p = thread::draw(knots, (strip, 6), 1., scale);
                assert!(p.width > 0 && p.height > 0);
                let (x, y) = ((p.x - whole.x) * scale, (p.y - whole.y) * scale);
                for (i, pixel) in p.pixels.chunks(4).enumerate() {
                    let i = i as i32;
                    let (x, y) = (x + i % p.width, y + i / p.width);
                    if x < whole.width && y < whole.height {
                        let at = ((y * whole.width + x) * 4) as usize;
                        pixels[at..at + 4].copy_from_slice(pixel);
                    }
                }
            }
            // The place of a strip rounds differently.
            let mut pairs = pixels.iter().zip(&whole.pixels);
            let near = pairs.all(|(a, b)| a.abs_diff(*b) <= 1);
            assert!(near, "{knots:?} at {scale}");
        }
    }
}

#[test]
fn the_thread_starts_at_the_winding_in_every_direction() {
    let mut theme = Theme::builtin().unwrap();
    for (axis, [x, y]) in [
        (Axis::Ew, [8.3, 3.3]),
        (Axis::Ns, [3.3, 6.1]),
        (Axis::Nwse, [3.54, 8.2]),
        (Axis::Nesw, [-1.98, 6.65]),
    ] {
        let (mut chase, t) = resting();
        chase.want(Some(axis), t);
        for ms in [60, 61, 2000] {
            let frame = needle_at(&mut chase, t + MS * ms);
            let [from, ..] = chase.yarn([0.; 2], [0.; 2]);
            let off = distance(from, [500. + x, 500. + y]);
            assert!(off < 0.01, "{axis:?} at {ms}: {from:?}");
            let pose = Pose {
                frame,
                ..Pose::default()
            };
            let [red, green, _, alpha] = pixel(&mut theme, 1., 4, &pose, x, y);
            assert!(
                alpha == 255 && red > 190 && green < 135,
                "{axis:?}: {red} {green} {alpha}"
            );
        }
        assert!(!chase.moves());
    }
}

#[test]
fn each_double_needle_lies_along_its_direction_around_the_pointer() {
    let mut theme = Theme::builtin().unwrap();
    let half = std::f64::consts::FRAC_1_SQRT_2;
    for (axis, [x, y]) in [
        (Axis::Ew, [1., 0.]),
        (Axis::Ns, [0., 1.]),
        (Axis::Nwse, [half, half]),
        (Axis::Nesw, [half, -half]),
    ] {
        let pose = Pose {
            frame: theme.needle.look(Some(axis), 0.).frame,
            ..Pose::default()
        };
        let mut alpha = |x, y| pixel(&mut theme, 1., 4, &pose, x, y)[3];
        for far in [-18., 0., 18.] {
            assert_eq!(alpha(far * x, far * y), 255, "{axis:?} along {far}");
        }
        // Across, well beside the shaft and the winding.
        for far in [-16., 16.] {
            assert!(alpha(-far * y, far * x) < 40, "{axis:?} across {far}");
        }
    }
}

#[test]
fn a_theme_without_a_double_needle_keeps_its_own() {
    let (manifest, images) = pair(1.);
    let theme = theme(manifest, &images).unwrap();
    let epoch = Instant::now();
    let player = Player::new(theme.graph.clone(), epoch);
    let mut chase = Chase::new(player, theme.needle, 1., [50., 50.], epoch);
    chase.sample(epoch + MS * 3000);
    let thread = chase.yarn([0.; 2], [0.; 2]);
    chase.want(Some(Axis::Ew), epoch + MS * 3000);
    assert_eq!(chase.due(), None);
    assert!(!chase.moves());
    assert_eq!(needle_at(&mut chase, epoch + MS * 4000), 0);
    assert_eq!(chase.yarn([0.; 2], [0.; 2]), thread);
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
    next_message(niri).0
}
fn next_message(niri: &mut BufReader<UnixStream>) -> (Value, Vec<u8>) {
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
    (header, payload)
}
/// Take over, and let the kitten end.
fn goodbye(
    mut niri: BufReader<UnixStream>,
    kitten: std::thread::JoinHandle<std::result::Result<End, String>>,
) {
    writeln!(niri.get_mut(), "{}", json!({"bye": {"reason": "replaced"}}))
        .unwrap();
    // Whatever is still on its way.
    while niri.fill_buf().is_ok_and(|b| !b.is_empty()) {
        next_header(&mut niri);
    }
    assert!(matches!(kitten.join().unwrap(), Ok(End::Replaced)));
}
/// The next picture of the needle, whatever comes before it.
fn next_needle(niri: &mut BufReader<UnixStream>) -> (Value, Vec<u8>) {
    loop {
        let (mut header, pixels) = next_message(niri);
        if header["image"]["layer"] == 1 {
            return (header["image"].take(), pixels);
        }
    }
}

#[test]
fn a_resize_cursor_swaps_the_needle_and_the_ordinary_one_brings_it_back() {
    let (mut niri, kitten) = kitten();
    let look = |niri: &mut BufReader<UnixStream>, shape: &str| {
        let look = json!({"look": {"visible": true, "shape": shape}});
        writeln!(niri.get_mut(), "{look}").unwrap();
    };
    look(&mut niri, "default");
    writeln!(
        niri.get_mut(),
        "{}",
        json!({"motion": {"x": 500, "y": 300}})
    )
    .unwrap();
    let ordinary = next_needle(&mut niri);
    look(&mut niri, "ew-resize");
    let (image, pixels) = next_needle(&mut niri);
    assert_eq!(image["anchor"], "pointer");
    // Lying flat with its middle at the pointer.
    let side = |name: &str| image[name].as_i64().unwrap();
    assert!(side("width") > 2 * side("height"), "{image}");
    assert!((2 * side("x") + side("width")).abs() <= 1, "{image}");
    assert_ne!(pixels, ordinary.1);
    look(&mut niri, "default");
    assert_eq!(next_needle(&mut niri), ordinary);
    goodbye(niri, kitten);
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
    let point = |niri: &mut BufReader<UnixStream>, t: u64, x: u64| {
        let motion = json!({"t": t, "x": x, "y": 300, "dx": 9, "dy": 0});
        say(niri, json!({"motion": motion}));
    };
    point(&mut niri, 0, 500);
    // The first picture of each layer.
    let layers = [0, 1].map(|layer| {
        let image = next_header(&mut niri)["image"].take();
        assert_eq!(
            (&image["layer"], &image["scale"]),
            (&layer.into(), &2.into())
        );
        image
    });
    assert_eq!(layers[0]["anchor"], "screen");
    let height = layers[0]["height"].as_i64().unwrap() / 2;
    assert!((56..=90).contains(&height), "{height}");
    // The point of the needle sits at the hotspot, apart from its border and shadow.
    assert_eq!(layers[1]["anchor"], "pointer");
    for side in ["x", "y"] {
        let edge = layers[1][side].as_i64().unwrap();
        assert!((-7..=-1).contains(&edge), "{edge}");
    }
    for i in 0..60 {
        point(&mut niri, i * 10_000, 500 + i * 9);
        std::thread::sleep(MS * 10);
    }
    // While it runs, every round of pictures ends with a request for the next refresh.
    let mut round = vec![];
    let mut widest = 0;
    for _ in 0..40 {
        let header = next_header(&mut niri);
        if header.get("frame").is_some() {
            assert!(round.is_sorted(), "{round:?}");
            round.clear();
            continue;
        }
        round.push(header["image"]["layer"].as_u64().unwrap());
        widest = widest.max(header["image"]["width"].as_i64().unwrap() / 2);
    }
    assert!(widest > 90, "{widest}");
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
    let motion = json!({"motion": {"x": 9, "y": 9}});
    writeln!(
        niri.get_mut(),
        "{}\n{look}\n{motion}",
        json!({"output": {"scale": 8}})
    )
    .unwrap();
    let mut header = String::new();
    niri.read_line(&mut header).unwrap();
    // The rest does not fit into the socket, so the kitten is still writing.
    let header: Value = serde_json::from_str(&header).unwrap();
    assert!(header["bytes"].as_u64().unwrap() > 300_000, "{header}");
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
