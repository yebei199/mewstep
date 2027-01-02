# Runtime and build guide

Mewstep turns a jointed paper kitten into an animated cursor. Three parts
share the work:

| Part | Runs | Does |
| --- | --- | --- |
| [Artwork tools](../../art/README.md), TypeScript | Only when the artwork changes | Draw every pose ahead of time and write down which movement may follow which |
| [The kitten](../../src/main.rs), Rust | During the whole session | Moves the ball, decides what the kitten does, then picks and places a finished frame. Only the thread and the strands of the ball are drawn live |
| [The niri fork](https://github.com/yebei199/niri/tree/mewstep), another repository | It is the compositor | Reports the pointer and shows the pictures it gets back. It knows nothing about cats |

The first two meet in the [theme](themes/README.md): a manifest and a file of
frames, which are built into the program. The last two talk over
[a socket](https://github.com/yebei199/niri/blob/mewstep/POINTER-COMPANION.md).

## Where to look

| Area | Start here |
| --- | --- |
| [Pointer](pointer/README.md) | Where does a click land? What happens when an application hides the pointer? |
| [Artwork](artwork/README.md) | Which sources define the joints, the drawing and the frames? |
| [Playback](playback/README.md) | Which states does the kitten have and what leads from one to another? |
| [Artwork files and settings](themes/README.md) | How is a theme described? Where is the chosen size kept? |

| To change | Edit |
| --- | --- |
| How the ball and the thread move | [chase.rs](../../src/chase.rs) |
| What counts as writing | [writing.rs](../../src/writing.rs) |
| Where kitten and ball are on a line | [perch.rs](../../src/perch.rs) |
| How it gets there and back, and how fast it crawls | [outing.rs](../../src/outing.rs) |
| How the crawl looks | [crawl.ts](../../art/paper/crawl.ts) |
| What the kitten does with the ball in a pause | [games.ts](../../art/paper/games.ts) |
| How the scarf swings | [needle.rs](../../src/needle.rs) |
| Which movement follows which, and when | [clips.ts](../../art/paper/clips.ts) |
| What such a rule can react to | [playback.rs](../../src/playback.rs), [graph.rs](../../src/graph.rs) |
| How a frame is scaled, tilted and mirrored | [theme.rs](../../src/theme.rs) |
| How the thread looks | [thread.rs](../../src/thread.rs) |
| How the strands get onto the ball | [yarn.rs](../../src/yarn.rs) |
| Where the pointer is expected at the next refresh | [trail.rs](../../src/trail.rs) |
| What is said to niri, and when to draw | [companion.rs](../../src/companion.rs) |
| Which pictures niri gets, and in which layer | [layers.rs](../../src/layers.rs) |
| How the chosen size is kept | [settings.rs](../../src/settings.rs) |

[Decisions](../adr/README.md) · [Changes](../changelog/README.md) · [Design archive](../README.md)
