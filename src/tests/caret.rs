// SPDX-License-Identifier: GPL-3.0-or-later
//! The kitten lies on the line that is being written.
use super::*;
use crate::perch::{Area, Lying, Spot};
use crate::writing::Writing;

fn area(x: f64, y: f64, width: f64, height: f64) -> Area {
    Area {
        x,
        y,
        width,
        height,
    }
}
/// A caret of 8 by 20 pixels.
fn caret(x: f64, y: f64) -> Area {
    area(x, y, 8., 20.)
}
const SCREEN: Area = Area {
    x: 0.,
    y: 0.,
    width: 1000.,
    height: 1000.,
};
fn spot(x: f64, y: f64, rests: bool) -> Spot {
    Spot {
        caret: caret(x, y),
        rests,
        screen: Some(SCREEN),
    }
}
/// Round numbers instead of those of the shipped artwork.
fn lying() -> Lying {
    let lie = json!({"tail": -60, "ears": -30, "edge": 5, "caret": 40, "cheek": 15, "face": 55});
    serde_json::from_value(lie).unwrap()
}
fn first(spot: &Spot, unit: f64) -> Option<[f64; 2]> {
    lying().perch(None, spot, unit)
}

#[test]
fn it_lies_left_of_the_caret_with_its_belly_on_the_line() {
    // The right side of the caret is at 408, the line begins at 300.
    assert_eq!(first(&spot(400., 300., true), 1.), Some([368., 295.]));
    assert_eq!(first(&spot(400., 300., true), 2.), Some([328., 290.]));
    // Some applications report the whole word. Its height stands for the width.
    let word = Spot {
        caret: area(400., 300., 200., 20.),
        ..spot(0., 0., true)
    };
    assert_eq!(first(&word, 1.), Some([380., 295.]));
}

#[test]
fn near_the_left_edge_it_lies_whole_and_the_text_comes_to_it() {
    // The tail is 60 from the middle.
    assert_eq!(first(&spot(10., 300., false), 1.), Some([60., 295.]));
    let right = Spot {
        caret: caret(1010., 300.),
        rests: false,
        screen: Some(area(1000., 0., 500., 1000.)),
    };
    assert_eq!(first(&right, 1.), Some([1060., 295.]));
    let unknown = Spot {
        screen: None,
        ..spot(10., 300., true)
    };
    assert_eq!(first(&unknown, 1.), Some([-22., 295.]));
}

#[test]
fn low_on_the_screen_it_leaves_the_way_up_to_the_candidates() {
    // The line ends 290 above the edge of the screen, then 289.
    assert_eq!(first(&spot(400., 690., true), 1.), Some([368., 685.]));
    // Its right end is 55 from its middle and 6 from the caret.
    assert_eq!(first(&spot(400., 691., true), 1.), Some([339., 686.]));
    assert_eq!(first(&spot(60., 900., true), 1.), Some([-1., 895.]));
    // At the left edge its back is out of sight, but not its face, which begins 15 from its middle.
    assert_eq!(first(&spot(40., 900., true), 1.), Some([-15., 895.]));
}

#[test]
fn low_and_near_the_right_edge_it_waits_where_the_candidates_cannot_reach() {
    // 540 wide, they may begin at 460.
    for x in [460., 461., 700., 990.] {
        let place = first(&spot(x, 900., true), 1.);
        assert_eq!(place, Some([399., 895.]), "{x}");
    }
    // Higher up they open below the line, and it stays at the caret.
    assert_eq!(first(&spot(990., 300., true), 1.), Some([958., 295.]));
}

#[test]
fn without_room_for_its_ears_it_does_not_come() {
    assert_eq!(first(&spot(400., 34., true), 1.), None);
    assert!(first(&spot(400., 35., true), 1.).is_some());
}

