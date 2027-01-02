# Run the kitten outside the compositor

**Accepted and implemented · 2026-12-30. Extends [drawing at the original
hotspot](compositor.md) and replaces [the theme loader in niri](../themes/external.md).**

A new compositor takes effect only at the next login, which closes every
window. The first version had the kitten inside niri, the second had its
player there. Each new idea for the kitten cost a login.

## Choice

niri offers a socket and two services that know nothing about the kitten: it
reports what the pointer does, and it shows pictures at the pointer or at a
fixed place on the screen. A separate program holds the artwork, the
behavior and the drawing. It can restart at any time while the last picture
stays in place.

The reports cover all pointer input at once, including what the kitten does
not use yet: button releases, gestures, the wanted cursor shape and the fact
that somebody types. Pictures have layers, so the kitten could one day walk
the screen by itself.

## Alternatives and costs

A data format for behavior inside niri was built first. It still fixed the
list of things a theme can react to. Code or scripts loaded into niri could
crash the session. An ordinary overlay window cannot see the pointer
outside itself and would trail one frame behind it.

One more process runs in the session. A picture travels through a socket,
about 6 MB per second during a run at scale 1 and four times that at scale 2. The pose can be one frame late, the
position cannot. The socket has the access rights of niri's own, whose users
can already watch and control the session. The fork is smaller than before.

## When an idea needs a new niri

Accepted 2027-01-02, after [lying on the line](lie-on-the-line.md) needed the
caret, which niri did not report. That cost a login this decision had meant to
be the last.

- The kitten never asks for a login of its own. An idea that needs a change in
  niri waits for the next upgrade of niri and ships with it. Say so when the idea
  comes up, before anything is drawn or built.
- A change in niri serves any companion and says nothing about the kitten. The
  question is what else the socket withholds, not what this idea needs. For this
  reason a picture can also be shown `always`: when it is visible is then up to
  the companion, without another change in niri.

Windows and outputs are not reported here, because niri's own socket tells
where they are.

[Runtime](../../architecture/pointer/README.md) ·
[Protocol](https://github.com/yebei199/niri/blob/mewstep/POINTER-COMPANION.md)
