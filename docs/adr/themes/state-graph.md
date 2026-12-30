# Describe behavior as a state graph next to the artwork

**Accepted and implemented · 2026-12-30.**

The first format fixed the order of sleep, sit, run, turn and slap in code.
Every transition was a special case.

## Choice

The manifest lists states and the conditions that lead from one to another:
motion, rest, reversal, clicks and scrolling. The player evaluates them on
its clock and knows no kitten. The table that generates the states sits next
to the poses.

Any pose can be interrupted, so each transition is stored several times,
starting from different poses. The player picks the nearest. Mirroring, tilt
and size are computed when a frame is drawn, which avoids storing a set of
frames for each of them.

## Alternatives and costs

Drawing the joints live would give perfectly continuous motion. The skin,
the gaps and the border need blurs and masks from a browser canvas, which
would have to be rebuilt in the player.

The stored transitions make 2009 frames. As trimmed 32-color PNGs they take
10 MB inside the program. One frame is decoded for each pose shown.

[Format](../../architecture/themes/README.md) ·
[States of the kitten](../../architecture/playback/README.md)
