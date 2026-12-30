# Draw a jointed paper kitten in code

**Accepted and implemented · 2026-12-30. Replaces [the baked Blender body](baked-poses.md).**

The Blender kitten ran stiffly, its legs had too few joints and changing a
pose meant another render. The new direction is a flat paper cut-out with a
white border and cream gaps between the sheets.

## Choice

Describe each pose by joints and thickness, and draw skin, face and yarn
from them with Canvas paths. The head and the ball keep real depth: eyes and
ears move over a sphere as the head turns, and the yarn is shaded per pixel
on a rolling ball. Body and legs are flat.

## Alternatives and costs

Rendering the same joints through Blender gave outlines that overlapped the
code-drawn ones by 96 to 98 %. Flat paper shows no light or volume, which is
what the 3D renderer would have added. Drawing in code shows a change at
once and needs no 3D scene.

Realistic light and shadow would need a 3D model again. The Blender sources
stay in the repository for that. New camera angles have to be posed by hand.

[Artwork pipeline](../../architecture/artwork/README.md) ·
[Pose sheets](../../concept/README.md#the-paper-kitten)
