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

Kitten and ball go to a place at the caret together, and back to the needle.

1. [Writing](../../../src/writing.rs) begins with six keys within three seconds
   while the caret is on one line. Places that last less than 80 ms do not count.
   It ends with the caret, with the use of the mouse beyond a tremble of 12 px, or
   30 s after the last key.
2. [The perch](../../../src/perch.rs) is the place on the line. It moves only once
   the caret is 64 px ahead of it or 24 px behind, and when the caret has rested
   for 0.8 s and is more than 9 px away. While the kitten crawls, and at the first
   letter after a pause of 1.1 s, the perch goes along with the caret.
3. [The outing](../../../src/outing.rs) takes kitten and ball there and back. They are
   pulled like the ball at the needle, so a long way takes hardly longer than a short one: one
   second, and less than two from another screen. Up to 96 px on the same line
   it crawls instead, and then [its legs make the way](../playback/README.md). It
   crawls at 2.2 times the way left per second, at least 40 and at most 200 px/s.
   Behind somebody who types seven letters a second it stays about three letters
   behind and crawls on until they pause. On the way home the needle may move on, and
   once the ball is near its place it follows the thread as usual.
4. Kitten and ball get a picture of their own, below the thread and the needle. At the
   caret it is marked `"shown": "caret"`, and niri shows it even if the pointer is
   hidden. The other two are taken away as long as somebody writes. Any use of the mouse
   brings them back without waiting for the next refresh, a tremble included. Then they
   stay until the first key after a second at rest. Across the screen the thread comes
   in six strips side by side, because one picture would be mostly empty and a megabyte or
   more in every refresh. niri also offers `always`, for a kitten on its own. Nothing uses it yet.

| Where the caret is | Where kitten and ball are |
| --- | --- |
| Anywhere else | The ball ends at the caret, the kitten is behind it, nothing is below the upper edge of the line |
| Near the left edge of the screen | Tail at the edge, ball ahead of the text, which comes to it |
| Less than 290 px above the lower edge | 6 px further left, the kitten even past the edge, with the whole ball in sight. Candidates open above the line there |
| There, and less than 540 px from the right edge | They wait 540 px from that edge, because the candidates move to the left |
| Too close to the upper edge for its ears | Not at all |

On the way to a low line a run does not cross the place of the candidates. From higher
up it leads around their left corner, from beside them below the line, which is out of
sight on the last line of a screen. Either way the kitten turns round on their left and
comes to its place from there. A run along one and
the same line is direct: nothing has been typed in the new place yet.

The edges are those of a screen the pointer has been on. niri does not say which
screen the caret is on.

## Pictures in step

While something moves, Mewstep asks niri to announce the next refresh and
draws once for each. The [recent path of the pointer](../../../src/trail.rs) and
the time between the last two refreshes tell where the needle will be when the
picture appears, and the thread reaches there. At rest Mewstep draws only when
the pose changes.

While the pointer is hidden or the session is locked, Mewstep sleeps, unless the
kitten is at the caret.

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
[Decision to play on the line](../../adr/pointer/lie-on-the-line.md) ·
[niri's side](https://github.com/yebei199/niri/blob/mewstep/src/pointer_companion.rs) · [Its tests](https://github.com/yebei199/niri/blob/mewstep/src/tests/pointer_companion.rs) ·
[Protocol](https://github.com/yebei199/niri/blob/mewstep/POINTER-COMPANION.md) ·
[Decision](../../adr/pointer/companion.md)
