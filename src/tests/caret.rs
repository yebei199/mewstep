// SPDX-License-Identifier: GPL-3.0-or-later
//! The kitten and its ball are on the line that is being written.
use super::*;
use crate::perch::{Area, Outline, Spot};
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
fn outline() -> Outline {
    let line =
        json!({"tail": -60, "ears": -30, "edge": 5, "ball": 15, "front": 55});
    serde_json::from_value(line).unwrap()
}
fn place(old: Option<[f64; 2]>, spot: &Spot, unit: f64) -> Option<[f64; 2]> {
    outline().perch(old, spot, unit).map(|perch| perch.at)
}
fn first(spot: &Spot, unit: f64) -> Option<[f64; 2]> {
    place(None, spot, unit)
}

#[test]
fn the_ball_touches_the_caret_and_everything_lies_on_the_line() {
    // The left side of the caret is at 400, the line begins at 300.
    assert_eq!(first(&spot(400., 300., true), 1.), Some([345., 295.]));
    assert_eq!(first(&spot(400., 300., true), 2.), Some([290., 290.]));
    // Some applications report the whole word.
    let word = Spot {
        caret: area(400., 300., 200., 20.),
        ..spot(0., 0., true)
    };
    assert_eq!(first(&word, 1.), Some([345., 295.]));
}

#[test]
fn near_the_left_edge_it_lies_whole_and_the_text_comes_to_it() {
    // The tail is 60 from the place.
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
    assert_eq!(first(&unknown, 1.), Some([-45., 295.]));
}

#[test]
fn low_on_the_screen_it_leaves_the_way_up_to_the_candidates() {
    // The line ends 290 above the edge of the screen, then 289.
    assert_eq!(first(&spot(400., 690., true), 1.), Some([345., 685.]));
    // The right end of the ball is 55 from the place and 6 from the caret.
    assert_eq!(first(&spot(400., 691., true), 1.), Some([339., 686.]));
    assert_eq!(first(&spot(60., 900., true), 1.), Some([-1., 895.]));
    // At the left edge the kitten is out of sight, but not its ball, which begins at 15.
    assert_eq!(first(&spot(40., 900., true), 1.), Some([-15., 895.]));
    // A letter back, and the candidates would open above the ball.
    let old = Some([339., 895.]);
    assert_eq!(place(old, &spot(394., 900., false), 1.), old);
    assert_eq!(place(old, &spot(393., 900., false), 1.), Some([332., 895.]));
}

#[test]
fn low_and_near_the_right_edge_it_waits_where_the_candidates_cannot_reach() {
    // 540 wide, they may begin at 460.
    for x in [460., 461., 700., 990.] {
        let place = first(&spot(x, 900., true), 1.);
        assert_eq!(place, Some([399., 895.]), "{x}");
    }
    // Higher up they open below the line, and it stays at the caret.
    assert_eq!(first(&spot(990., 300., true), 1.), Some([935., 295.]));
}

#[test]
fn without_room_for_its_ears_it_does_not_come() {
    assert_eq!(first(&spot(400., 34., true), 1.), None);
    assert!(first(&spot(400., 35., true), 1.).is_some());
}

