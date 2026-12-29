# Load replaceable themes from data files

**Accepted · 2026-12-29. Implemented on the experimental niri branch.**

The original integration embeds the kitten in the compositor. It can
switch to ordinary pointers and change size while running, but replacing
its artwork requires another compositor binary. A theme author should
be able to publish new artwork without maintaining a compositor fork.

## Choice

Keep the renderer and clock in niri. Put the frame counts, timing,
hotspot and a matching square-tile atlas in a JSON and PNG pair. Mewstep
is the first interactive theme. A simple loop needs only a few fields.
The compositor watches the two files together with its configuration,
validates the replacement and keeps the active configuration on error.

## Alternatives and costs

Embedding the PNG makes one build self-contained and gives a predictable
fallback. That integration remains the default package for niri 26.04.
The external loader on the 26.12 fork replaces the embedded artwork
path only for users who select that build.

Executing arbitrary theme scripts would offer more freedom but would
also run third-party logic inside the compositor. The data format limits
themes to loops and one defined movement cycle. Adding a new kind of
interaction still requires renderer work.

The JSON and PNG are separate files. For a coordinated update, install
both under a fresh basename and switch the configuration after writing
them. Replacing both in place can briefly expose a mixed pair.

[Runtime compatibility](../../architecture/themes/README.md) ·
[Compositor integration](../pointer/compositor.md)
