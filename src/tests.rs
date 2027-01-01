// SPDX-License-Identifier: GPL-3.0-or-later
use std::borrow::Cow;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::*;
use crate::chase::Chase;
use crate::fade::Fade;
use crate::graph::{Manifest, When};
use crate::playback::{Input, Player};
use crate::theme::{Picture, Pose};
use crate::trail::Trail;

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
    let mut chase = Chase::new(player, theme.needle, 1., [500., 500.], epoch);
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
        (chase.ball(), chase.yarn([0., 0.]), pose)
    };
    let reference = run(1);
    for every in [3, 10, 17, 1000] {
        assert_eq!(run(every), reference, "{every}");
    }
}

#[test]
fn the_yarn_reaches_ahead_to_the_needle_but_stays_on_the_ball() {
    let (chase, _) = resting();
    let now = chase.yarn([0., 0.]);
    let ahead = chase.yarn([30., -10.]);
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
        let frame = theme.needle.frame(swing);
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
        let [x, y] = theme.needle.knot(swing);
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
        let p = thread::draw(&knots, unit, scale);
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

/// A kitten at work, and the end of the connection where niri would be.
fn kitten() -> (
    BufReader<UnixStream>,
    std::thread::JoinHandle<std::result::Result<End, String>>,
) {
    kitten_with(Theme::builtin().unwrap())
}

fn kitten_with(
    theme: Theme,
) -> (
    BufReader<UnixStream>,
    std::thread::JoinHandle<std::result::Result<End, String>>,
) {
    let (ours, theirs) = UnixStream::pair().unwrap();
    ours.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let companion = Companion::new(theirs, theme);
    let kitten =
        std::thread::spawn(move || companion.run().map_err(|e| e.to_string()));
    (BufReader::new(ours), kitten)
}

fn say(niri: &mut BufReader<UnixStream>, message: Value) {
    writeln!(niri.get_mut(), "{message}").unwrap();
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

#[test]
fn the_kitten_talks_to_niri() {
    let (mut niri, kitten) = kitten();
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

/// The layer and the highest alpha of the next picture.
fn next_alpha(niri: &mut BufReader<UnixStream>) -> (u64, u8) {
    loop {
        let (header, pixels) = next_message(niri);
        if let Some(layer) = header["image"]["layer"].as_u64() {
            let alpha = pixels.as_chunks::<4>().0.iter().map(|p| p[3]).max();
            return (layer, alpha.unwrap());
        }
    }
}

/// The highest alpha of the next picture of the scene. The needle is never faint.
fn scene_alpha(niri: &mut BufReader<UnixStream>) -> u8 {
    loop {
        match next_alpha(niri) {
            (0, alpha) => return alpha,
            (_, alpha) => assert_eq!(alpha, 255, "the needle"),
        }
    }
}

/// 0.3 of 255 is 76.5.
fn faint(alpha: u8) -> bool {
    (76..=77).contains(&alpha)
}

/// Read until the scene looks like this. Returns what it looked like on the way.
fn scenes_until(
    niri: &mut BufReader<UnixStream>,
    done: fn(u8) -> bool,
) -> Vec<u8> {
    let mut seen = vec![];
    while seen.len() < 300 {
        let alpha = scene_alpha(niri);
        if done(alpha) {
            return seen;
        }
        seen.push(alpha);
    }
    panic!("{seen:?}");
}

#[test]
fn typing_makes_the_scene_faint_until_the_mouse_is_used() {
    let (mut niri, kitten) = kitten();
    let point = |niri: &mut BufReader<UnixStream>, x: u64| {
        say(niri, json!({"motion": {"x": x, "y": 300}}));
    };
    let type_three = |niri: &mut BufReader<UnixStream>| {
        for _ in 0..3 {
            say(niri, json!({"typing": {}}));
        }
    };
    say(&mut niri, json!({"look": {"visible": true}}));
    point(&mut niri, 500);
    assert_eq!(scene_alpha(&mut niri), 255);

    type_three(&mut niri);
    let way = scenes_until(&mut niri, faint);
    assert!(way.is_sorted_by(|a, b| a >= b), "{way:?}");
    let between = way.iter().filter(|a| (78..255).contains(*a)).count();
    assert!(between >= 3, "{way:?}");

    // Both layers are drawn again for another scale. The needle stays as it was.
    say(&mut niri, json!({"output": {"scale": 2}}));
    let needle = loop {
        match next_alpha(&mut niri) {
            (0, alpha) => assert!(faint(alpha), "{alpha}"),
            (_, alpha) => break alpha,
        }
    };
    assert_eq!(needle, 255);

    // A bumped desk, the end of a scroll and a released button are no use of the mouse.
    point(&mut niri, 502);
    say(&mut niri, json!({"scroll": {"x": 0, "y": 0}}));
    say(&mut niri, json!({"button": {"down": false}}));
    // More pictures than can wait in the socket.
    for _ in 0..30 {
        let alpha = scene_alpha(&mut niri);
        assert!(faint(alpha), "{alpha}");
    }

    for mouse in [
        json!({"motion": {"x": 506, "y": 300}}),
        json!({"scroll": {"x": 0, "y": 15}}),
        json!({"button": {"down": true}}),
    ] {
        type_three(&mut niri);
        scenes_until(&mut niri, faint);
        say(&mut niri, mouse);
        scenes_until(&mut niri, |alpha| alpha == 255);
    }
    say(&mut niri, json!({"bye": {"reason": "replaced"}}));
    // The rest of a picture may still be on its way.
    drop(niri);
    assert!(matches!(kitten.join().unwrap(), Ok(End::Replaced)));
}

/// Read until the scene looks like this and count the requests for a refresh on the way.
fn frames_until(
    niri: &mut BufReader<UnixStream>,
    done: fn(u8) -> bool,
) -> usize {
    let mut frames = 0;
    for _ in 0..600 {
        let (header, pixels) = next_message(niri);
        if header.get("frame").is_some() {
            frames += 1;
        } else if header["image"]["layer"] == 0
            && done(pixels.iter().skip(3).step_by(4).copied().max().unwrap())
        {
            return frames;
        }
    }
    panic!("no such scene, {frames} requests");
}

/// Read everything until nothing arrives for a while. Returns the number of messages.
fn until_silent(niri: &mut BufReader<UnixStream>) -> usize {
    niri.get_ref().set_read_timeout(Some(MS * 300)).unwrap();
    let mut messages = 0;
    while !niri.buffer().is_empty() || niri.fill_buf().is_ok() {
        next_header(niri);
        messages += 1;
        assert!(messages < 600, "it does not stop");
    }
    messages
}

/// With artwork that never changes its pose, only the fade itself makes the kitten draw.
#[test]
fn a_fade_draws_in_step_with_the_screen_and_then_rests() {
    let (manifest, images) = pair(1.);
    let (mut niri, kitten) = kitten_with(theme(manifest, &images).unwrap());
    let look = json!({"look": {"visible": true}});
    let motion = json!({"motion": {"x": 500, "y": 300}});
    writeln!(niri.get_mut(), "{look}\n{motion}").unwrap();
    until_silent(&mut niri);
    for _ in 0..3 {
        say(&mut niri, json!({"typing": {}}));
    }
    // A fifth of a second at 60 Hz.
    let during = frames_until(&mut niri, faint);
    assert!(during >= 6, "{during}");
    // At most the request of the last round, and of one more to see that it is over.
    let after = until_silent(&mut niri);
    assert!(after <= 2, "{after}");
    drop(niri);
    assert!(kitten.join().unwrap().is_ok());
}

/// Press a key at each of these times.
fn keys(fade: &mut Fade, epoch: Instant, at: &[u32]) {
    for ms in at {
        fade.key(epoch + MS * *ms);
    }
}

#[test]
fn three_keys_in_a_row_are_typing() {
    for (at, typing) in [
        (&[0, 100][..], false),
        (&[0, 100, 200], true),
        (&[0, 1000, 2000], true),
        (&[0, 1001, 1100], false),
        (&[0, 100, 1101], false),
        (&[0, 1001, 1100, 1200], true),
    ] {
        let (mut fade, epoch) = (Fade::default(), Instant::now());
        keys(&mut fade, epoch, at);
        let alpha = fade.alpha(epoch + MS * 5000);
        assert_eq!(faint(alpha), typing, "{at:?}: {alpha}");
        assert!(typing || alpha == 255, "{at:?}: {alpha}");
    }
}

/// Somebody typed at the start of the clock that comes with it.
fn typed() -> (Fade, Instant, impl Fn(u32) -> Instant) {
    let (mut fade, epoch) = (Fade::default(), Instant::now());
    keys(&mut fade, epoch, &[0, 0, 0]);
    (fade, epoch, move |ms| epoch + MS * ms)
}

#[test]
fn fading_takes_a_fifth_of_a_second_and_returning_less() {
    let (mut fade, epoch, at) = typed();
    // Halfway from 1 to 0.3 is 0.65, which is 166 of 255. Further keys do not start over.
    keys(&mut fade, epoch, &[50, 100]);
    assert_eq!((fade.alpha(at(0)), fade.alpha(at(100))), (255, 166));
    assert!(fade.runs(at(199)));
    assert!(faint(fade.alpha(at(201))) && !fade.runs(at(201)));
    // No timeout.
    assert!(faint(fade.alpha(at(3_600_000))));
    fade.mouse(at(5000));
    assert!(faint(fade.alpha(at(5000))));
    assert_eq!(fade.alpha(at(5060)), 166);
    assert!(fade.runs(at(5119)));
    assert_eq!(fade.alpha(at(5121)), 255);
    assert!(!fade.runs(at(5121)));
}

#[test]
fn a_fade_turns_back_from_where_it_is() {
    let (mut fade, epoch, at) = typed();
    fade.mouse(at(100));
    // From 0.65 at 0.7 in 120 ms: 0.825 after 30 ms.
    assert_eq!(fade.alpha(at(100)), 166);
    assert_eq!(fade.alpha(at(130)), 210);
    // The mouse ended the typing, so it takes three keys again.
    keys(&mut fade, epoch, &[130, 130]);
    assert_eq!(fade.alpha(at(145)), 255 - 22);
    keys(&mut fade, epoch, &[145]);
    // From 0.9125 at 0.7 in 200 ms: 0.5625 after 100 ms.
    assert_eq!(fade.alpha(at(145)), 233);
    assert_eq!(fade.alpha(at(245)), 143);
}

#[test]
fn only_more_than_a_bump_of_the_pointer_ends_typing() {
    let epoch = Instant::now();
    let at = |ms: u32| epoch + MS * ms;
    // Places after typing at (100, 100), and whether the last one is still a bump.
    for (places, bump) in [
        (&[[103., 100.]][..], true),
        (&[[102., 102.]], true),
        (&[[102., 100.], [98., 100.], [100., 103.]], true),
        (&[[103.1, 100.]], false),
        (&[[102., 100.], [104., 100.]], false),
        (&[[97.5, 98.]], false),
    ] {
        let mut fade = Fade::default();
        fade.point([100., 100.], epoch);
        keys(&mut fade, epoch, &[0, 0, 0]);
        for place in places {
            fade.point(*place, at(1000));
        }
        assert_eq!(faint(fade.alpha(at(2000))), bump, "{places:?}");
    }
    // Measured from where the pointer was at the last key press.
    let mut fade = Fade::default();
    fade.point([100., 100.], epoch);
    keys(&mut fade, epoch, &[0, 0, 0]);
    fade.point([102., 100.], at(500));
    keys(&mut fade, epoch, &[600]);
    fade.point([104., 100.], at(700));
    assert!(faint(fade.alpha(at(1000))));
    // Moving the mouse between two presses ends the row.
    let mut fade = Fade::default();
    fade.point([100., 100.], epoch);
    keys(&mut fade, epoch, &[0, 0]);
    fade.point([110., 100.], at(100));
    keys(&mut fade, epoch, &[200]);
    assert_eq!(fade.alpha(at(1000)), 255);
}

#[test]
fn a_faded_picture_stays_premultiplied() {
    let picture = || Picture {
        width: 2,
        height: 1,
        x: -3,
        y: 4,
        pixels: vec![255, 100, 0, 255, 128, 64, 0, 128],
    };
    assert_eq!(picture().faded(255).pixels, picture().pixels);
    let faded = picture().faded(77);
    assert_eq!(faded.pixels, [77, 30, 0, 77, 39, 19, 0, 39]);
    assert_eq!((faded.width, faded.x, faded.y), (2, -3, 4));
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
