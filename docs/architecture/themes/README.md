# Artwork files and settings

The program contains [one theme](../../../theme/kitten.json). `mewstep run FILE.json`
draws another. A theme is a JSON manifest and a file of PNG frames with the
same basename.

## Make a loop

Save this as `blink.json`. Write two PNG images one after another into
`blink.frames`, for example with `cat on.png off.png > blink.frames`.
Replace 812 with the size of the first image in bytes. Each frame lasts half
a second. The hotspot is 12 pixels from the left and top of each image.

```json
{
  "version": 2, "fps": 2, "size": 24, "density": 1, "start": "blink",
  "needle": {"first": 0, "swing": 0, "knots": [[0, 0]]},
  "states": {"blink": {"first": 0, "count": 2, "then": {"go": "blink"}}},
  "frames": [[0, 12, 12], [812, 12, 12]]
}
```

| Field | Meaning |
| --- | --- |
| `fps` | Ticks per second |
| `size` | The nominal height on screen. A chosen size scales the artwork by its ratio to this number |
| `density` | Image pixels per logical pixel at that size. Two keeps edges sharp when enlarged |
| `needle` | The images that mark the exact place of the pointer, one per knot from `first` on. The others follow it, with their hotspot at the ball |
| `swing`, `knots` | How far the end of the scarf is from the middle in the outer two of these images, and where the thread is tied in each, seen from the hotspot. One image and no swing make a stiff pointer |
| `yarn`, `line` | Optional. How the ball turns, and what the kitten needs to go to the caret, see below |
| `double` in `needle` | Optional. A double-pointed needle for edges that can be resized, see below |
| `frames` | For each image, its byte offset and its hotspot in image pixels. With `yarn` also how far the ball is turned, clockwise in radians, and where its middle is from the hotspot, in pixels at the size in the manifest. Without the last two it is at the hotspot |

Images can have different sizes, up to 1024 pixels a side. Trim them: the
hotspot keeps them aligned. They stay compressed in memory and are decoded
when shown. A theme from a file is read whole, and one damaged image stops the
start. The built-in one is read as it is shown, and the tests check its images.

## Edges that can be resized

`needle` may name one picture for each direction in `double`. All four are
needed. `knot` is where the thread is tied, seen from the hotspot, which
belongs in the middle of the picture.

```json
"double": {
  "ew": {"frame": 1, "knot": [7, 3]},
  "ns": {"frame": 2, "knot": [3, 5]},
  "nwse": {"frame": 3, "knot": [3, 7]},
  "nesw": {"frame": 4, "knot": [-3, 7]}
}
```

| Field | CSS cursor names |
| --- | --- |
| `ew` | `ew-resize`, `e-resize`, `w-resize`, `col-resize` |
| `ns` | `ns-resize`, `n-resize`, `s-resize`, `row-resize` |
| `nwse` | `nwse-resize`, `nw-resize`, `se-resize` |
| `nesw` | `nesw-resize`, `ne-resize`, `sw-resize` |

Any other cursor, `custom` included, shows the ordinary needle, and so does a
theme without `double`. The change to a double needle waits until a resize
cursor has lasted 60 ms. The way back and a change of direction are immediate.

## A ball that turns

`yarn` names a picture of what lies on the ball, here the gaps between the strands.
The program turns it and lays it over the ball in every frame that says how far the ball is
turned. It covers only pixels in the color of the ball, `#f2705f`, so a paw in front stays whole.

```json
"yarn": {"frame": 7931, "radius": 6.2, "zoom": 5.161}
```

| Field | Meaning |
| --- | --- |
| `frame` | The picture, with its hotspot in the middle. Only its opacity counts |
| `radius` | That of the ball, in pixels at the size in the manifest |
| `zoom` | Image pixels for one of those |

## A kitten that goes to the caret

States with a `stride` are on a line of text. `line` is the outline of kitten and ball
there, seen from the hotspot, in pixels at the size in the manifest. Without it the kitten
stays at the needle.

```json
"line": {"tail": -68.1, "ears": -35.3, "edge": 8, "ball": 2.5, "front": 24.4}
```

| Field | Meaning |
| --- | --- |
| `tail`, `ears` | The left and upper end of the kitten |
| `edge` | The upper edge of the line |
| `ball` | The left end of the ball |
| `front` | How far the ball or its loose end reaches to the right |

Without `stride` a state goes along with the ball from place to place, whatever its legs do.
With one the animation makes the way: a loop covers that many pixels in one round, and its
frames follow the distance instead of the clock. Backwards it plays in reverse. A rule with
`near` ends it only in a pose that one of the `entries` begins with. `"stride": 0` keeps the
kitten in its place, and a state that is no loop can have no other. A goal up to 4 pixels
away is still reached there.

## React to the pointer

Each state plays `count` frames from `first`, holding each for `hold` ticks.
A state whose `then` names itself repeats. Any other state hands over to the
one it names when it ends. The first rule in `on` whose condition holds
interrupts the state at once.

| Condition | Holds when |
| --- | --- |
| `move` with `travel` | The ball is rolling and has covered that many pixels without a pause. With `about`, only if it rolls away from the side the artwork faces |
| `still` with `ms` | The ball has not moved for that long |
| `back` | The ball rolls away from that side |
| `press` | A button went down during the last 0.7 s and nothing has answered it |
| `scroll` | The same for the wheel or a touchpad |
| `keen` | Scrolling has continued for about seven notches in quick succession |
| `calm` with `ms` | No scrolling for that long |
| `quiet` with `ms` | No input at all for that long, at most 30 s |
| `typing` | A key went down during the last 0.7 s, while the kitten is called to the caret |
| `off` with `goal` and `by` | The kitten wants to be at the `caret` or back at the `needle`, and that is at least `by` pixels away. With `about`, only if it is on the other side. With `"line": "same"` only if it is up to 4 pixels above or below, with `"other"` only if it is further |
| `near` with `goal` and `by` | The same, at most `by` pixels away, and it rests. With `about`, only if the kitten has to face the other way there |

A rule names the state to enter in `go`. A loop can be interrupted in any
pose, so `entries` asks for several copies of the next state, stored one after
another. Copy number *e* begins at the pose of frame *e* × count ÷ entries of
the state it leaves. The copy nearest to the visible frame is used. `then`
continues at frame `at` + `step` × *e* of the next state, so a turn can rejoin
the stride where it left it.

Artwork faces right and is mirrored to face left. A state with `flip` changes
the side when it ends. States with `lean` tilt around the hotspot, up to 24°,
while the ball rolls up or down. A loop with `lean` also speeds up and slows
down with the ball, by a third at most. All distances count at the size in
the manifest.

A new condition is a few lines in [playback.rs](../../../src/playback.rs) and needs
no new niri: the protocol already reports every kind of pointer input.

## Settings

The commands write a size to `$XDG_STATE_HOME/mewstep/size` and rename the file
into place. The running kitten looks at it once a second while the pointer is
visible. Zero means ordinary pointers. A damaged file means the default.

[Decision](../../adr/themes/state-graph.md) · [Artwork](../artwork/README.md)
