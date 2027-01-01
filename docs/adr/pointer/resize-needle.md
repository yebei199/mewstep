# Show a double-pointed needle over an edge that can be resized

**Accepted and implemented · 2027-01-01. Adds to [the needle](needle.md).**

The kitten replaces every cursor an application asks for. Over the edge of a
window the ordinary needle therefore gave no sign that a drag would resize
it, or in which direction.

## Choice

The needle grows a second point and lies along the way the edge moves, its
middle at the hotspot. A few even turns of yarn lie around the middle, and
the thread starts there instead of at the scarf. niri already reports the
cursor name, so niri needs no change.

A resize cursor has to last 60 ms before the ordinary needle changes, so that
crossing an edge does not flash. Going back, and going from one direction to
another, happens at once. The pictures are an optional field of the manifest,
and a theme without it keeps its ordinary needle.

## Alternatives and costs

Small yarn signs, cat badges, stitches, tiny kittens beside the needle and a
scarf on the double needle were drawn and rejected. Links and text keep the
ordinary needle on purpose.

The double needle does not swing. Four more pictures are packed. The sign
appears 60 ms after the pointer reaches an edge.

[Runtime](../../architecture/pointer/README.md) ·
[Theme files](../../architecture/themes/README.md)