#[test]
fn it_stays_while_the_caret_is_near() {
    let old = [345., 295.];
    let at = |x, y, rests| place(Some(old), &spot(x, y, rests), 1.).unwrap();
    for x in [376., 400., 464.] {
        assert_eq!(at(x, 300., false), old, "{x}");
    }
    assert_eq!(at(465., 300., false), [410., 295.]);
    assert_eq!(at(375., 300., false), [320., 295.]);
    assert_eq!(at(400., 320., false), [345., 315.]);
    // A caret at rest brings it closer.
    assert_eq!(at(409., 304., true), old);
    assert_eq!(at(410., 300., true), [355., 295.]);
    assert_eq!(at(400., 305., true), [345., 300.]);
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

#[test]
fn somebody_who_moves_the_pointer_wants_to_see_it() {
    let (mut w, t) = writer();
    assert!(!w.seeks_pointer());
    w.pointer([500., 500.], t);
    w.pointer([501., 500.], t + MS * 10);
    assert!(w.seeks_pointer() && w.now(t + MS * 10).is_some());
    // Keys during the next second belong to the same moment.
    w.key(t + MS * 1009);
    assert!(w.seeks_pointer());
    w.key(t + MS * 1010);
    assert!(!w.seeks_pointer() && w.now(t + MS * 1010).is_some());
}

/// The place that the program moves, which is the middle of the ball except on the line.
fn middle(chase: &mut Chase, now: Instant) -> [f64; 2] {
    chase.sample(now);
    chase.away().unwrap_or(chase.ball())
}
/// Every state it goes through, and the longest way it makes in 4 ms.
fn watch(chase: &mut Chase, from: Instant, ms: u32) -> (Vec<String>, f64) {
    let (mut states, mut longest) = (vec![chase.state(from)], 0f64);
    let mut before = middle(chase, from);
    for ms in (4..=ms).step_by(4) {
        let now = from + MS * ms;
        let state = chase.state(now);
        if states.last() != Some(&state) {
            states.push(state);
        }
        let at = middle(chase, now);
        longest = longest.max(distance(before, at));
        before = at;
    }
    (states, longest)
}
/// Where the shipped kitten belongs beside a caret: its ball reaches 24.4 to the right of
/// the place, the line 8 below.
fn beside(x: f64, y: f64) -> [f64; 2] {
    [x - 24.4, y - 8.]
}
/// The time at which it first is in this state.
fn until(chase: &mut Chase, from: Instant, state: &str) -> Instant {
    let times = (0..4000).step_by(4).map(|ms| from + MS * ms);
    let mut seen = vec![];
    for now in times {
        seen.push(chase.state(now));
        if seen.last().unwrap() == state {
            return now;
        }
    }
    seen.dedup();
    panic!("no {state} in {seen:?}");
}

#[test]
fn it_takes_its_ball_to_the_caret() {
    for (x, y, way) in [
        (900., 600., "sit-about"),
        (200., 600., "sit-run"),
        // Almost straight above it, where it has to face right.
        (560., 300., "sit-run"),
    ] {
        let (mut chase, t) = resting();
        chase.call(Some(&spot(x, y, true)), t);
        let (states, longest) = watch(&mut chase, t, 1600);
        assert_eq!(states[..3], ["sit", way, "run"], "{x} {y}");
        assert!(states[3].starts_with("run-wait"), "{states:?}");
        assert_eq!(states[4], "wait");
        assert!(longest < 9., "{longest}");
        let (at, goal) = (middle(&mut chase, t + MS * 1600), beside(x, y));
        assert!(distance(at, goal) < 0.01, "{at:?} {goal:?}");
        assert!(!chase.sample(t + MS * 1600).pose.mirror);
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

/// A kitten that has waited at this caret for a moment.
fn settled(x: f64, y: f64) -> (Chase, Instant) {
    let (mut chase, t) = resting();
    chase.key(t);
    chase.call(Some(&spot(x, y, true)), t);
    let t = until(&mut chase, t, "wait");
    chase.key(t);
    let t = t + MS * 500;
    chase.key(t);
    assert_eq!(chase.state(t), "wait");
    (chase, t)
}

#[test]
fn letters_do_not_disturb_it_until_it_pushes_the_ball_after_them() {
    let (mut chase, t) = settled(300., 600.);
    let start = middle(&mut chase, t);
    for i in 1..=8u32 {
        let now = t + MS * (i * 150);
        chase.key(now);
        chase.call(Some(&spot(300. + 8. * f64::from(i), 600., false)), now);
        let (states, _) = watch(&mut chase, now, 148);
        assert_eq!(middle(&mut chase, now + MS * 148), start, "{i}");
        assert_eq!(states, ["wait"], "{i}");
    }
    // The ninth letter is 72 ahead.
    let now = t + MS * 1350;
    chase.key(now);
    chase.call(Some(&spot(372., 600., false)), now);
    let (states, _) = watch(&mut chase, now, 2500);
    assert_eq!(
        states[..5],
        ["wait", "wait-push", "push", "push-wait", "wait"]
    );
    let at = middle(&mut chase, now + MS * 2500);
    assert!(distance(at, beside(372., 600.)) < 0.01);
    assert!(!chase.moves());
}

#[test]
fn after_a_pause_it_goes_back_to_work_at_the_first_letter() {
    let (mut chase, t) = settled(300., 600.);
    let now = t + MS * 1500;
    chase.key(now);
    chase.call(Some(&spot(308., 600., false)), now);
    until(&mut chase, now, "push");
}

/// A caret that moves by 8 pixels so often. Returns what the kitten does, and how far the caret is
/// ahead of its place at the nearest and at the furthest once it follows.
fn follow(
    chase: &mut Chase,
    t: Instant,
    from: f64,
    every: u32,
    letters: u32,
) -> (Vec<String>, f64, f64) {
    let (mut all, mut least, mut most) = (vec![], f64::INFINITY, 0f64);
    for i in 1..=letters {
        let now = t + MS * (i * every);
        let x = from + 8. * f64::from(i);
        let writes = Spot {
            screen: None,
            ..spot(x, 600., false)
        };
        chase.key(now);
        chase.call(Some(&writes), now);
        let (states, _) = watch(chase, now, every / 4 * 4);
        all.extend(states);
        all.dedup();
        if all.last().unwrap() == "push" && i > letters / 2 {
            let ahead = beside(x, 600.)[0] - middle(chase, now + MS * every)[0];
            (least, most) = (least.min(ahead), most.max(ahead));
        }
    }
    (all, least, most)
}

#[test]
fn it_pushes_on_with_somebody_who_types_on() {
    // 53, 80 and 125 pixels per second.
    for (every, near, far) in [(150, 10., 35.), (100, 25., 50.), (64, 40., 75.)]
    {
        let (mut chase, t) = settled(300., 600.);
        let (states, least, most) = follow(&mut chase, t, 300., every, 80);
        assert_eq!(states, ["wait", "wait-push", "push"], "every {every}");
        assert!(near < least && most < far, "every {every}: {least} {most}");
    }
}

#[test]
fn a_few_deleted_letters_make_it_crawl_back() {
    let (mut chase, t) = settled(500., 600.);
    chase.call(Some(&spot(460., 600., false)), t);
    let start = middle(&mut chase, t)[0];
    let mut last = start;
    for ms in (0..1800).step_by(4) {
        let x = middle(&mut chase, t + MS * ms)[0];
        // It may settle into its place at the very end.
        assert!(x <= last + 0.5, "{ms}: {x} after {last}");
        last = x;
    }
    assert!((last - beside(460., 600.)[0]).abs() < 0.01);
}

#[test]
fn the_place_does_not_change_before_the_legs_move() {
    let (mut chase, t) = settled(300., 600.);
    let start = middle(&mut chase, t);
    chase.call(Some(&spot(380., 600., true)), t);
    let mut still = 0;
    for ms in (0..1000).step_by(4) {
        let now = t + MS * ms;
        if ["wait", "wait-push"].contains(&chase.state(now).as_str()) {
            assert_eq!(middle(&mut chase, now), start);
            still = ms;
        }
    }
    assert!((130..230).contains(&still), "{still}");
}

#[test]
fn in_a_pause_it_pats_the_ball_then_hugs_it_and_falls_asleep() {
    let (mut chase, t) = settled(300., 600.);
    let start = middle(&mut chase, t);
    let (states, longest) = watch(&mut chase, t, 29_000);
    assert_eq!(
        states,
        [
            "wait",
            "wait-play",
            "play",
            "play-kick",
            "kick",
            "kick-nap",
            "nap"
        ]
    );
    assert_eq!((middle(&mut chase, t + MS * 29_000), longest), (start, 0.));
    assert!(!chase.moves());
    for (ms, game) in [(2500, "play"), (6000, "kick"), (10_000, "nap")] {
        let (mut chase, t) = settled(300., 600.);
        let now = t + MS * ms;
        assert_eq!(chase.state(now), game);
        chase.key(now);
        chase.call(Some(&spot(308., 600., false)), now);
        // The bridges take up to 0.37 s, and the crawl begins 0.17 s later.
        let pushes = until(&mut chase, now, "push");
        let took = (pushes - now).as_millis();
        assert!(took < 620, "{game}: {took} ms");
        // Some movement of the mouse, and it leaves with its ball.
        let (mut chase, t) = settled(300., 600.);
        let now = t + MS * ms;
        chase.call(None, now);
        let (states, longest) = watch(&mut chase, now, 2000);
        assert_eq!(states[0], game);
        assert_eq!(states.last().unwrap(), "sit");
        assert!(longest < 9., "{game}: {longest}");
    }
}

#[test]
fn the_thread_leads_to_the_ball_wherever_it_is() {
    let (mut chase, t) = settled(300., 600.);
    for ms in (0..12_000u32).step_by(8) {
        let now = t + MS * ms;
        if ms == 10_000 {
            chase.call(None, now);
        }
        let at = middle(&mut chase, now);
        let state = chase.state(now);
        let sample = chase.sample(now);
        let thread = chase.yarn([0.; 2], sample.yarn);
        // How far the ball is from the place that the program moves: in front of the kitten, on
        // its chest, under its chin.
        let (most, least) = match state.as_str() {
            "wait" => (13.5, 8.5),
            "kick" => (28.5, 23.5),
            "nap" => (6., 1.5),
            "run" | "sit" => (0.01, 0.),
            _ => (28.5, 0.),
        };
        let gap = distance(thread[8], at);
        assert!((least..=most).contains(&gap), "{ms}: {state} {gap}");
        let long: f64 = thread.windows(2).map(|k| distance(k[0], k[1])).sum();
        let way = distance(thread[0], thread[8]);
        assert!(long < (way + 6.).max(60.), "{ms}: {long} for {way}");
    }
}

/// How far the ball turns from one angle to another, the short way.
fn turned(from: f64, to: f64) -> f64 {
    use std::f64::consts::{PI, TAU};
    (to - from + PI).rem_euclid(TAU) - PI
}

#[test]
fn the_ball_rolls_as_far_as_it_moves_and_its_strands_never_jump() {
    let (mut chase, t) = settled(300., 600.);
    let mut before = (chase.sample(t).pose.turned, middle(&mut chase, t)[0]);
    // How far it has rolled further than it has moved, since the kitten began to push.
    let (mut slip, mut pushed) = (0., 0.);
    for ms in (4..16_000u32).step_by(4) {
        let now = t + MS * ms;
        // It pushes, waits, pushes back, plays, goes to another line and home.
        let (x, y) = match ms {
            0..2000 => (300. + 8. * f64::from(ms / 100), 600.),
            2000..4000 => (400., 600.),
            4000..8000 => (440., 600.),
            _ => (100., 620.),
        };
        if ms % 100 == 0 && ms <= 4000 {
            chase.key(now);
        }
        let writes = spot(x, y, true);
        chase.call((ms < 14_000).then_some(&writes), now);
        let state = chase.state(now);
        let angle = chase.sample(now).pose.turned;
        let now = (angle, middle(&mut chase, now)[0]);
        let (turn, way) = (turned(before.0, now.0), now.1 - before.1);
        if state == "push" {
            // Its radius is 6.2 pixels. A nudge sends it up to 3 pixels ahead of the kitten.
            slip += turn * 6.206 - way;
            pushed += way.abs();
            assert!(slip.abs() < 3.2, "{ms}: it slips by {slip}");
        } else {
            slip = 0.;
        }
        assert!(turn.abs() < 0.5, "{ms}: {state} turns it by {turn}");
        before = now;
    }
    assert!(pushed > 100., "{pushed}");
}

/// Where the hind foot is on the screen: the leftmost wide patch of cream in the height of a paw
/// on the ground.
fn hind_foot(theme: &mut Theme, pose: &Pose, at: f64) -> Option<f64> {
    const SCALE: i32 = 4;
    let picture = theme.draw(pose, 1., SCALE).unwrap();
    // Its middle is 15.5 below the hotspot, where 330 are 64 pixels.
    let row = (15.5 * 64. / 330. - f64::from(picture.y)) * f64::from(SCALE);
    let long = picture.width as usize * 4;
    let row = &picture.pixels[row as usize * long..][..long];
    let cream = |p: &[u8; 4]| p[0] > 240 && (200..240).contains(&p[2]);
    let row: Vec<_> = row.as_chunks::<4>().0.iter().map(cream).collect();
    let from = row.windows(20).position(|patch| patch.iter().all(|c| *c))?;
    Some(at + f64::from(picture.x) + from as f64 / f64::from(SCALE))
}

#[test]
fn a_foot_on_the_ground_stays_at_its_place_on_the_screen() {
    let mut theme = Theme::builtin().unwrap();
    let mut states = theme.graph.states.iter();
    let push = states.find(|state| state.name == "push").unwrap();
    let (first, count) = (push.first, push.count);
    // Slow, fast, faster still, and back.
    for (speed, stances) in [(50., 4), (125., 8), (170., 10), (-90., 5)] {
        let (mut chase, t) = settled(900., 600.);
        let (mut seen, mut from, mut way) = (0, None, 0f64);
        for ms in (0..3600u32).step_by(12) {
            let now = t + MS * ms;
            if ms % 60 == 0 {
                let letters = (speed * f64::from(ms) / 8000.).round();
                let writes = Spot {
                    screen: None,
                    ..spot(900. + 8. * letters, 600., false)
                };
                chase.key(now);
                chase.call(Some(&writes), now);
            }
            let crawls = chase.state(now) == "push";
            let sample = chase.sample(now);
            let frame = sample.pose.frame.wrapping_sub(first);
            // The artwork puts the foot down 0.78 rounds after the first forepaw, for 0.64 rounds.
            let down = crawls && !(31..=56).contains(&frame);
            assert!(!crawls || frame < count);
            if !down {
                seen += usize::from(from.take().is_some());
                continue;
            }
            let x =
                hind_foot(&mut theme, &sample.pose, middle(&mut chase, now)[0]);
            let x = x.expect("a foot on the ground can be seen");
            let was = *from.get_or_insert(x);
            way = way.max((x - was).abs());
        }
        println!("{speed}: down {seen} times, slips by {way}");
        assert!(seen >= stances, "{speed}: down {seen} times");
        assert!(way <= 1., "{speed}: a foot on the ground slips by {way}");
    }
}

#[test]
fn another_line_is_a_jump_and_no_crawl() {
    for (x, y, back) in
        [(500., 620., ""), (500., 580., ""), (460., 640., "-about")]
    {
        let (mut chase, t) = settled(500., 600.);
        chase.call(Some(&spot(x, y, false)), t);
        let (states, longest) = watch(&mut chase, t, 1100);
        let (up, down) = match back {
            "" => ("wait-run", "run-wait"),
            _ => ("wait-about", "run-wait-about"),
        };
        assert_eq!(states[..5], ["wait", up, "run", down, "wait"]);
        assert!(longest < 3., "{longest}");
        let at = middle(&mut chase, t + MS * 1100);
        assert!(distance(at, beside(x, y)) < 0.01);
    }
}

#[test]
fn a_new_line_interrupts_the_crawl() {
    let (mut chase, t) = settled(600., 600.);
    follow(&mut chase, t, 600., 100, 20);
    let now = t + MS * 2100;
    assert_eq!(chase.state(now), "push");
    chase.key(now);
    chase.call(Some(&spot(100., 620., false)), now);
    let (states, longest) = watch(&mut chase, now, 1600);
    assert_eq!(states[..3], ["push", "push-about", "run"]);
    assert_eq!(states.last().unwrap(), "wait");
    assert!(longest < 12., "{longest}");
    assert!(
        distance(middle(&mut chase, now + MS * 1600), beside(100., 620.))
            < 0.01
    );
}

#[test]
fn a_caret_that_runs_on_does_not_drag_a_kitten_that_lies_down() {
    let (mut chase, t) = resting();
    chase.call(Some(&spot(900., 600., false)), t);
    let now = until(&mut chase, t, "run-wait");
    chase.call(Some(&spot(970., 600., false)), now);
    let now = until(&mut chase, now, "wait-push");
    // At the end of its run it comes to rest within a pixel or two of the first caret.
    let at = middle(&mut chase, now);
    assert!(distance(at, beside(900., 600.)) < 4., "{at:?}");
    let (states, _) = watch(&mut chase, now, 1400);
    assert_eq!(states[..4], ["wait-push", "push", "push-wait", "wait"]);
}

#[test]
fn a_new_line_takes_one_way() {
    let (mut chase, t) = settled(700., 580.);
    chase.call(Some(&spot(100., 600., true)), t);
    let (states, longest) = watch(&mut chase, t, 1600);
    let ways = states.iter().filter(|s| *s == "run").count();
    assert_eq!(ways, 1, "{states:?}");
    assert!(longest < 12., "{longest}");
    assert!(
        distance(middle(&mut chase, t + MS * 1600), beside(100., 600.)) < 0.01
    );
}

/// The picture on the screen, as left, top, right and bottom, without its faint shadow.
fn covers(theme: &mut Theme, chase: &mut Chase, now: Instant) -> [f64; 4] {
    let pose = chase.sample(now).pose;
    let [x, y] = middle(chase, now);
    let p = theme.draw(&pose, 1., 1).unwrap();
    let [left, top] = [x + f64::from(p.x), y + f64::from(p.y)];
    let (right, bottom) = (f64::from(p.width), f64::from(p.height));
    [left + 2., top, left + right - 2., top + bottom - 3.]
}

#[test]
fn on_its_way_to_a_low_line_it_keeps_clear_of_the_candidates() {
    let mut theme = Theme::builtin().unwrap();
    // From the needle, from higher on the left and right, and from the line above.
    for from in [
        None,
        Some((100., 300.)),
        Some((900., 300.)),
        Some((700., 940.)),
    ] {
        for x in [200., 500., 900.] {
            let (mut chase, t) = match from {
                Some((x, y)) => settled(x, y),
                None => resting(),
            };
            chase.call(Some(&spot(x, 970., false)), t);
            // They cover 540 by 290 pixels above the line.
            let list = f64::min(x, 1000. - 540.);
            // How far it reaches over them, by the shortest way out, and for how long.
            let (mut most, mut long) = (0f64, 0);
            for ms in (0..3000).step_by(12) {
                let now = t + MS * ms;
                let [left, top, right, bottom] =
                    covers(&mut theme, &mut chase, now);
                let sides = [
                    right - list,
                    list + 540. - left,
                    970. - top,
                    bottom - 680.,
                ];
                let over = sides.into_iter().fold(f64::INFINITY, f64::min);
                // From beside them it has to get out first.
                let inside = from.is_some_and(|(_, y)| y > 680.) && ms < 700;
                if over > 1. && !inside {
                    most = most.max(over);
                    long += 12;
                }
            }
            println!("{from:?} to {x}: {most} px for {long} ms");
            assert!(most < 8. && long <= 48, "{from:?} to {x}: {most}");
            let at = middle(&mut chase, t + MS * 3000);
            assert!(distance(at, [list - 30.4, 962.]) < 0.01, "{at:?}");
        }
    }
}

#[test]
fn a_lost_caret_sends_it_home_with_its_ball() {
    for x in [100., 900.] {
        let (mut chase, t) = settled(x, 700.);
        chase.call(None, t);
        let (states, longest) = watch(&mut chase, t, 2000);
        assert!(["wait-run", "wait-about"].contains(&states[1].as_str()));
        assert_eq!(states.last().unwrap(), "sit");
        assert!(longest < 9., "{longest}");
        assert!(chase.away().is_none() && !chase.moves());
        assert!(distance(chase.ball(), [500., 500.]) < 130.);
    }
}

#[test]
fn it_catches_up_with_a_needle_that_goes_away() {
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
    assert!(longest < 12., "{longest}");
    let now = t + MS * 3000;
    assert!(chase.away().is_none(), "{}", chase.state(now));
    let (states, _) = watch(&mut chase, now, 2000);
    assert_eq!(states.last().unwrap(), "sit", "{states:?}");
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
    assert!(chase.away().is_none() && !sample.pose.mirror);
    assert_eq!(chase.state(t + MS * 10), "sit");
}

#[test]
fn artwork_without_an_outline_stays_at_the_needle() {
    let (manifest, images) = pair(1.);
    let theme = theme(manifest, &images).unwrap();
    let t = Instant::now();
    let player = Player::new(theme.graph.clone(), t);
    let mut chase = Chase::new(player, theme.needle, 1., [50., 50.], t)
        .with_outings(theme.line);
    chase.call(Some(&spot(300., 300., true)), t + MS * 3000);
    chase.sample(t + MS * 5000);
    assert!(!chase.called() && chase.away().is_none());
    assert!(!chase.moves());
}

#[test]
fn incomplete_outings_are_rejected() {
    let (mut good, images) = pair(1.);
    good["line"] =
        json!({"tail": -60, "ears": -30, "edge": 5, "ball": 15, "front": 55});
    good["yarn"] = json!({"frame": 0, "radius": 3, "zoom": 1});
    good["states"]["a"]["on"] = json!([{"if": "off", "goal": "caret", "by": 0, "go": "b", "entries": 1}]);
    good["states"]["b"] =
        json!({"first": 0, "count": 1, "stride": 5, "then": {"go": "b"}});
    assert!(theme(good.clone(), &images).is_ok());
    for (pointer, value) in [
        ("/line", json!({})),
        ("/line/front", json!(-1e9)),
        ("/yarn/frame", json!(1)),
        ("/yarn/radius", json!(0)),
        ("/yarn/zoom", json!(1e9)),
        ("/states/b/stride", json!(null)),
        ("/states/a/on/0/goal", json!("mouse")),
        ("/states/b/stride", json!(-1)),
        ("/start", json!("b")),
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

/// The names of the layers in use, from the bottom up, and how many pictures it took.
fn on_screen<'a>(
    seen: impl IntoIterator<Item = &'a Value>,
) -> Vec<&'static str> {
    let mut layers = [""; 8];
    for header in seen {
        let image = &header["image"];
        if let Some(layer) = image["layer"].as_u64() {
            layers[layer as usize] = match &image["anchor"] {
                anchor if anchor == "pointer" => "needle",
                _ if at_caret(header) => "kitten",
                _ => "thread",
            };
        } else if let Some(layer) = header["clear"]["layer"].as_u64() {
            layers[layer as usize] = "";
        }
    }
    let mut all: Vec<_> =
        layers.into_iter().filter(|l| !l.is_empty()).collect();
    // The thread comes in strips.
    all.dedup();
    all
}
/// Somebody has written beside a resting pointer for a while.
fn writing(
    visible: bool,
) -> (
    BufReader<UnixStream>,
    std::thread::JoinHandle<std::result::Result<End, String>>,
    Vec<Value>,
) {
    let (mut niri, kitten) = beside_the_pointer();
    let mut seen = heard(&mut niri, 1100);
    let caret = |x| json!({"caret": {"x": x, "y": 600, "width": 8, "height": 20, "scale": 2}});
    say(&mut niri, caret(292));
    type_letters(&mut niri);
    say(&mut niri, caret(300));
    say(&mut niri, json!({"look": {"visible": visible}}));
    seen.extend(heard(&mut niri, 2300));
    (niri, kitten, seen)
}

#[test]
fn a_hidden_pointer_leaves_the_kitten_at_the_caret_until_it_is_lost() {
    let (mut niri, kitten, seen) = writing(false);
    let last = seen.iter().rev().find(|h| at_caret(h)).unwrap();
    let image = &last["image"];
    assert_eq!((&image["layer"], &image["scale"]), (&json!(0), &json!(2)));
    // From the tail, 92.5 left of the caret, to the ball, both with a border and a shadow. Only
    // the shadow of its border reaches below the edge.
    let side = |name: &str| image[name].as_i64().unwrap();
    let (left, right) = (side("x"), side("x") + side("width") / 2);
    assert!(
        (200..=222).contains(&left) && (292..=304).contains(&right),
        "{image}"
    );
    let (top, bottom) = (side("y"), side("y") + side("height") / 2);
    assert!((548..=566).contains(&top) && bottom <= 603, "{image}");

    let images = heard(&mut niri, 1000);
    // It plays with its ball, up to 120 poses a second, and nothing else is drawn.
    assert!((5..=125).contains(&images.len()), "{}", images.len());
    assert!(images.iter().all(at_caret), "{images:?}");

    say(&mut niri, json!({"caret": null}));
    let images = heard(&mut niri, 500);
    // At most one picture was still on its way.
    assert!(images.len() <= 2, "{images:?}");
    assert_eq!(images.last(), Some(&json!({"clear": {"layer": 0}})));
    say(&mut niri, json!({"look": {"visible": true}}));
    let images = heard(&mut niri, 300);
    assert!(images.iter().all(|h| !at_caret(h)));
    let all = on_screen(seen.iter().chain(&images));
    assert_eq!(all, ["thread", "needle"]);
    goodbye(niri, kitten);
}

#[test]
fn the_needle_is_out_of_the_way_while_somebody_writes() {
    let (mut niri, kitten, mut seen) = writing(true);
    assert_eq!(on_screen(&seen), ["kitten"]);
    // A tremble brings it back at once, not at the next refresh.
    say(&mut niri, json!({"motion": {"x": 505, "y": 300}}));
    let now = Instant::now();
    while on_screen(&seen) != ["kitten", "thread", "needle"] {
        seen.push(next_header(&mut niri));
        // The pixels behind it are read along. No refresh is announced here.
        assert!(now.elapsed() < MS * 250, "{:?}", on_screen(&seen));
    }
    // The kitten stays. After a second at rest the needle goes at the next letter.
    seen.extend(heard(&mut niri, 1100));
    assert_eq!(on_screen(&seen), ["kitten", "thread", "needle"]);
    say(&mut niri, json!({"typing": {}}));
    seen.extend(heard(&mut niri, 200));
    assert_eq!(on_screen(&seen), ["kitten"]);
    // So does a click, which also ends the writing.
    say(&mut niri, json!({"button": {"down": true}}));
    seen.extend(heard(&mut niri, 100));
    assert!(on_screen(&seen).contains(&"needle"));
    goodbye(niri, kitten);
}

#[test]
fn a_moving_mouse_calls_the_kitten_back() {
    let (mut niri, kitten, mut seen) = writing(true);
    say(&mut niri, json!({"motion": {"x": 540, "y": 300}}));
    let now = Instant::now();
    while on_screen(&seen) != ["thread", "needle"] {
        seen.extend(heard(&mut niri, 20));
        assert!(now.elapsed() < MS * 2000, "{:?}", on_screen(&seen));
    }
    let images = heard(&mut niri, 2500);
    assert!(images.iter().all(|h| !at_caret(h)), "the caret is over");
    seen.extend(images);
    assert_eq!(on_screen(&seen), ["thread", "needle"], "one picture again");
    goodbye(niri, kitten);
}
