# Playback

The [theme manifest](../../../theme/kitten.json) describes the same tiles
that the [player in the fork](https://github.com/yebei199/niri/blob/mewstep/src/animated_cursor/playback.rs) indexes.
Each tile is 72 × 72 pixels. Four tiles per row and 211 rows give a
288 × 15192 pixel atlas. Frame numbers below start at zero.

| Indices | Count | Sequence | Timing |
| --- | ---: | --- | --- |
| 0–191 | 192 | Idle | 60 frames/s |
| 192–287 | 96 | Sleep | 30 frames/s |
| 288–391 | 104 | Lie down | Reverse at 4× speed to rise |
| 392–455 | 64 | Sit | Reverse at 3× speed to stand |
| 456–519 | 64 | Bat a paw | One pass per press |
| 520–539 | 20 | Start and brake | Ten paired views |
| 540–587 | 48 | Run | 400 ms per stride |
| 588–843 | 256 | Turn | Eight entry phases, 32 frames each |

## Timing and input

The theme runs at 120 ticks per second. Idle
holds a pose for two ticks and sleep holds it for four. The other clips
normally advance every tick. At 100 Hz a stride takes about 40 screen
refreshes. At 120 Hz it takes 48. Both cover 400 ms.

After 14 ticks without input, the player brakes toward a stride boundary.
After 378 ticks of quiet it can leave idle and lie down. Movement during
descent reverses the pose partway through. Small opposite motions
accumulate before a turn, so a jittering pointer need not reverse the gait.
The timer accounts for the output refresh interval where available.

## Memory

Decoding to premultiplied RGBA needs 17,501,184 bytes for the atlas.
A live tile uses 20,736 bytes and the dot uses 400 bytes. These figures
exclude PNG decoding scratch space, renderer textures and the previous
theme during a reload. A size override scales the tile at draw time.

[Timing and interaction tests](https://github.com/yebei199/niri/blob/mewstep/src/animated_cursor/tests.rs) ·
[Atlas test](../../../tests/theme.rs) ·
[Clock decision](../../adr/playback/clock.md)
