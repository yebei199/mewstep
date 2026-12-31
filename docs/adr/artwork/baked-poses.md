# Bake a rigged body and draw the face separately

**Replaced by [the jointed paper kitten](paper-joints.md) on 2026-12-30.
The sources described here are [in the history](https://github.com/yebei199/mewstep/tree/c276d659fdf9660b14cde68383861b69bbbdf4d0/art).**

The [early long-haired design](../../concept/unicat-sheet.webp) reads well at
portrait size. At cursor size the paws overlap, the whiskers disappear
and a narrow white chin can read as a frown. During a turn the near and
far paws must change their order without sliding through each other.

## Choice

Use Blender for the skeleton, joint motion, camera and occlusion. Export
the projected head pose with each body frame. Draw the face and whiskers
in that coordinate system, with amber eyes and the white patch starting
on the chest. Bake the combined frames before distribution.

## Alternatives and costs

A single flat drawing was easy to reshape but could not describe the
depth changes of a turn. A fully shaded miniature model preserved depth
but lost the facial details that matter at 72 pixels. A live 3D renderer
would also put the model and lighting pipeline on the desktop.

Baking fixes the available views and expressions. Increasing the display
size scales the existing pixels. A new expression requires rebuilding the
artwork. The editable source is the generator and portrait code. Manual
edits to a generated Blender file disappear on regeneration.

[Artwork pipeline](../../architecture/artwork/README.md) ·
[Concept gallery](../../concept/README.md)
