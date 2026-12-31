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

Realistic light and shadow would need a 3D model again. New camera angles have
to be posed by hand.

The Blender sources first stayed in the repository for a return to 3D. They were
removed on 2026-12-31: nothing read their output, yet they had to pass every
check and follow every upgrade. [The last commit that has them](https://github.com/yebei199/mewstep/tree/c276d659fdf9660b14cde68383861b69bbbdf4d0/art)
is the place to start from. Whoever does will have to adapt them to the Blender
and the packages of that day.

[Artwork pipeline](../../architecture/artwork/README.md) ·
[Pose sheets](../../concept/README.md#the-paper-kitten)
