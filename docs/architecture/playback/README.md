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

While somebody writes, kitten and ball are on the line in these:

| State | Shows | Leaves for |
| --- | --- | --- |
| wait | Crouched behind the ball with a paw on it. It breathes, blinks and moves its tail within four seconds. 15 poses/s | push to a new place up to 96 px away on the same line, play 1 s after the last key |
| push | Flat on the belly, the shoulder blades rising in turn and the tail stretched out behind. The near forepaw nudges the ball in every round of 39 px, which is one turn of the ball | wait at one of eight places in a round |
| play | Rump up, the near forepaw pats the ball every 0.8 s, and it rocks. 60 poses/s | wait when somebody types, kick after 3.5 s without input |
| kick | On its back, the ball between the forepaws, kicking with the hind feet. Two seconds, 60 poses/s | wait when somebody types, nap after 7.5 s |
| nap | Asleep with its chin on the ball. One breath in four seconds, 15 poses/s | wait when somebody types |

All of them leave for run when the ball goes home to the needle, when the caret is on
another line, and when it is more than 96 px away, or 160 during a push. run leaves for
wait within 80 px of the place at the caret.

Distance drives the push and no clock: each of its 72 frames belongs to 0.54 px of
the way, forwards and backwards, so a paw on the ground stays at its place on the
screen. It ends only in a pose that the way back to waiting begins with. That
leaves up to 2.4 px, which the kitten covers while it crouches. Before the
paws are in place for the crawl, and while they are drawn in again, it does
not move on. [How fast it crawls](../pointer/README.md#while-somebody-writes) is
another matter.

sit and sleep leave for run when the caret calls. The others finish first and
sit down.

States named `a-b` in the manifest are bridges from *a* to *b*. A bridge
finishes before anything else can happen. The longest one on the way to a
run takes 0.4 s. At the needle the ball is the hotspot. On the line that
is a fixed place beside the kitten, and the ball moves ahead of it. Motion here is
that of the hotspot, [which follows the pointer or the caret](../pointer/README.md).

Every frame says how far its ball is turned. When another state begins, the player adds the
difference to the angle on the screen, so the ball goes on from where it was.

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
| Processor time for each | 0.8 ms, 1.8 ms at scale 2 | 2.1 ms, 4.2 ms at scale 2 |
| Pictures per second while it sits | 30 | 33 |
| Processor while it sits | 1.5 %, 2.6 % at scale 2 | 5 % |
| Pictures per second while it plays at the caret | 60 | 66 |
| Processor while it plays there | 2.7 %, 3.3 % at scale 2 | 10 %, for twice the pictures |
| Pictures per second while it sleeps there | 15 | 18 |
| Processor while it sleeps there | 0.7 %, 0.9 % at scale 2 | 5 % |
| Processor time for each refresh while it pushes the ball after the caret | 0.3 ms, 0.6 ms at scale 2 | 2.1 ms, 4.2 ms at scale 2 |
| The same while the thread leads across the screen | 0.7 ms, 1.1 ms at scale 2 | 2.1 ms, 4.2 ms at scale 2 |
| Wake-ups while the pointer is hidden and nobody writes | None | None |
| Memory at the start | 5 MB | 6 MB |
| Memory of its own, at the end | 1.5 MB, 3 MB at scale 2 | 4 MB |

CI runs it on every push and shows the numbers in the summary of the run. It
counts processor time rather than time on the clock, so a busy computer does
not fail it. A core at a low clock or a slow one of a mixed processor can take three
times as long, which does. The limits leave room for slower processors, so they catch work
that doubles, not one that grows by a tenth.

```sh
cargo test --release --test speed -- --nocapture
```

The frames are 23.5 MB of the program file, and the system reads each when it is
first shown. The process starts with 5 MB and holds 10 MB after a minute of
running and resting. Once every pose has been shown it holds all frames. The system
can take back all but its own 1.5 to 3 MB at any time. The program sleeps while the
pointer is hidden, unless the kitten is at the caret.

[Player tests](../../../src/tests.rs) ·
[Seam tests](../../../art/paper/clips.test.ts) ·
[Frame tests](../../../tests/theme.rs) ·
[Clock decision](../../adr/playback/clock.md) ·
[Graph decision](../../adr/themes/state-graph.md)