#[test]
fn it_stays_while_the_caret_is_near() {
    let old = [368., 295.];
    let at =
        |x, y, rests| lying().perch(Some(old), &spot(x, y, rests), 1.).unwrap();
    for x in [376., 400., 464.] {
        assert_eq!(at(x, 300., false), old, "{x}");
    }
    assert_eq!(at(465., 300., false), [433., 295.]);
    assert_eq!(at(375., 300., false), [343., 295.]);
    assert_eq!(at(400., 320., false), [368., 315.]);
    // A caret at rest brings it closer.
    assert_eq!(at(404., 304., true), old);
    assert_eq!(at(405., 300., true), [373., 295.]);
}

/// So many keys, this many milliseconds apart. Returns the time of the last.
fn type_keys(w: &mut Writing, from: Instant, keys: u32, every: u32) -> Instant {
    for i in 0..keys {
        w.key(from + MS * (i * every));
    }
    from + MS * ((keys - 1) * every)
}
/// Somebody who has typed six keys at a caret that has stood for a second.
fn writer() -> (Writing, Instant) {
    let (mut w, t) = (Writing::default(), Instant::now());
    w.caret(Some(caret(400., 300.)), t);
    let t = type_keys(&mut w, t + MS * 1000, 6, 100);
    assert_eq!(w.now(t), Some((caret(400., 300.), true)));
    (w, t)
}

#[test]
fn six_keys_in_three_seconds_are_writing() {
    for (keys, every, writes) in [
        (5, 100, false),
        (6, 600, true),
        (6, 601, false),
        (9, 601, false),
    ] {
        let (mut w, t) = (Writing::default(), Instant::now());
        w.caret(Some(caret(400., 300.)), t);
        let t = type_keys(&mut w, t + MS * 1000, keys, every);
        assert_eq!(w.now(t).is_some(), writes, "{keys} every {every}");
    }
    // Nobody knows where without a caret, which an older niri never sends.
    let mut w = Writing::default();
    let t = type_keys(&mut w, Instant::now(), 50, 100);
    assert_eq!((w.now(t), w.due(t)), (None, None));
    // The first one of a session arrives only after a few letters.
    w.caret(Some(caret(400., 300.)), t);
    assert_eq!(w.now(t + MS * 79), None);
    assert_eq!(w.due(t + MS * 79), Some(t + MS * 80));
    assert!(w.now(t + MS * 80).is_some());
}

#[test]
fn keys_that_go_from_line_to_line_are_not_writing() {
    let (mut w, t) = (Writing::default(), Instant::now());
    for i in 0..20u32 {
        let t = t + MS * (i * 150);
        w.key(t);
        w.caret(Some(caret(400., 300. + 20. * f64::from(i))), t + MS * 5);
        assert_eq!(w.now(t + MS * 149), None, "{i}");
    }
}

#[test]
fn a_caret_that_flickers_past_was_never_there() {
    let (mut w, t) = writer();
    w.caret(Some(caret(10., 900.)), t);
    assert_eq!(w.now(t + MS * 79).unwrap().0, caret(400., 300.));
    w.caret(Some(caret(408., 300.)), t + MS * 79);
    assert_eq!(w.now(t + MS * 158).unwrap().0, caret(400., 300.));
    assert_eq!(w.now(t + MS * 159), Some((caret(408., 300.), false)));
    // It rests after 800 ms.
    assert_eq!(w.due(t + MS * 159), Some(t + MS * 879));
    assert!(!w.now(t + MS * 878).unwrap().1 && w.now(t + MS * 879).unwrap().1);
}

#[test]
fn writing_ends_with_the_caret_the_mouse_or_a_long_pause() {
    let (mut w, t) = writer();
    assert!(w.now(t + MS * 29_999).is_some());
    assert_eq!(w.due(t + MS * 29_999), Some(t + MS * 30_000));
    assert_eq!(w.now(t + MS * 30_000), None);
    assert_eq!(w.due(t + MS * 30_000), None);

    let (mut w, t) = writer();
    w.caret(None, t);
    assert_eq!(w.now(t), None);
    // A new window soon after takes over without new keys.
    w.caret(Some(caret(10., 50.)), t + MS * 200);
    assert!(w.now(t + MS * 280).is_some());

    let (mut w, t) = writer();
    w.mouse();
    assert_eq!(w.now(t), None);
    type_keys(&mut w, t + MS * 100, 5, 100);
    assert_eq!(w.now(t + MS * 500), None);
}

