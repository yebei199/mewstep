# Load replaceable themes from data files

**Replaced by [a program outside the compositor](../pointer/companion.md) on
2026-12-30.**

Version 0.1.0 embedded the kitten in the compositor. It could
switch to ordinary pointers and change size while running, but replacing
its artwork required another compositor binary. A theme author should
be able to publish new artwork without maintaining a compositor fork.

## Choice

Keep the renderer and clock in niri. Put the frame counts, timing,
hotspot and a matching square-tile atlas in a JSON and PNG pair. Mewstep
is the first interactive theme. A simple loop needs only a few fields.
The compositor watches the two files together with its configuration,
validates the replacement and keeps the active configuration on error.

## Alternatives and costs

Embedding the PNG makes one build self-contained and gives a predictable
fallback. Keeping it beside the loader meant two copies of the player and
two definitions of the frame layout, with nothing to catch a fix applied to
one of them. The embedded copy was removed after both players returned the
same frame, direction, position and deadline for 4.5 million random samples.
What remains is one commit series on a niri fork, which has to be rebased
and tested for every niri upgrade.

Executing arbitrary theme scripts would offer more freedom but would
also run third-party logic inside the compositor. The data format limits
themes to loops and one defined movement cycle. Adding a new kind of
interaction still requires renderer work.

The JSON and PNG are separate files. For a coordinated update, install
both under a fresh basename and switch the configuration after writing
them. Replacing both in place can briefly expose a mixed pair.

[Runtime compatibility](../../architecture/themes/README.md) ·
[Compositor integration](../pointer/compositor.md)
