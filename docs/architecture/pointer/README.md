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

## While somebody types

[The fade](../../../src/fade.rs) counts the key presses. Three, each within a
second of the one before, are typing. The picture of the thread and the kitten
then turns to 0.3 opacity in 0.2 s, drawn once for each refresh. The needle
stays opaque, and the kitten does not notice the keys. A button, a scroll or
more than 3 px of motion from where the pointer was at the last key press
brings it back in 0.12 s. There is no timeout.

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

[Needle decision](../../adr/pointer/needle.md) ·
[Typing decision](../../adr/pointer/typing.md) ·
[niri's side](https://github.com/yebei199/niri/blob/mewstep/src/pointer_companion.rs) · [Its tests](https://github.com/yebei199/niri/blob/mewstep/src/tests/pointer_companion.rs) ·
[Protocol](https://github.com/yebei199/niri/blob/mewstep/POINTER-COMPANION.md) ·
[Decision](../../adr/pointer/companion.md)