#[test]
fn a_tremble_of_the_pointer_does_not_end_writing() {
    let (mut w, t) = writer();
    w.pointer([500., 500.], t);
    w.pointer([512., 500.], t + MS * 10);
    assert!(w.now(t + MS * 10).is_some());
    // After a second at rest it counts anew.
    w.pointer([500., 500.], t + MS * 1010);
    w.pointer([524., 500.], t + MS * 1020);
    assert!(w.now(t + MS * 1020).is_some());
    w.pointer([525., 500.], t + MS * 1030);
    assert_eq!(w.now(t + MS * 1030), None);
}

/// The middle of the kitten, which is 32 from the ball while they are together.
fn middle(chase: &mut Chase, now: Instant) -> [f64; 2] {
    let sample = chase.sample(now);
    if sample.apart {
        return chase.outing(now).0;
    }
    let [x, y] = chase.ball();
    let side = if sample.pose.mirror { 32. } else { -32. };
    let (sin, cos) = sample.pose.tilt.sin_cos();
    [x + side * cos, y - 32. * sin]
}
/// Every state it goes through, and the longest way it makes in 4 ms while it leaves its ball, is
/// away or comes back.
fn watch(chase: &mut Chase, from: Instant, ms: u32) -> (Vec<String>, f64) {
    let (mut states, mut longest) = (vec![chase.state(from)], 0f64);
    let mut before = (middle(chase, from), chase.sample(from).apart);
    for ms in (4..=ms).step_by(4) {
        let now = from + MS * ms;
        let state = chase.state(now);
        if states.last() != Some(&state) {
            states.push(state);
        }
        let at = (middle(chase, now), chase.sample(now).apart);
        if before.1 || at.1 {
            longest = longest.max(distance(before.0, at.0));
        }
        before = at;
    }
    (states, longest)
}
/// Where the shipped kitten belongs beside a caret: the right side of the caret is 33.6 from its
/// middle, the line 8 below.
fn beside(x: f64, y: f64) -> [f64; 2] {
    [x + 8. - 33.6, y - 8.]
}

#[test]
fn it_runs_to_the_caret_and_lies_down() {
    for (x, y, way) in [
        (900., 600., "sit-dash-about"),
        (200., 600., "sit-dash"),
        // Almost straight above it, where it has to face right.
        (560., 300., "sit-dash-about"),
    ] {
        let (mut chase, t) = resting();
        let ball = chase.ball();
        chase.call(Some(&spot(x, y, true)), t);
        let (states, longest) = watch(&mut chase, t, 2000);
        assert_eq!(states[..3], ["sit", way, "dash"], "{x} {y}");
        assert!(states[3].starts_with("dash-lie"), "{states:?}");
        assert_eq!(states[4..], ["lie"]);
        assert!(longest < 8., "{longest}");
        let (at, goal) = (middle(&mut chase, t + MS * 2000), beside(x, y));
        assert!(distance(at, goal) < 0.01, "{at:?} {goal:?}");
        assert!(!chase.sample(t + MS * 2000).pose.mirror);
        assert!(!chase.moves());
        assert_eq!(chase.ball(), ball);
    }
}

#[test]
fn it_reaches_another_screen_in_less_than_two_seconds() {
    let (mut chase, t) = resting();
    let far = Spot {
        screen: None,
        ..spot(4300., 900., true)
    };
    chase.call(Some(&far), t);
    watch(&mut chase, t, 2000);
    assert!(
        distance(middle(&mut chase, t + MS * 2000), beside(4300., 900.)) < 2.
    );
}

/// A kitten that has lain beside this caret for a while.
fn settled(x: f64, y: f64) -> (Chase, Instant) {
    let (mut chase, t) = resting();
    chase.call(Some(&spot(x, y, true)), t);
    assert_eq!(chase.state(t + MS * 2500), "lie");
    (chase, t + MS * 2500)
}

