# Artwork

| Stage | Source | Result |
| --- | --- | --- |
| Poses | [poses.js](../../../art/paper/poses.js), [run-keys.js](../../../art/paper/run-keys.js) | Joints, thickness, paws and chest for each key pose |
| Movement | [clips.js](../../../art/paper/clips.js) | Numbered frames, bridges between states and the state graph |
| Drawing | [draw.js](../../../art/paper/draw.js) | One picture per frame |
| Needle | [needle.js](../../../art/paper/needle.js) | The last 73 frames, one for each swing of the scarf |
| Packaging | [pack.mjs](../../../art/paper/pack.mjs) | [Manifest](../../../theme/kitten.json) and `theme/kitten.frames` |

All limbs are swept along their joints into one skin, whose seams are then
rounded. A limb in front leaves a slim cream gap, made by shifting its own
outline. The white border is the grown silhouette. Whiskers are cream over
fur and dark outside it.

A bridge takes the pose and speed at its start and the moving target at its
end. The difference fades without a jerk, soonest for the head and last for
the tip of the tail.

The thread hangs and swings, so [the program](../../../src/thread.rs) draws it.

[Rebuild commands](../../../art/README.md) ·
[Decision](../../adr/artwork/paper-joints.md)
