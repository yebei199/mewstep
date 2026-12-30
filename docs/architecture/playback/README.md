# Playback

The [manifest](../../../theme/kitten.json) is generated from the table in
[clips.js](../../../art/paper/clips.js). The [player](../../../src/playback.rs)
runs it at 60 ticks per second.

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

States named `a-b` in the manifest are bridges from *a* to *b*. A bridge
finishes before anything else can happen. The longest one on the way to a
run takes 0.4 s. The ball stays on the pointer throughout.

A nudge below 7 px does not start a run. The hug and the juggling need 24 px,
because fingers on a wheel move the mouse. A reversal needs 3 px.

## Cost

Measured with the release build in a nested session at 96 px, in percent of
one CPU core:

| | Kitten | niri, drawing included |
| --- | --- | --- |
| Sitting | 2 % | 1 % |
| Running without a pause | 7 % | 3 % |
| Sleeping | 1 % | 1 % |

The process holds 14 MB, of which 13 MB are the program file with its frames,
shared with the disk cache. It sleeps while the pointer is hidden.

[Player tests](../../../src/tests.rs) ·
[Seam tests](../../../art/paper/clips.test.mjs) ·
[Frame tests](../../../tests/theme.rs) ·
[Clock decision](../../adr/playback/clock.md) ·
[Graph decision](../../adr/themes/state-graph.md)