#[test]
fn letters_do_not_disturb_it_and_one_shuffle_catches_up() {
    let (mut chase, t) = settled(300., 600.);
    let start = middle(&mut chase, t);
    for i in 1..=8u32 {
        let now = t + MS * (i * 150);
        chase.call(Some(&spot(300. + 8. * f64::from(i), 600., false)), now);
        let (states, _) = watch(&mut chase, now, 148);
        assert_eq!(middle(&mut chase, now + MS * 148), start, "{i}");
        assert!(states.iter().all(|s| !s.contains("shuffle")), "{states:?}");
    }
    // The ninth letter is 72 ahead.
    let now = t + MS * 1350;
    chase.call(Some(&spot(372., 600., false)), now);
    let (states, _) = watch(&mut chase, now, 700);
    assert_eq!(states, ["lie", "lie-shuffle", "lie"]);
    let at = middle(&mut chase, now + MS * 700);
    assert!(distance(at, beside(372., 600.)) < 0.01);
    assert!(!chase.moves());
}

#[test]
fn a_new_line_takes_one_way() {
    let (mut chase, t) = settled(700., 580.);
    chase.call(Some(&spot(100., 600., true)), t);
    let (states, longest) = watch(&mut chase, t, 2000);
    let ways = states.iter().filter(|s| *s == "dash").count();
    assert_eq!(ways, 1, "{states:?}");
    assert!(longest < 12., "{longest}");
    assert!(
        distance(middle(&mut chase, t + MS * 2000), beside(100., 600.)) < 0.01
    );
}

#[test]
fn a_lost_caret_sends_it_back_to_the_ball() {
    for x in [100., 900.] {
        let (mut chase, t) = settled(x, 700.);
        let ball = chase.ball();
        chase.call(None, t);
        let (states, longest) = watch(&mut chase, t, 2000);
        assert!(states[1].starts_with("lie-dash"), "{states:?}");
        assert_eq!(states.last().unwrap(), "sit");
        assert!(longest < 9., "{longest}");
        assert!(!chase.sample(t + MS * 2000).apart && !chase.moves());
        assert_eq!(chase.ball(), ball);
    }
}

#[test]
fn it_catches_up_with_a_ball_that_rolls_away() {
    let (mut chase, t) = settled(900., 300.);
    let mut longest = 0f64;
    for ms in 0..3000u32 {
        let now = t + MS * ms;
        if ms == 20 {
            chase.call(None, now);
        }
        let a = f64::from(ms) / 1000. * std::f64::consts::PI;
        chase.point([500. + 200. * a.sin(), 700. - 200. * a.cos()], now);
        if ms % 4 == 0 {
            longest = longest.max(watch(&mut chase, now, 4).1);
        }
    }
    // It runs up to 10 in 4 ms, and as much is left when it gets to the ball.
    assert!(longest < 15., "{longest}");
    let now = t + MS * 3000;
    assert!(!chase.sample(now).apart, "{}", chase.state(now));
    let (states, _) = watch(&mut chase, now, 2000);
    assert_eq!(states.last().unwrap(), "sit");
}

#[test]
fn an_outing_does_not_depend_on_who_looks_when() {
    let run = |every: u32| {
        let (mut chase, t) = resting();
        for ms in 0..6000 {
            let now = t + MS * ms;
            match ms {
                0 => chase.call(Some(&spot(800., 700., false)), now),
                2000 => chase.call(Some(&spot(880., 700., false)), now),
                3000 => chase.call(Some(&spot(100., 720., true)), now),
                4500 => chase.call(None, now),
                _ => (),
            }
            if ms % every == 0 {
                chase.sample(now);
            }
        }
        let now = t + MS * 6000;
        (
            middle(&mut chase, now),
            chase.sample(now).pose,
            chase.ball(),
        )
    };
    let reference = run(1);
    for every in [3, 10, 17, 1000] {
        assert_eq!(run(every), reference, "{every}");
    }
}

