# Architecture decisions

Each record describes the problem, the alternatives and the cost of the
choice. See the [runtime guide](../architecture/README.md) for current
behavior and the [change log](../changelog/README.md) for verification.

| Area | Decision | Status |
| --- | --- | --- |
| Pointer | [Let niri draw the cursor at the original hotspot](pointer/compositor.md) | Implemented in both backends |
| Artwork | [Bake a rigged body and draw the face separately](artwork/baked-poses.md) | Implemented |
| Playback | [Sample motion on an absolute clock](playback/clock.md) | Implemented |
| Themes | [Load replaceable themes from data files](themes/external.md) | Implemented on the experimental fork. The default package embeds the kitten. |
