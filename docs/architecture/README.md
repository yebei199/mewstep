# Pointer animation

The niri adapter forwards relative and absolute motion and button presses.
The existing cursor position and input delivery remain authoritative. One
calloop timer requests repaint of the output under the cursor. A hidden
cursor, tablet, lock screen or screenshot UI suppresses the cat. Animation
scheduling resumes on the next pointer input.

The cursor configuration owns the displayed size. Crossing zero cancels
the pending timer and resets the player. While disabled, the compositor
passes through the original cursor and skips animation input. Other
resizes preserve the current action and scale its offset with the image.
The helper atomically replaces a separate, optional KDL include.

The Rust controller records input against a monotonic epoch. Rendering samples
a copy of the state. Expired phases are resolved by their deadlines, so a
late repaint does not restart an action or shift the clock. A turn starts
at the next of eight gait entry points. Motion during a tap is remembered.
A pointer move during descent reverses the current pose.

The 72 px atlas contains 844 frames. Only the departure and landing phases need intermediate headings. The 10 px dot stays centered on the input position while the cat moves to the opposite side during a turn. The opposite direction
uses reflected pixels. Decode and alpha premultiplication run once. Decoded
storage is 17,501,184 bytes plus a 20,736 byte current frame and a 400 byte dot, excluding renderer
overhead. The adapter reuses its memory buffer and marks its contents damaged
only on a change of pose or direction. The sleep loop continues after the
first input and requests 30 repaints per second while visible.

The patch script packages the adapter and the same Rust sources and binary
PNG checked by Cargo. The pinned niri already depends on png 0.18.1.