#[test]
fn nobody_sees_the_way_home_while_the_pointer_is_hidden() {
    let (mut chase, t) = settled(900., 300.);
    chase.call(None, t);
    chase.home(t);
    let sample = chase.sample(t + MS * 10);
    assert!(!sample.apart && sample.pose.mirror);
    assert_eq!(chase.state(t + MS * 10), "sit");
}

#[test]
fn artwork_without_the_states_stays_with_its_ball() {
    let (manifest, images) = pair(1.);
    let theme = theme(manifest, &images).unwrap();
    let t = Instant::now();
    let player = Player::new(theme.graph.clone(), t);
    let mut chase = Chase::new(player, theme.needle, 1., [50., 50.], t)
        .with_outings(theme.apart);
    chase.call(Some(&spot(300., 300., true)), t + MS * 3000);
    assert!(!chase.called() && !chase.sample(t + MS * 5000).apart);
    assert!(!chase.moves());
}

#[test]
fn incomplete_outings_are_rejected() {
    let lie = json!({"tail": -60, "ears": -30, "edge": 5, "caret": 40, "cheek": 15, "face": 55});
    let apart = json!({"ball": "b", "beside": 30, "lie": lie});
    let (mut good, images) = pair(1.);
    good["apart"] = apart;
    good["states"]["a"]["on"] = json!([{"if": "off", "goal": "caret", "by": 0, "go": "c", "entries": 1}]);
    good["states"]["b"] = json!({"first": 0, "count": 1, "then": {"go": "b"}});
    good["states"]["c"] =
        json!({"first": 0, "count": 1, "apart": true, "then": {"go": "c"}});
    assert!(theme(good.clone(), &images).is_ok());
    for (pointer, value) in [
        ("/apart/ball", json!("x")),
        ("/apart/ball", json!("c")),
        ("/apart/beside", json!(1e9)),
        ("/apart/lie", json!({})),
        ("/apart/lie/face", json!(-1e9)),
        ("/states/a/on", json!([])),
        ("/states/a/on/0/goal", json!("mouse")),
        ("/start", json!("c")),
    ] {
        let mut bad = good.clone();
        *bad.pointer_mut(pointer).unwrap() = value;
        assert!(theme(bad, &images).is_err(), "{pointer}");
    }
}

fn say(niri: &mut BufReader<UnixStream>, message: Value) {
    writeln!(niri.get_mut(), "{message}").unwrap();
}
/// Everything the kitten sends within this time.
fn heard(niri: &mut BufReader<UnixStream>, ms: u32) -> Vec<Value> {
    let end = Instant::now() + MS * ms;
    let mut all = vec![];
    while Instant::now() < end {
        niri.get_ref().set_read_timeout(Some(MS * 20)).unwrap();
        if !niri.buffer().is_empty() || niri.fill_buf().is_ok() {
            niri.get_ref().set_read_timeout(Some(MS * 5000)).unwrap();
            let header = next_header(niri);
            if header.get("frame").is_some() {
                say(niri, json!({"frame": {}}));
            }
            all.push(header);
        }
    }
    all
}
fn at_caret(header: &Value) -> bool {
    header["image"]["shown"] == "caret"
}
/// A kitten beside a resting pointer, on a screen of 1000 by 1000.
fn beside_the_pointer() -> (
    BufReader<UnixStream>,
    std::thread::JoinHandle<std::result::Result<End, String>>,
) {
    let (mut niri, kitten) = kitten();
    say(
        &mut niri,
        json!({"look": {"visible": true, "shape": "text"}}),
    );
    say(
        &mut niri,
        json!({"output": {"name": "A", "x": 0, "y": 0, "width": 1000, "height": 1000, "scale": 1}}),
    );
    say(&mut niri, json!({"motion": {"x": 500, "y": 300}}));
    (niri, kitten)
}
fn type_letters(niri: &mut BufReader<UnixStream>) {
    for _ in 0..6 {
        say(niri, json!({"typing": {}}));
    }
}
#[test]
fn an_old_niri_without_a_caret_sees_no_difference() {
    let (mut niri, kitten) = beside_the_pointer();
    heard(&mut niri, 500);
    type_letters(&mut niri);
    type_letters(&mut niri);
    let images = heard(&mut niri, 700);
    assert!(!images.is_empty());
    for header in images.iter().filter(|h| h.get("image").is_some()) {
        assert_eq!(header["image"]["layer"], 0, "{header}");
        assert_eq!(header["image"]["shown"], "pointer");
    }
    goodbye(niri, kitten);
}

