# Turn faint while somebody types

**Accepted and implemented · 2027-01-01. Extends [the needle and the
following kitten](needle.md).**

The kitten rests to the lower right of the point. While somebody types,
mostly in a terminal, it hides the line of text below, and the mouse is not
in use then.

## Choice

Three key presses, each within a second of the one before, count as typing.
A lone shortcut is two presses. The yarn and the kitten then fade to 0.3 in
0.2 s and stay so until the mouse is used: a button, a scroll, or more than
3 px of motion. Less is a bumped desk. They return in 0.12 s. The needle
stays opaque, so the pointer can still be found. niri only says that some
key was pressed, which is enough, and needs no change.

## Alternatives and costs

The cursor shape that the application asks for could tell when there is
text. In a terminal it is almost always the text cursor, so the kitten would
be faint all the time. Hiding the kitten entirely would leave no sign of
where it went. A timeout would put it back over the text while somebody
reads what they wrote.

Faint is not invisible: the text below shows through a pale kitten. Other
repeated presses, such as a shortcut used twice within a second, count as
typing as well. Moving the mouse brings the kitten back.

[Runtime](../../architecture/pointer/README.md)
