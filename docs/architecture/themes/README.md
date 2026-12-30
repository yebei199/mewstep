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
  "states": {"blink": {"first": 0, "count": 2, "then": {"go": "blink"}}},
  "frames": [[0, 12, 12], [812, 12, 12]]
}
```

| Field | Meaning |
| --- | --- |
| `fps` | Ticks per second |
| `size` | The nominal height on screen. A chosen size scales the artwork by its ratio to this number |
| `density` | Image pixels per logical pixel at that size. Two keeps edges sharp when enlarged |
| `frames` | For each image, its byte offset and its hotspot in image pixels |

Images can have different sizes, up to 1024 pixels a side. Trim them: the
hotspot keeps them aligned. They stay compressed in memory and are decoded
when shown.

## React to the pointer

Each state plays `count` frames from `first`, holding each for `hold` ticks.
A state whose `then` names itself repeats. Any other state hands over to the
one it names when it ends. The first rule in `on` whose condition holds
interrupts the state at once.

| Condition | Holds when |
| --- | --- |
| `move` with `travel` | The pointer is moving and has covered that many pixels without a pause |
| `still` with `ms` | It has not moved for that long |
| `back` | It heads away from the side the artwork faces |
| `press` | A button went down during the last 0.7 s and nothing has answered it |
| `scroll` | The same for the wheel or a touchpad |
| `keen` | Scrolling has continued for about seven notches in quick succession |
| `calm` with `ms` | No scrolling for that long |
| `quiet` with `ms` | No input at all for that long, at most 30 s |

A rule names the state to enter in `go`. A loop can be interrupted in any
pose, so `entries` asks for several copies of the next state, stored one after
another. Copy number *e* begins at the pose of frame *e* × count ÷ entries of
the state it leaves. The copy nearest to the visible frame is used. `then`
continues at frame `at` + `step` × *e* of the next state, so a turn can rejoin
the stride where it left it.

Artwork faces right and is mirrored to face left. A state with `flip` changes
the side when it ends. States with `lean` tilt around the hotspot, up to 24°,
while the pointer moves up or down.

A new condition is a few lines in [playback.rs](../../../src/playback.rs) and needs
no new niri: the protocol already reports every kind of pointer input.

## Settings

The commands write a size to `$XDG_STATE_HOME/mewstep/size` and rename the file
into place. The running kitten looks at it once a second while the pointer is
visible. Zero means ordinary pointers. A damaged file means the default.

[Decision](../../adr/themes/state-graph.md) · [Artwork](../artwork/README.md)
