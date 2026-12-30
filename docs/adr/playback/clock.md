# Sample motion on an absolute clock

**Accepted and implemented · 2026-12-29. The numbers describe the 0.2.0
kitten. Since 0.3.0 the theme runs at 60 ticks per second and a reversal
starts at once from the nearest of eight stored phases.**

A 100 Hz display and a 120 Hz display should show the same stride
duration. Two mice with different report rates should give the kitten
the same number of steps over the same interval of motion.

## Choice

Use elapsed monotonic time to select a pose. The Mewstep theme uses 120
ticks per second. Input changes the intended action and direction.
Rendering samples that state at the current time. A delayed repaint can
skip a pose and still reach the next action on schedule.

Start a reversal at one of eight phases of the 48-tick stride. A committed
turn completes before changing direction again. Reverse a descent from
its current frame when the pointer wakes the kitten.

## Alternatives and costs

Advancing one pose per motion event ties gait speed to the mouse.
Advancing one pose per repaint slows the animation when a display misses
a frame. Restarting the stride on every reversal makes the paws jump.

The absolute clock drops intermediate frames under load. A phase-aligned
turn can wait up to six ticks (50 ms) after a reversal is accepted.
This is a visual delay only. Click delivery never waits for the animation.

[Frame layout and timing](../../architecture/playback/README.md)