#[test]
fn a_hidden_pointer_leaves_the_kitten_at_the_caret_until_it_is_lost() {
    let (mut niri, kitten) = beside_the_pointer();
    heard(&mut niri, 300);
    let caret = |x| json!({"caret": {"x": x, "y": 600, "width": 8, "height": 20, "scale": 2}});
    say(&mut niri, caret(292));
    type_letters(&mut niri);
    say(&mut niri, caret(300));
    let images = heard(&mut niri, 2500);
    // The kitten is below the yarn, and the needle is on top.
    let last = |layer: u32| {
        let of = |h: &&Value| h["image"]["layer"] == layer;
        images.iter().rev().find(of).unwrap()["image"].clone()
    };
    let lying = last(0);
    assert_eq!(
        (&lying["shown"], &lying["scale"]),
        (&json!("caret"), &json!(2))
    );
    assert_eq!(
        (&last(1)["shown"], &last(1)["anchor"]),
        (&json!("pointer"), &json!("screen"))
    );
    assert_eq!(last(2)["anchor"], "pointer");
    // From the tail, 69 left of the right side of the caret, to the whiskers. Only the shadow
    // of its border reaches below the edge.
    let side = |name: &str| lying[name].as_i64().unwrap();
    let (left, right) = (side("x"), side("x") + side("width") / 2);
    assert!(
        (236..=240).contains(&left) && (310..=316).contains(&right),
        "{lying}"
    );
    let (top, bottom) = (side("y"), side("y") + side("height") / 2);
    assert!((559..=565).contains(&top) && bottom <= 602, "{lying}");

    say(&mut niri, json!({"look": {"visible": false}}));
    let images = heard(&mut niri, 1000);
    // Blinks and breaths of the kitten, and nothing else.
    assert!((5..=30).contains(&images.len()), "{}", images.len());
    assert!(images.iter().all(at_caret), "{images:?}");

    say(&mut niri, json!({"caret": null}));
    let images = heard(&mut niri, 500);
    // At most one picture was still on its way.
    assert!(images.len() <= 2, "{images:?}");
    assert_eq!(images.last(), Some(&json!({"clear": {"layer": 0}})));
    say(&mut niri, json!({"look": {"visible": true}}));
    let images = heard(&mut niri, 300);
    assert!(images.iter().all(|h| !at_caret(h)));
    let highest = images
        .iter()
        .filter_map(|h| h["image"]["layer"].as_u64())
        .max();
    assert_eq!(highest, Some(1));
    assert!(images.contains(&json!({"clear": {"layer": 2}})));
    goodbye(niri, kitten);
}

#[test]
fn a_moving_mouse_calls_the_kitten_back() {
    let (mut niri, kitten) = beside_the_pointer();
    say(
        &mut niri,
        json!({"caret": {"x": 300, "y": 600, "width": 8, "height": 20, "scale": 1}}),
    );
    type_letters(&mut niri);
    assert!(heard(&mut niri, 2000).iter().any(at_caret));
    say(&mut niri, json!({"motion": {"x": 510, "y": 300}}));
    heard(&mut niri, 100);
    assert!(
        heard(&mut niri, 500)
            .iter()
            .all(|h| h["image"]["layer"] != 1
                || h["image"]["shown"] == "pointer")
    );
    say(&mut niri, json!({"motion": {"x": 540, "y": 300}}));
    let images = heard(&mut niri, 2500);
    assert!(images.iter().all(|h| !at_caret(h)), "the caret is over");
    assert!(
        images.contains(&json!({"clear": {"layer": 2}})),
        "back with its ball"
    );
    goodbye(niri, kitten);
}
