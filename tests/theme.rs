// SPDX-License-Identifier: GPL-3.0-or-later
//! The shipped frames are complete, whole and evenly lit from state to state.
use std::fs;
use std::io::Cursor;

use serde_json::Value;

fn number(v: &Value) -> usize {
    v.as_u64().unwrap() as usize
}

struct Frame {
    width: usize,
    height: usize,
    hotspot: (f64, f64),
    /// Opaque pixels.
    body: usize,
}

fn theme() -> (Value, Vec<Frame>) {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/theme/");
    let manifest: Value =
        serde_json::from_slice(&fs::read(format!("{dir}kitten.json")).unwrap())
            .unwrap();
    let pack = fs::read(format!("{dir}kitten.frames")).unwrap();
    let index = manifest["frames"].as_array().unwrap();
    let start = |i: usize| index.get(i).map_or(pack.len(), |f| number(&f[0]));
    let frames = (0..index.len())
        .map(|i| {
            let mut decoder =
                png::Decoder::new(Cursor::new(&pack[start(i)..start(i + 1)]));
            decoder.set_transformations(png::Transformations::ALPHA);
            let mut reader = decoder.read_info().unwrap();
            let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
            let info = reader.next_frame(&mut rgba).unwrap();
            assert_eq!(info.color_type, png::ColorType::Rgba, "frame {i}");
            let pixels = rgba.as_chunks::<4>().0;
            Frame {
                width: info.width as usize,
                height: info.height as usize,
                hotspot: (
                    index[i][1].as_f64().unwrap(),
                    index[i][2].as_f64().unwrap(),
                ),
                body: pixels.iter().filter(|p| p[3] > 250).count(),
            }
        })
        .collect();
    (manifest, frames)
}

/// Every state that can follow this one.
fn reached<'a>(manifest: &'a Value, start: &'a Value) -> Vec<&'a str> {
    let mut reached = vec![start.as_str().unwrap()];
    let mut i = 0;
    while let Some(name) = reached.get(i).copied() {
        i += 1;
        let state = &manifest["states"][name];
        let rules = state["on"].as_array().into_iter().flatten();
        for next in rules.chain([&state["then"]]) {
            let go = next["go"].as_str().unwrap();
            if !reached.contains(&go) {
                reached.push(go);
            }
        }
    }
    reached
}

#[test]
fn every_frame_shows_the_kitten_and_a_ball_at_the_hotspot() {
    let (manifest, frames) = theme();
    let pixels = manifest["size"].as_f64().unwrap()
        * manifest["density"].as_f64().unwrap();
    let ball = pixels * 0.09;
    // The body is narrowest halfway through a turn.
    let needle = number(&manifest["needle"]["first"]);
    let knots = manifest["needle"]["knots"].as_array().unwrap();
    // The double needle follows, one picture for each direction.
    let double = manifest["needle"]["double"].as_object().unwrap();
    for (i, axis) in ["ew", "ns", "nwse", "nesw"].iter().enumerate() {
        assert_eq!(number(&double[*axis]["frame"]), needle + knots.len() + i);
    }
    assert_eq!(needle + knots.len() + 4, frames.len());
    // Each state up to the first frame of the next one.
    let states = manifest["states"].as_object().unwrap();
    let firsts: Vec<_> = states.values().map(|s| number(&s["first"])).collect();
    let frames_of = |names: Vec<&str>| -> Vec<usize> {
        let range = |name: &str| {
            let first = number(&states[name]["first"]);
            let next = firsts.iter().filter(|f| **f > first).min();
            first..next.map_or(needle, |next| *next)
        };
        names.into_iter().flat_map(range).collect()
    };
    let alone = frames_of(reached(&manifest, &manifest["apart"]["ball"]));
    let apart = states.iter().filter(|(_, s)| s["apart"] == true);
    let apart = frames_of(apart.map(|(name, _)| name.as_str()).collect());
    // A circle of 32 units, with a kitten of 330 as high as `size`.
    let circle = (pixels * 32. / 330.).powi(2) * std::f64::consts::PI;
    for (i, f) in frames[..needle].iter().enumerate() {
        let (x, y) = f.hotspot;
        let (w, h) = (f.width as f64, f.height as f64);
        assert!(
            apart.contains(&i)
                || x >= ball && y >= ball && x + ball <= w && y + ball <= h,
            "frame {i} cuts the ball"
        );
        let body = f.body as f64;
        if alone.contains(&i) {
            let sizes = circle..circle * 3.;
            assert!(sizes.contains(&body), "frame {i}: {body} of a ball");
        } else {
            assert!(body > pixels * pixels * 0.25, "frame {i} is thin");
        }
    }
}

#[test]
fn every_state_can_be_left_and_reached() {
    let (manifest, frames) = theme();
    let states = manifest["states"].as_object().unwrap();
    for (name, state) in states {
        let end = number(&state["first"]) + number(&state["count"]);
        assert!(end <= frames.len(), "{name}");
    }
    // The kitten and the ball alone share the states between them.
    let mut all = reached(&manifest, &manifest["start"]);
    all.extend(reached(&manifest, &manifest["apart"]["ball"]));
    all.sort_unstable();
    assert!(all.iter().eq(states.keys()), "{all:?}");
}
