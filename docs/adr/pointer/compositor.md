# Let niri draw the cursor at the original hotspot

**Accepted and implemented · 2026-12-29. Since 0.3.0 the ball of yarn, centered
on the hotspot, replaces the dot.**

A click must land at the same coordinate whether the kitten is asleep,
running or crossing to the other side of the pointer. The user also needs
to recover ordinary text and resize cursors during a session.

## Choice

Use the compositor's pointer position for input and draw a contrasting
dot there. Motion, button presses and inactivity affect the animation.
The kitten can move relative to the dot. Its position never feeds back
into input delivery.

Keep the normal rendering path available. A client hiding its cursor,
a tablet, a lock screen or the screenshot UI takes precedence over the
decoration. Turning the feature off restores the application's cursor.

## Alternatives and costs

An ordinary animated XCursor can cycle through images. Its frame delay
alone cannot express a turn at a particular point in the stride or a
click interrupting a nap. An overlay would need a separate way to learn
the global pointer position and coordinate visibility with the compositor.

Rendering in niri couples the adapter to its internals. An upstream
revision needs a build and interaction check. The kitten replaces useful
shape feedback while enabled and may appear in captures that include the
pointer. These costs are why live switching is part of the integration.

[Runtime and visibility](../../architecture/pointer/README.md) ·
[Theme switching](../themes/external.md)
