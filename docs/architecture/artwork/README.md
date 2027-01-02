# Artwork

| Stage | Source | Result |
| --- | --- | --- |
| Joints | [skeleton.ts](../../../art/paper/skeleton.ts) | Names, counts and types shared by the stages below |
| Poses | [poses.ts](../../../art/paper/poses.ts), [run-keys.ts](../../../art/paper/run-keys.ts) | Joints, thickness, paws and chest for each key pose |
| Movement | [motion.ts](../../../art/paper/motion.ts), [moves.ts](../../../art/paper/moves.ts) | Poses in time, and the bridges between them |
| States | [clips.ts](../../../art/paper/clips.ts) | Numbered frames and the state graph |
| Drawing | [draw.ts](../../../art/paper/draw.ts) | One picture per frame |
| Yarn | [ball.ts](../../../art/paper/ball.ts) | The wound ball and its loose end |
| Needle | [needle.ts](../../../art/paper/needle.ts) | The last 77 frames: one for each swing of the scarf, then the double-pointed needle in four directions |
| Trimming | [sheet.ts](../../../art/paper/sheet.ts) | Each frame cut to its visible part, in the browser |
| Packaging | [pack.ts](../../../art/paper/pack.ts) | [Manifest](../../../theme/kitten.json) and `theme/kitten.frames` |

All limbs are swept along their joints into one skin, whose seams are then
rounded. A limb in front leaves a slim cream gap, made by shifting its own
outline. The white border is the grown silhouette. Whiskers are cream over
fur and dark outside it.

A bridge takes the pose and speed at its start and the moving target at its
end. The difference fades without a jerk, soonest for the head and last for
the tip of the tail.

A frame shows the kitten with its ball, the kitten alone or the ball alone. The
fixed point of a picture is the middle of the ball, and for a kitten alone its
own middle, around which it turns.

The ball is a sphere wound with two bundles of thick strands and turns with
the frame's `spin`. Its loose end does not turn. One number of the frame,
`loose`, shapes it: 1 lies curled on the ground ahead of the ball, 0 is drawn
in and -1 trails behind in a wave. Bridges blend it like the joints, and the
same test covers their seams.

The thread hangs and swings, so [the program](../../../src/thread.rs) draws it.

[Rebuild commands](../../../art/README.md) ·
[Decision](../../adr/artwork/paper-joints.md)
