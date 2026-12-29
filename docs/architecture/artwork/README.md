# Artwork

The [concept studies](../../concept/README.md) show the visual references.
The build starts from the source files below. It needs no saved Blender scene
or original photographs.

| Stage | Input | Result |
| --- | --- | --- |
| Rig | [kit.py](../../../art/kit.py) with Blender and Rigify | Editable mesh, bones, constraints, camera and keyframes in `target/kit/kit.blend` |
| Pose rendering | [sheets.py](../../../art/sheets.py) | Body views, depth ordering and projected head motion |
| Face | [portrait.js](../../../art/portrait.js) and [expression.js](../../../art/expression.js) | Head, eyes and whiskers aligned to the projected pose |
| Packaging | [native.mjs](../../../art/native.mjs) | [72 px frame atlas](../../../src/cat/kitten.png) |

The web preview can move the eyes continuously. The native image contains
the expressions baked into its frames. Opening the Blender scene shows
the underlying model before the flat portrait pass.

To change a joint, edit the rig generator. To change the eyes, edit the
portrait and expression code. Rebuild the frame atlas and verify its
[layout](../playback/README.md) before distributing it.

[Rebuild commands and dependencies](../../../art/README.md) ·
[Rendering decision](../../adr/artwork/baked-poses.md)
