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
    /// The middle of the ball, seen from the left and top, in pixels of the image.
    ball: (f64, f64),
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
    let density = manifest["density"].as_f64().unwrap();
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
            let place = |axis: usize| {
                let off = index[i].get(3 + axis).and_then(Value::as_f64);
                index[i][axis].as_f64().unwrap() + off.unwrap_or(0.) * density
            };
            Frame {
                width: info.width as usize,
                height: info.height as usize,
                hotspot: (
                    index[i][1].as_f64().unwrap(),
                    index[i][2].as_f64().unwrap(),
                ),
                ball: (place(1), place(2)),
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
fn every_frame_shows_the_kitten_and_a_whole_ball() {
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
    // Then the picture of the strands.
    let strands = needle + knots.len() + 4;
    assert_eq!(number(&manifest["yarn"]["frame"]), strands);
    assert_eq!(strands + 1, frames.len());
    // Its margins are trimmed to whole pixels.
    let middle =
        (frames[strands].width as f64 / 2. - frames[strands].hotspot.0).abs();
    assert!(middle <= 1., "{middle}");
    for (i, f) in frames[..needle].iter().enumerate() {
        let (x, y) = f.ball;
        let (w, h) = (f.width as f64, f.height as f64);
        assert!(
            x >= ball && y >= ball && x + ball <= w && y + ball <= h,
            "frame {i} cuts the ball"
        );
        assert!(f.body as f64 > pixels * pixels * 0.25, "frame {i} is thin");
        let turned = &manifest["frames"][i][3];
        assert!(turned.is_f64() || turned.is_i64(), "frame {i}: how far?");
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
    let mut all = reached(&manifest, &manifest["start"]);
    all.sort_unstable();
    assert!(all.iter().eq(states.keys()), "{all:?}");
}
