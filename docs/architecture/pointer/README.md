# Pointer

## Input to screen

1. niri receives input and moves the pointer. Clicks go to the application at
   once. Nothing waits for the kitten.
2. niri reports motion, buttons, scrolling, gestures, the shape an application
   asks for, whether the pointer is visible and where the text caret is. It says
   that a key was pressed, never which one.
3. [The chase](../../../src/chase.rs) moves the ball. It stays put while the
   thread has slack, then follows its place beside the needle like a damped
   weight, and never gets further away than the thread allows. The rolling
   ball leads the kitten from one state of the artwork to the next.
4. [The scarf](../../../src/needle.rs) on the needle swings like a pendulum when
   the pointer speeds up or slows down. Each swing is a frame of its own.
   Over [an edge that can be resized](../../../src/edge.rs) a double-pointed
   needle takes its place, and the thread starts at the yarn wound around it.
   The cursor name has to last 60 ms first.
5. [Mewstep](../../../src/companion.rs) sends [two pictures](../../../src/layers.rs). One shows the thread
   and the kitten with its ball at a fixed place of the screen. The other, on
   top, shows the needle at the pointer.
6. niri moves the needle along with the pointer by itself, so its point is
   never late. The kitten may reach past the edge of the screen.

## While somebody writes

The kitten runs after a goal: its ball, or a place at the caret.

1. [Writing](../../../src/writing.rs) begins with six keys within three seconds
   while the caret is on one line. Places that last less than 80 ms do not count.
   It ends with the caret, with the use of the mouse beyond a tremble of 12 px, or
   30 s after the last key.
2. [The perch](../../../src/perch.rs) is the place on the line. It moves only once
   the caret is 64 px ahead of it or 24 px behind, and when the caret has rested
   for 0.8 s.
3. [The outing](../../../src/outing.rs) takes the kitten there and back. It is
   pulled like the ball, so a long way takes hardly longer than a short one: one
   second, and less than two from another screen.
4. The kitten gets a picture of its own below the yarn. At the caret it is
   marked `"shown": "caret"`, and niri shows it even if the pointer is hidden.
   niri also offers `always`, for a kitten on its own. Nothing uses it yet.

| Where the caret is | How the kitten lies |
| --- | --- |
| Anywhere else | Head above the caret, nothing below the upper edge of the line |
| Near the left edge of the screen | Tail at the edge, head ahead of the text, which comes to it |
| Less than 290 px above the lower edge | Left of the caret, even past the edge, with the whole head in sight. Candidates open above the line there |
| There, and less than 540 px from the right edge | It waits 540 px from that edge, because the candidates move to the left |
| Too close to the upper edge for its ears | Not at all |

The edges are those of a screen the pointer has been on. niri does not say which
screen the caret is on.

## Pictures in step

While something moves, Mewstep asks niri to announce the next refresh and
draws once for each. The [recent path of the pointer](../../../src/trail.rs) and
the time between the last two refreshes tell where the needle will be when the
picture appears, and the thread reaches there. At rest Mewstep draws only when
the pose changes.

While the pointer is hidden or the session is locked, Mewstep sleeps, unless the
kitten lies at the caret.

## Which pointer is visible?

| Condition | Result |
| --- | --- |
| Application requests a hidden cursor | Nothing is drawn, except the kitten of somebody who writes |
| Tablet, lock screen or screenshot UI | niri's usual handling |
| Normal pointer with Mewstep enabled | The kitten replaces the application shape |
| Application asks for a resize cursor | A double-pointed needle in that direction |
| Mewstep disabled | Ordinary client surfaces and named XCursor shapes |

A screen capture that includes the cursor can show the kitten. Selecting
an XCursor theme affects named shapes. Applications that draw a custom
surface still choose its appearance when normal cursors are active.

[Needle decision](../../adr/pointer/needle.md) ·
[Resize needle decision](../../adr/pointer/resize-needle.md) ·
[Decision to lie on the line](../../adr/pointer/lie-on-the-line.md) ·
[niri's side](https://github.com/yebei199/niri/blob/mewstep/src/pointer_companion.rs) · [Its tests](https://github.com/yebei199/niri/blob/mewstep/src/tests/pointer_companion.rs) ·
[Protocol](https://github.com/yebei199/niri/blob/mewstep/POINTER-COMPANION.md) ·
[Decision](../../adr/pointer/companion.md)
