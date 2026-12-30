# Pointer

## Input to screen

1. niri receives input and moves the pointer. Clicks go to the application at
   once. Nothing waits for the kitten.
2. niri reports motion, buttons, scrolling, gestures, the shape an application
   asks for and whether the pointer is visible. It says that a key was
   pressed, never which one.
3. [Mewstep](../../../src/companion.rs) walks the states of the artwork, picks a
   frame, a side and a tilt, draws it and sends the picture with its position
   next to the hotspot.
4. niri keeps the picture attached to the pointer as it moves. The ball marks
   the hotspot, so the kitten can reach past the edge of the screen while the
   ball stays visible.

While the pointer is hidden or the session is locked, Mewstep sleeps.

## Which pointer is visible?

| Condition | Result |
| --- | --- |
| Application requests a hidden cursor | Nothing is drawn |
| Tablet, lock screen or screenshot UI | niri's usual handling |
| Normal pointer with Mewstep enabled | The kitten replaces the application shape |
| Mewstep disabled | Ordinary client surfaces and named XCursor shapes |

A screen capture that includes the cursor can show the kitten. Selecting
an XCursor theme affects named shapes. Applications that draw a custom
surface still choose its appearance when normal cursors are active.

[niri's side](https://github.com/yebei199/niri/blob/mewstep/src/pointer_companion.rs) · [Its tests](https://github.com/yebei199/niri/blob/mewstep/src/tests/pointer_companion.rs) ·
[Protocol](https://github.com/yebei199/niri/blob/mewstep/POINTER-COMPANION.md) ·
[Decision](../../adr/pointer/companion.md)
