# Point with a needle and let the kitten follow

**Accepted and implemented · 2026-12-30. Changes [the original
hotspot](compositor.md).**

In the first day of use the kitten got in the way. The hotspot was the
center of a 27 px ball, which hid the target. A recording of the session
showed that correcting the aim by 9 px made the kitten jump up, run, brake
and sit down again. Circles made it reverse and tilt all the time.

## Choice

Separate precision from play. A knitting needle marks the click with its
point and moves only with the pointer. The ball hangs on a thread with
some slack, and the kitten follows the ball. Small motions disappear in the
slack, and a circle becomes a smaller and slower one.

A bare needle with a ball at its end looked like a ballpoint pen. It is now
bamboo, with a scarf still being knitted on it. The scarf swings when the
pointer sets off or stops, so the pointer feels soft while its point stays
exact.

niri moves the needle at once but shows a new picture of the thread one
refresh later. Mewstep therefore draws the thread to where the needle will be
by then, and ties it behind the scarf, which hides the remaining error.

Artwork is stored at 120 frames per second instead of 60, and pictures are
sent in step with the refresh of the screen. On a 100 Hz screen the old
rate held poses for one or two refreshes in turn, which looked like dropped
frames.

## Alternatives and costs

A smaller ball or a dot in its middle would still hide the target. An
arrow, a yarn end, a teardrop and a toy mouse were drawn as well. The needle
was preferred, together with the thread from another sheet. Among six
things to knit, the scarf covers least and stays readable at cursor size.
Letting the needle carry a piece of the thread instead of looking ahead left
a gap whenever the thread was bent.

The kitten trails up to about 90 px behind a fast pointer. The frames grew
from 10 to 14 MB although the default size fell from 96 to 64 px.

[Runtime](../../architecture/pointer/README.md) ·
[Design sheet](../../concept/README.md#the-needle)
