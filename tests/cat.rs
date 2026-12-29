// SPDX-License-Identifier: GPL-3.0-or-later
//! Check deadlines, facing, interruptions, and phase stability at input rates above refresh.
use cat_cursor::{Cat, Input, Pose, SIZE, pixels};
use std::time::{Duration, Instant};
fn at(t: Instant, ms: u64) -> Instant {
    t + Duration::from_millis(ms)
}
fn pose(cat: &Cat, now: Instant) -> Pose {
    cat.sample(now).0
}

#[test]
fn dot_is_centered_and_contrasts_with_both_backgrounds() {
    use cat_cursor::{DOT, dot};
    let data = dot();
    let pixels = data.as_chunks::<4>().0;
    let width = DOT as usize;
    for (i, p) in pixels.iter().enumerate() {
        assert_eq!(p, &pixels[pixels.len() - 1 - i]);
        assert!(p[..3].iter().all(|&v| v <= p[3]));
    }
    let middle = &pixels[width * width / 2..][..width];
    assert_eq!(pixels[0][3], 0);
    assert_eq!(middle[width / 2][3], 255);
    assert!(middle[width / 2][0] < 32);
    assert!(middle.iter().any(|p| p[0] > 220));
}

#[test]
fn kitten_crosses_the_hotspot_continuously_on_reversal() {
    let t = Instant::now();
    let mut cat = Cat::new(t);
    let mut last_x = None;
    let mut crossed = false;
    let mut after = false;
    for frame in 0..360u64 {
        let now =
            t + Duration::from_nanos((frame * 1_000_000_000).div_ceil(120));
        if frame < 210 {
            cat.react(Input::Move(if frame < 120 { -4. } else { 4. }), now);
        }
        let (pose, left, _) = cat.sample(now);
        let (x, y) = pose.offset(left);
        let center = x + f64::from(SIZE) / 2.;
        let opposite = pose.offset(!left).0 + f64::from(SIZE) / 2.;
        assert!((center + opposite).abs() < 1e-6);
        assert!(y < 0. && y > -f64::from(SIZE));
        if let Some(previous) = last_x {
            assert!(f64::abs(center - previous) < 4., "frame {frame} jumped");
        }
        last_x = Some(center);
        if frame < 120 {
            assert!(center > 0.);
        } else if center.abs() < 2. {
            crossed = true;
        } else if center < -15. {
            after = true;
        }
    }
    assert!(crossed && after);
}

#[test]
fn stride_is_absolute_and_independent_of_motion_event_rate() {
    let t = Instant::now();
    let mut fast = Cat::new(t);
    let mut slow = fast;
    for ms in 0..=2400 {
        let now = at(t, ms);
        fast.react(Input::Move(-1.), now);
        if ms % 50 == 0 {
            slow.react(Input::Move(-50.), now);
        }
        assert_eq!(fast.sample(now), slow.sample(now));
        assert!(fast.sample(now).2 > now);
    }
    let first = at(t, 2400);
    assert_eq!(pose(&fast, first), pose(&fast, at(t, 2000)));
    let mut deadline = first;
    for n in 1..=120 {
        fast.react(Input::Move(-1.), deadline);
        let (current, left, next) = fast.sample(deadline);
        assert!(left);
        assert_ne!(pose(&fast, next), current);
        let elapsed = (next - first).as_nanos();
        assert_eq!(elapsed, (n * 1_000_000_000u128).div_ceil(120));
        deadline = next;
    }
}

#[test]
fn slower_display_never_speeds_up_the_gait() {
    let t = Instant::now();
    let mut cat = Cat::new(t);
    let output = Duration::from_millis(10);
    let mut now = t;
    for ms in 0..100 {
        cat.react(Input::Move(-5.), at(t, ms * 10));
    }
    now += Duration::from_secs(1);
    let initial = pose(&cat, now);
    for n in 1..=100 {
        cat.react(Input::Move(-1.), now);
        now = cat.repaint_at(now, Some(output));
        assert_eq!(now, at(t, 1000 + 10 * n));
        if n % 40 == 0 {
            assert_eq!(initial, pose(&cat, now));
        }
    }
}

#[test]
fn reversal_has_intermediate_views_and_ignores_jitter() {
    let t = Instant::now();
    let mut cat = Cat::new(t);
    for ms in 0..=600 {
        cat.react(Input::Move(-1.), at(t, ms));
    }
    cat.react(Input::Move(0.4), at(t, 605));
    assert!(cat.sample(at(t, 650)).1);
    cat.react(Input::Move(20.), at(t, 655));
    let first = cat.sample(at(t, 690));
    let halfway = cat.sample(at(t, 815));
    let end = cat.sample(at(t, 1050));
    assert!(first.1 && halfway.1 && !end.1);
    assert_ne!(first.0, halfway.0);
}

#[test]
fn press_completes_and_a_late_timer_goes_directly_to_sleep() {
    let t = Instant::now();
    let mut cat = Cat::new(t);
    cat.react(Input::Press, t);
    let swat = cat;
    cat.react(Input::Move(-9.), at(t, 420));
    assert_eq!(pose(&cat, at(t, 480)), pose(&swat, at(t, 480)));
    assert_ne!(pose(&cat, at(t, 560)), pose(&swat, at(t, 560)));
    let later = at(t, 86400000);
    let (frame, left, next) = cat.sample(later);
    assert!(next > later);
    assert_eq!(frame, pose(&cat, later + Duration::from_millis(3200)));
    assert_eq!(pixels(frame, left).len(), (SIZE * SIZE * 4) as usize);
}

#[test]
fn waking_during_descent_keeps_the_current_pose() {
    let t = Instant::now();
    let mut cat = Cat::new(t);
    cat.react(Input::Press, t);
    let now = at(t, 3400);
    let descending = pose(&cat, now);
    cat.react(Input::Move(-3.), now);
    assert_eq!(pose(&cat, now), descending);
    assert_ne!(pose(&cat, at(t, 3450)), descending);
}
