# Design decisions

## Compositor integration

The kitten reacts to pointer input and inactivity. Handling these events
inside niri avoids an additional input monitor and keeps click coordinates
unchanged. Each new niri revision requires a compatibility check.

## Offline rendering

Blender evaluates the joints and occlusion. A flat portrait follows the
projected skull. The desktop uses an indexed sheet of precomputed poses
to keep the per-frame work small. The browser preview also supports live
eye tracking. The native player has a fixed set of expressions.
