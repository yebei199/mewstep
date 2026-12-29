# Pointer

## Input to screen

1. niri receives relative or absolute pointer motion. The horizontal
   displacement tells the player which way to face. A button press
   starts the paw animation.
2. The player samples a pose and a facing direction. The renderer
   mirrors pixels for leftward motion and places the pose relative
   to the logical pointer.
3. The 10 px dot stays centered on the hotspot. The kitten can slide to
   the opposite side during a turn. Near an edge its image is clamped
   inside the output. The pointer coordinates sent to clients stay fixed
   throughout this adjustment.
4. The adapter updates the image buffer when the pose or direction changes.
   A calloop timer queues a redraw for the output under the pointer.

## Which pointer is visible?

| Condition | Result |
| --- | --- |
| Application requests a hidden cursor | Nothing is drawn |
| Tablet, lock screen or screenshot UI | niri's usual handling |
| Normal pointer with Mewstep enabled | Kitten and dot replace the application shape |
| Mewstep disabled | Ordinary client surfaces and named XCursor shapes |

A screen capture that includes the cursor can show the kitten. Selecting
an XCursor theme affects named shapes. Applications that draw a custom
surface still choose its appearance when normal cursors are active.

[Renderer](https://github.com/yebei199/niri/blob/mewstep/src/animated_cursor.rs) · [Visibility tests](https://github.com/yebei199/niri/blob/mewstep/src/tests/animated_cursor.rs) ·
[Integration decision](../../adr/pointer/compositor.md)
