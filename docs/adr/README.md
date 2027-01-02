# Architecture decisions

Each record describes the problem, the alternatives and the cost of the
choice. See the [runtime guide](../architecture/README.md) for current
behavior and the [change log](../changelog/README.md) for verification.

| Area | Decision | Status |
| --- | --- | --- |
| Pointer | [Let niri draw the cursor at the original hotspot](pointer/compositor.md) | Implemented |
| Pointer | [Run the kitten outside the compositor](pointer/companion.md) | Implemented |
| Pointer | [Point with a needle and let the kitten follow](pointer/needle.md) | Implemented |
| Pointer | [Show a double-pointed needle over an edge that can be resized](pointer/resize-needle.md) | Implemented |
| Pointer | [Play on the line that is being written](pointer/lie-on-the-line.md) | Implemented |
| Artwork | [Draw a jointed paper kitten in code](artwork/paper-joints.md) | Implemented |
| Artwork | [Bake a rigged body and draw the face separately](artwork/baked-poses.md) | Replaced in 0.3.0 |
| Playback | [Sample motion on an absolute clock](playback/clock.md) | Implemented |
| Themes | [Load replaceable themes from data files](themes/external.md) | Replaced in 0.3.0 |
| Themes | [Describe behavior as a state graph next to the artwork](themes/state-graph.md) | Implemented |
