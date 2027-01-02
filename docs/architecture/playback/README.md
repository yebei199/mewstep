# Playback

The [manifest](../../../theme/kitten.json) is generated from the table in
[clips.ts](../../../art/paper/clips.ts). The [player](../../../src/playback.rs)
runs it at 120 ticks per second.

| State | Shows | Leaves for |
| --- | --- | --- |
| sit | Look around, blink, wag. Six seconds per round at 30 poses/s | run, pat, hug. Sleep after 10 s without input |
| run | One stride in 0.4 s, tilted with the pointer | turn on reversal, brake after 110 ms without motion |
| turn | Eight phases, 0.25 s each | run, mirrored |
| brake, settle | Front paws brace, then sit down | sit. Motion, click and scroll interrupt settling |
| pat, unpat | Raise a paw, slap the ball, take it back | sit |
| hug | Paw at the ball with alternating hands | back while scrolling goes on, sit after 0.8 s without |
| back | Juggle with four feet | sit after 0.9 s without scrolling |
| sleep | One breath in four seconds at 15 poses/s | run on motion, sit on a click, hug on scrolling |

While somebody writes, the kitten is without its ball in these:

| State | Shows | Leaves for |
| --- | --- | --- |
| dash | The run without the ball | lie within 80 px of its place at the caret, sit as far from a resting ball, run once it has caught a rolling one, turn |
| lie | A loaf with its tail curled along its side. It breathes and blinks, an ear twitches, the tip of the tail opens, all within eight seconds. 15 poses/s | shuffle to a new place up to 96 px away without standing up, dash to one further away or to the ball |
| yarn, roll | The ball alone, at rest and rolling | each other, with the rules of sit and run |

sit and sleep leave for dash when the caret calls. The others finish first and
sit down. Two players walk the graph then, one for the kitten and one for the
ball. They become one again in sit or run.

States named `a-b` in the manifest are bridges from *a* to *b*. A bridge
finishes before anything else can happen. The longest one on the way to a
run takes 0.4 s. The ball stays at the hotspot while the kitten has it. Motion here is
that of the ball, [which follows the pointer](../pointer/README.md).

A nudge below 7 px does not start a run. The hug and the juggling need 24 px,
because fingers on a wheel move the mouse. So does a reversal.

## Cost

Measured with the release build in a nested session at 64 px and 100 refreshes
per second, in percent of one CPU core:

| | Kitten | niri, drawing included |
| --- | --- | --- |
| Sitting | 1 % | 1 % |
| Running in circles without a pause | 9 % | 5 % |

[The speed test](../../../tests/speed.rs) runs the release build in front of an
imitation of a 240 Hz screen and a mouse that never rests. A refresh lasts
4.2 ms there. On a 2025 desktop:

| | Measured | Limit of the test |
| --- | --- | --- |
| Refreshes with a new picture while it runs | All | All |
| Processor time for each | 1.0 ms, 1.9 ms at scale 2 | 2.1 ms, 4.2 ms at scale 2 |
| Pictures per second while it sits | 30 | 33 |
| Processor while it sits | 1.5 %, 2.6 % at scale 2 | 5 % |
| Pictures per second while it lies at the caret | 15 | 18 |
| Processor while it lies there | 0.5 %, 0.8 % at scale 2 | 5 % |
| Wake-ups while the pointer is hidden and nobody writes | None | None |
| Memory at the start | 4 MB | 6 MB |
| Memory of its own, at the end | 1.4 MB | 4 MB |

CI runs it on every push and shows the numbers in the summary of the run. It
counts processor time rather than time on the clock, so a busy computer does
not fail it. The limits leave room for slower processors, so they catch work
that doubles, not one that grows by a tenth.

```sh
cargo test --release --test speed -- --nocapture
```

The frames are 20 MB of the program file, and the system reads each when it is
first shown. The process starts with 4 MB and holds 8 MB after a minute of
running and resting. Once every pose has been shown it holds all frames. The system
can take back all but its own 1.4 MB at any time. The program sleeps while the
pointer is hidden, unless the kitten lies at the caret.

[Player tests](../../../src/tests.rs) ·
[Seam tests](../../../art/paper/clips.test.ts) ·
[Frame tests](../../../tests/theme.rs) ·
[Clock decision](../../adr/playback/clock.md) ·
[Graph decision](../../adr/themes/state-graph.md)
