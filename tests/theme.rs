// SPDX-License-Identifier: GPL-3.0-or-later
//! The shipped atlas holds every frame the manifest promises, none blank or clipped.
use std::fs::File;
use std::io::BufReader;

#[test]
fn atlas_matches_the_manifest_with_clear_margins() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/theme/");
    let manifest: serde_json::Value = serde_json::from_reader(
        File::open(format!("{dir}kitten.json")).unwrap(),
    )
    .unwrap();
    let count = |v: &serde_json::Value| v.as_u64().unwrap() as usize;
    let motion = |key: &str| count(&manifest["motion"][key]);
    let tile = count(&manifest["tile"]);
    let frames = count(&manifest["idle"])
        + ["sleep", "relax", "settle", "press", "stride"]
            .map(motion)
            .iter()
            .sum::<usize>()
        + 2 * motion("angles")
        + motion("entries") * motion("turn");

    let file = File::open(format!("{dir}kitten.png")).unwrap();
    let mut decoder = png::Decoder::new(BufReader::new(file));
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut rgba).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    let (width, height) = (info.width as usize, info.height as usize);
    assert_eq!((width % tile, height % tile), (0, 0));
    let columns = width / tile;
    assert_eq!(columns * (height / tile), frames);

    let mut drawn = vec![false; frames];
    for (i, pixel) in rgba.as_chunks::<4>().0.iter().enumerate() {
        if pixel[3] == 0 {
            continue;
        }
        let (x, y) = (i % width, i / width);
        let frame = y / tile * columns + x / tile;
        let inside = 1..tile - 1;
        assert!(
            inside.contains(&(x % tile)) && inside.contains(&(y % tile)),
            "clipped frame {frame}"
        );
        drawn[frame] = true;
    }
    assert_eq!(drawn.iter().position(|d| !d), None, "blank frame");
}
