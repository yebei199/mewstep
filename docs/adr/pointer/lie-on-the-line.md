# Play on the line that is being written

**Accepted and implemented · 2027-01-02. Adds to [the chase](needle.md).**

While somebody types, the mouse rests and the kitten had nothing to do. It sat
beside a pointer nobody looked at, or vanished with it.

## Choice

The kitten has a second goal besides the needle: the text caret, which the niri
fork now reports. After six keys within three seconds, with the caret on one
line, it runs there with its ball and crouches behind it, over the text already
written. Everything stays above the upper edge of the line and to the left of the
caret, the ball in front.

What it does there tells how the writing goes:

| The user | The kitten |
| --- | --- |
| types | Crawls along on its belly and nudges the ball with a forepaw. Until the caret is 64 px ahead it crouches with a paw on the ball |
| has paused for 1 s | Puts its rump up and pats the ball, which rocks in its place |
| for 3.5 s | Rolls onto its back, hugs the ball and kicks it |
| for 7.5 s | Sleeps with its chin on the ball, for the rest of the 30 s until writing ends |
| types on | Is behind the ball again within half a second and then catches up with the text |

- The legs make the way, and the ball rolls exactly as far as it moves. Somebody
  who types on has the ball rolling a few letters behind the caret. Deleted
  letters make it crawl backwards. More than 96 px, or 160 once it crawls, is a
  run. So is another line, even one row away, which looks like a leap.
- The needle and its thread are hidden while somebody writes. They are back with
  the next picture after the mouse moves, clicks or scrolls, whatever the kitten
  does. A tremble of up to 12 px shows them and does not end the writing. They
  hide again at the first letter after a second at rest. The thread always leads to the
  ball, across the screen if it must: with a loose end it looked torn.
- More motion of the mouse, a click, scrolling, a lost caret or 30 seconds without
  a key end the writing. Then the ball rolls home to the needle with the kitten
  after it. If the pointer is hidden by then, they
  disappear like the pointer.
- A caret counts once it has stood for 80 ms, because terminals report places
  that last a frame or two.
- Less than 290 px above the lower edge of the screen, candidates of an input
  method may open above the line. There kitten and ball stay to the left of them, the
  kitten past the edge of the screen if it must. Near the right edge the candidates move
  to the left, so the ball waits 540 px from that edge until the next line. A run
  from somewhere else leads around the place of the candidates. niri does not
  say where they are. The numbers are for eight rows in Rime: 256 px high and up to
  530 wide, plus a row for the typed letters in applications that do not show them.
- At the left edge of the screen the tail is at the edge, and the text
  comes to the ball. The kitten stays away from a line that leaves no room for its ears.

niri shows the picture of kitten and ball as long as there is a caret, even if the
pointer is hidden. A theme without these states keeps its kitten at the needle.

## Why this way

At first the kitten left its ball at the needle and lay down at the caret like a
loaf. That was calm and little more: the ball, which is its whole character, was
out of sight, and a pause looked the same as work. Of three games with the ball the
user chose all three, one after the other. Each takes long enough to be seen in an
ordinary pause for thought.

Body and ball share one picture, because a paw has to touch the ball in every frame.
The strands of the ball do not: they are laid over it at run time, turned to any
angle. So the ball keeps its angle from one state to the next, and it can turn as far
as it rolls. Drawn into the frames, each state would begin with the angle it was
drawn with, and the ball would seem to jump.

A spring that pulls the kitten along while it wriggles was built first. Body and place
followed two clocks, and the user saw a picture being moved and no cat that crawls. A
crawl that stops after every 64 px would have been restless behind somebody who types
on, so it goes along until they pause. Following the legs costs a little precision: the
kitten can stop at eight places in a round of 39 px and leans over the rest.

Other ideas were dropped. Stretched out with a paw hanging beside the caret, the paw
looked like a tube and covered letters. Peeking over the edge with both forepaws
covered them too. A kitten that turned faint while somebody typed still lay on the
text. Behind the caret, where the next letters go, it would have moved all the time.
Lying flat beside the pointer ignored the text.

## Costs

The kitten covers part of the line above, and with its ball it is 92 px long, 20 more
than the loaf was. niri does not know the caret before
the first candidates of a session, nor in applications that do not talk to the
input method. A candidate list that opens during the run along one and the same low
line, after Enter in the last row of a terminal, can be covered for a moment. Running
below the line would take the kitten off the screen there after every Enter. The frames
grew from 15 MB before the kitten knew the caret to 23.5 MB.

[Runtime](../../architecture/pointer/README.md) ·
[States](../../architecture/playback/README.md) ·
[Theme files](../../architecture/themes/README.md)
