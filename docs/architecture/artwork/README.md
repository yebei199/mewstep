# Artwork

| Stage | Source | Result |
| --- | --- | --- |
| Joints | [skeleton.ts](../../../art/paper/skeleton.ts) | Names, counts and types shared by the stages below |
| Poses | [poses.ts](../../../art/paper/poses.ts), [run-keys.ts](../../../art/paper/run-keys.ts) | Joints, thickness, paws and chest for each key pose |
| Movement | [motion.ts](../../../art/paper/motion.ts), [moves.ts](../../../art/paper/moves.ts), [crawl.ts](../../../art/paper/crawl.ts), [games.ts](../../../art/paper/games.ts) | Poses in time and the bridges between them, the legs of the crawl, and the games with the ball on a line |
| States | [clips.ts](../../../art/paper/clips.ts) | Numbered frames and the state graph |
| Drawing | [draw.ts](../../../art/paper/draw.ts) | One picture per frame |
| Yarn | [ball.ts](../../../art/paper/ball.ts) | The wound ball and its loose end |
| Needle | [needle.ts](../../../art/paper/needle.ts) | 77 frames after those of the kitten: one for each swing of the scarf, then the double-pointed needle in four directions. The very last picture is the gaps between the strands of the ball |
| Trimming | [sheet.ts](../../../art/paper/sheet.ts) | Each frame cut to its visible part, in the browser |
| Packaging | [pack.ts](../../../art/paper/pack.ts) | [Manifest](../../../theme/kitten.json) and `theme/kitten.frames` |

All limbs are swept along their joints into one skin, whose seams are then
rounded. A limb in front leaves a slim cream gap, made by shifting its own
outline. The white border is the grown silhouette. Whiskers are cream over
fur and dark outside it.

A bridge takes the pose and speed at its start and the moving target at its
end. The difference fades without a jerk, soonest for the head and last for
the tip of the tail.

The crawl is not traced but computed. Each paw is down for 64 % of a round and moves
back under the body exactly as fast as the kitten moves on. Knees and elbows follow
from there. A round is as long as the circumference of the ball, which turns once in it.

The fixed point of a picture is the origin of the drawing. At the needle the ball is there.
On a line of text the ball is a joint like the others, `yarn`, so bridges can carry it from
its place between the paws to the chest and under the chin.

The ball is a sphere wound with two bundles of thick strands. The frames show only
a disc of its color. [The program](../../../src/yarn.rs) lays the gaps between the
strands over it, turned to the angle it needs, where the disc is not hidden by a paw. It
finds the disc by its color, which nothing else near it has. The frame's `spin` says how far the
movement turns the ball. Its loose end is drawn into the frame and does not turn. One number
of the frame, `loose`, shapes it: 1 lies curled on the ground ahead of the ball, 0 is drawn
in and -1 trails behind in a wave. Bridges blend it like the joints, and the
same test covers their seams.

The thread hangs and swings, so [the program](../../../src/thread.rs) draws it.

[Rebuild commands](../../../art/README.md) ·
[Decision](../../adr/artwork/paper-joints.md)
