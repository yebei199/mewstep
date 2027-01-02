# Lie on the line that is being written

**Accepted and implemented · 2027-01-02. Adds to [the chase](needle.md).**

While somebody types, the mouse rests and the kitten had nothing to do. It sat
beside a pointer nobody looked at, or vanished with it.

## Choice

The kitten has a second goal besides its ball: the text caret, which the niri
fork now reports. After six keys within three seconds, with the caret on one
line, it runs there and lies down over the text already written. Its belly is on
the upper edge of the line, its head above the caret. It lies like a loaf: paws
under the chest, tail curled along its side. Nothing of it reaches below the
edge. The ball stays at the needle.

- It stays until the caret is 64 px ahead or 24 px behind, then shuffles along.
  When the caret has rested for 0.8 s, it comes up to it. The loaf wriggles
  along without standing up. More than 96 px is a run.
- A caret counts once it has stood for 80 ms, because terminals report places
  that last a frame or two.
- Mouse motion of more than 12 px, a click, scrolling, a lost caret or 30
  seconds without a key send it back to the ball. If the pointer is hidden by
  then, it disappears like the pointer.
- Less than 290 px above the lower edge of the screen, candidates of an input
  method may open above the line. There it lies wholly to the left of the caret,
  past the edge of the screen if it must. Near the right edge the candidates move
  to the left, so it waits 540 px from that edge until the next line. niri does not
  say where they are. The numbers are for eight rows in Rime: 256 px high and up to
  530 wide, plus a row for the typed letters in applications that do not show them.
- At the left edge of the screen it lies with its tail at the edge, and the text
  comes to it. It stays away from a line that leaves no room for its ears.

Kitten and ball are drawn apart only in the new states. niri shows the kitten's
picture as long as there is a caret, even if the pointer is hidden. A theme
without these states keeps its kitten at the ball.

## Alternatives and costs

Three other poses were drawn. Stretched out with a paw hanging beside the caret
was built first and rejected: the paw looked like a tube and covered letters.
Peeking over the edge with both forepaws covered them too. Stretched out with
all legs on the line needed half as much room again, and the legs were hard to
read at 64 px. The loaf shows two paws and hides the rest.

A kitten that turned faint while somebody typed was tried and dropped: it still
lay on the text. Lying behind the caret, where the next letters go, would have
made it move all the time. Lying flat beside the pointer ignored the text. Ball
and kitten as separate pictures in every state would have lost the paws on the
ball.

The kitten covers part of the line above. niri does not know the caret before
the first candidates of a session, nor in applications that do not talk to the
input method. The frames grew from 15 to 20 MB, because a run without the ball
needs its own pictures.

[Runtime](../../architecture/pointer/README.md) ·
[States](../../architecture/playback/README.md) ·
[Theme files](../../architecture/themes/README.md)
