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

## Requirements

Mewstep is a cursor theme, a JSON manifest and one PNG. Stock niri has no
interface for animated themes, so it needs the
[`mewstep` branch of our niri fork](https://github.com/yebei199/niri/tree/mewstep),
which adds that loader on top of upstream niri 26.12.

The theme replaces ordinary system and application cursor shapes, including
text and resize cursors. It leaves hidden pointers, tablet cursors, the
lock screen and the screenshot UI alone. The kitten can appear in captures
that include the cursor.

## Install and switch live

Run `nix build .#niri` for the compositor and `nix build .#theme` for the
theme. Without Nix, follow [niri's build instructions](https://github.com/niri-wm/niri/wiki/Building)
in a checkout of the fork and use [the manifest here](theme/kitten.json).
Name the theme in the niri config, using a path that survives upgrades,
and include the helper's file after it.

```kdl
cursor {
    animation-theme "/path/to/kitten.json"
}
include "./mewstep.kdl" optional=true
```

In a session running that build, use `nix run .#mewstep -- system` or
install `packages.<system>.mewstep` for the short commands below.

| Command | Result |
| --- | --- |
| `mewstep system` | Restore native system and application cursors. |
| `mewstep cat` | Use the kitten and dot at the default 72 px. |
| `mewstep 96` | Use a larger kitten. |
| `mewstep theme Bibata-Modern-Ice` | Use an installed XCursor theme for compositor-drawn cursors. |
| `mewstep animation /path/to/blink.json` | Use another animated theme. |

Applications that draw their own cursors control those shapes in system
and theme modes. Selecting an unavailable theme can trigger niri's fallback
cursor. The helper owns `$XDG_CONFIG_HOME/niri/mewstep.kdl` (default
`~/.config/niri/mewstep.kdl`). niri reloads the file in the running
session. A new compositor binary takes effect at the next login.

The path behind `mewstep cat` is compiled in. The Nix package points into
the store, where an old version can be garbage collected. To avoid that,
install the theme at a fixed path and build the helper with
`MEWSTEP_MANIFEST` set to it.

The [theme format](https://github.com/yebei199/niri/blob/mewstep/ANIMATED-CURSORS.md)
describes the clips and a minimal two-frame alternative.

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

## License and credits

Copyright 2026 Mewstep contributors. All original code, artwork and
animation in this repository are available under the
[GNU GPL version 3 or later](LICENSE) (`GPL-3.0-or-later`), without warranty.
You can redistribute and modify them under the terms of that license.

Dependencies and build tools retain their own licenses. This independent
project is unaffiliated with Bitan or the commercial Cat Cursor app.
