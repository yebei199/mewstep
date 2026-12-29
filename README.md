# Mewstep

A small tuxedo kitten for [niri](https://github.com/niri-wm/niri). Move the
pointer to run, reverse direction to turn, click to bat a paw, or leave
the kitten alone for a nap.

![A kitten wakes up, runs in both directions, sits, bats and goes back to sleep](docs/preview.gif)

The 10 px dot marks the original hotspot. The 72 px kitten stays in
bounds as the dot approaches a screen edge. The compositor reads frames
from one PNG. No browser, Blender process or separate input monitor runs
on the desktop.

See [the early long-haired Unicat design](docs/README.md) and
[the first cursor sketch and eight pose studies](docs/concept/README.md).

## Try v0.1.0 in a window

This is a source patch for **niri 26.04 at
[`a5920c9`](https://github.com/niri-wm/niri/tree/a5920c9c3db8720074955276b87df7b1958ef9e2)**.
It replaces ordinary system and application cursor shapes, including
text and resize cursors. It leaves hidden pointers, tablet cursors, the
lock screen and the screenshot UI alone. The kitten can appear in captures
that include the cursor.

## Nix and live switching

Run `nix build .#niri` for the patched compositor. The default size is 72
logical pixels. In the niri config, add this line outside the cursor block
to keep the local preference separate from managed settings.

```kdl
include "./mewstep.kdl" optional=true
```

After starting a session with this build, use `nix run .#mewstep -- system`
or install `packages.<system>.mewstep` for the short commands below.

| Command | Result |
| --- | --- |
| `mewstep system` | Restore native system and application cursors. |
| `mewstep cat` | Use the kitten and dot at the default 72 px. |
| `mewstep 96` | Use a larger kitten. |
| `mewstep theme Bibata-Modern-Ice` | Use an installed XCursor theme for compositor-drawn cursors. |

Applications that draw their own cursors control those shapes in system
and theme modes. Selecting an unavailable theme can trigger niri's fallback
cursor. The helper owns `$XDG_CONFIG_HOME/niri/mewstep.kdl` (default
`~/.config/niri/mewstep.kdl`). For a custom config location, set
`mewstep-size 0` or a size from 1 to 255 directly inside `cursor { ... }`.
niri reloads the file in the running session. A new compositor binary
takes effect at the next login.

## External themes on the niri fork

The experimental [animated cursor branch](https://github.com/yebei199/niri/tree/mewstep)
loads themes without embedding artwork in the compositor. The default
`.#niri` package here still builds the original pinned integration.
Use the fork's binary for the following steps.

Run `nix build .#theme` and point `animation-theme` in niri's cursor block
at the absolute path of `result/share/mewstep/kitten.json`. You can also
use [the checkout's manifest](theme/kitten.json) with its adjacent PNG.
The [theme format](https://github.com/yebei199/niri/blob/mewstep/ANIMATED-CURSORS.md)
describes the clips and a minimal two-frame alternative.

With the optional include above and the fork running, `mewstep cat`
selects the external kitten. Use `mewstep animation /path/to/blink.json`
for another theme or `mewstep system` to restore native pointers.
Keep both theme files available while using them.

## Apply the patch manually

Use a Linux graphical session, Git, Bash and the Rust toolchain. Start in
this repository. Use a separate niri checkout for testing.

```sh
cargo test --locked
bash patch.sh > mewstep.patch
git clone https://github.com/niri-wm/niri.git ../niri
git -C ../niri switch --detach a5920c9c3db8720074955276b87df7b1958ef9e2
git -C ../niri apply --check "$PWD/mewstep.patch"
git -C ../niri apply "$PWD/mewstep.patch"
```

Follow [niri's build instructions](https://github.com/niri-wm/niri/wiki/Building)
for the compositor dependencies. In the patched checkout, using its build
environment, start a nested window with an empty config.

```sh
cd ../niri
config=$(mktemp)
cargo run --locked --bin niri -- -c "$config"
```

Move the pointer inside the window. Close the window to exit. This leaves
the installed session unchanged. To reverse the patch, run
`git apply -R /absolute/path/to/mewstep.patch` in the niri checkout.

## Build the editable model

With Blender 5.3 and its bundled Rigify add-on, run the following from
the project root.

```sh
blender -b --factory-startup --python-exit-code 1 -P art/kit.py
blender -b --factory-startup --python-exit-code 1 -P art/check-kit.py
```

Open `target/kit/kit.blend` to edit the mesh, bones and animation.
[The artwork guide](art/README.md) explains how the final flat face and
whiskers are drawn onto the poses.

## How it works

The animation clock samples motion at 120 Hz, sitting at 60 Hz and sleep
at 30 Hz. Actual presentation depends on the output. A turn can begin at
eight points in the stride. At rest, the kitten breathes and moves its tail.

- [Architecture](docs/architecture/README.md) maps the pointer, artwork, playback and theme files.
- [Artwork and animation sources](art/README.md) explain how to regenerate the atlas.
- [Design decisions](docs/adr/README.md) explain the alternatives, costs and scope of each choice.
- [Verified changes](docs/changelog/README.md) link the implementations to their checks.
- [Current work](TODO.md) is empty when no tasks are active.

Run `cargo run --locked --release --example timing` to measure the host
sampling path. This excludes compositor rendering and physical display refresh.

## License and credits

Copyright 2026 Mewstep contributors. All original code, artwork and
animation in this repository are available under the
[GNU GPL version 3 or later](LICENSE) (`GPL-3.0-or-later`), without warranty.
You can redistribute and modify them under the terms of that license.

The patch includes context from niri, copyright its contributors, under
[GPL-3.0-or-later](https://github.com/niri-wm/niri/blob/a5920c9c3db8720074955276b87df7b1958ef9e2/LICENSE).
Dependencies and build tools retain their own licenses. This independent
project is unaffiliated with Bitan or the commercial Cat Cursor app.
