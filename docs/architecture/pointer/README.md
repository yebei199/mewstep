# Pointer

## Input to screen

1. niri receives input and moves the pointer. Clicks go to the application at
   once. Nothing waits for the kitten.
2. niri reports motion, buttons, scrolling, gestures, the shape an application
   asks for and whether the pointer is visible. It says that a key was
   pressed, never which one.
3. [The chase](../../../src/chase.rs) moves the ball. It stays put while the
   thread has slack, then follows its place beside the needle like a damped
   weight, and never gets further away than the thread allows. The rolling
   ball leads the kitten from one state of the artwork to the next.
4. [The scarf](../../../src/needle.rs) on the needle swings like a pendulum when
   the pointer speeds up or slows down. Each swing is a frame of its own.
   Over [an edge that can be resized](../../../src/edge.rs) a double-pointed
   needle takes its place, and the thread starts at the yarn wound around it.
   The cursor name has to last 60 ms first.
5. [Mewstep](../../../src/companion.rs) sends two pictures. One shows the thread
   and the kitten with its ball at a fixed place of the screen. The other, on
   top, shows the needle at the pointer.
6. niri moves the needle along with the pointer by itself, so its point is
   never late. The kitten may reach past the edge of the screen.

While something moves, Mewstep asks niri to announce the next refresh and
draws once for each. The [recent path of the pointer](../../../src/trail.rs) and
the time between the last two refreshes tell where the needle will be when the
picture appears, and the thread reaches there. At rest Mewstep draws only when
the pose changes.

While the pointer is hidden or the session is locked, Mewstep sleeps.

## Which pointer is visible?

| Condition | Result |
| --- | --- |
| Application requests a hidden cursor | Nothing is drawn |
| Tablet, lock screen or screenshot UI | niri's usual handling |
| Normal pointer with Mewstep enabled | The kitten replaces the application shape |
| Application asks for a resize cursor | A double-pointed needle in that direction |
| Mewstep disabled | Ordinary client surfaces and named XCursor shapes |

A screen capture that includes the cursor can show the kitten. Selecting
an XCursor theme affects named shapes. Applications that draw a custom
surface still choose its appearance when normal cursors are active.

[Needle decision](../../adr/pointer/needle.md) ·
[Resize needle decision](../../adr/pointer/resize-needle.md) ·
[niri's side](https://github.com/yebei199/niri/blob/mewstep/src/pointer_companion.rs) · [Its tests](https://github.com/yebei199/niri/blob/mewstep/src/tests/pointer_companion.rs) ·
[Protocol](https://github.com/yebei199/niri/blob/mewstep/POINTER-COMPANION.md) ·
[Decision](../../adr/pointer/companion.md)
