**If you have a cat, don’t let it get too close to the screen.** It’ll keep chasing the pointer, and you’ll never get your computer back.

# Mewstep

[![CI](https://github.com/yebei199/mewstep/actions/workflows/ci.yml/badge.svg)](https://github.com/yebei199/mewstep/actions/workflows/ci.yml)

A small tuxedo kitten for [niri](https://github.com/niri-wm/niri), cut out of
paper. The pointer is a knitting needle, and its point is where you click. A
little scarf swings on it, and a thread leads from there to a ball of yarn.
Pull the ball away and the kitten chases it. Scroll and it hugs the ball, keep scrolling and it rolls over to juggle.
Click to make it slap the ball, or leave it alone for a nap. Start writing and
it rolls the ball to your line and pushes it along behind the caret. When you pause, it plays.

![The kitten chases a ball of yarn tied to a scarf on a knitting needle, runs in circles, hugs the ball, juggles it and comes to a line that is being written](https://github.com/yebei199/mewstep/releases/download/v0.7.0/preview.webp)

The thread has some slack, so the kitten sits still while you aim. It rests to
the lower right of the point and leaves the target visible. It is 64 px tall
and a small program of its own. It uses no browser and reads no
input devices.

See [the early long-haired Unicat design](docs/README.md) and
[the first cursor sketch and eight pose studies](docs/concept/README.md).

## Requirements

Stock niri has no way for another program to draw the pointer. Mewstep needs the
[`mewstep` branch of our niri fork](https://github.com/yebei199/niri/tree/mewstep),
which adds [a small socket for that](https://github.com/yebei199/niri/blob/mewstep/POINTER-COMPANION.md)
on top of upstream niri 26.12 and nothing about cats.

niri learns where the caret is from the input method. Without one such as Fcitx,
and before its first candidate window of a session, the kitten stays at the needle.

The kitten replaces ordinary system and application cursor shapes, including
text cursors. Over an edge that can be resized the needle grows a second
point and lies in that direction. While you write, the needle is out of sight until you touch the
mouse, and the kitten stays at the caret even if the pointer is hidden. Otherwise it leaves hidden pointers, tablet cursors, the
lock screen and the screenshot UI alone. It can appear in captures that
include the cursor.

## Install

Run `nix build .#niri` for the compositor and `nix build .#mewstep` for the
kitten. Without Nix, follow [niri's build instructions](https://github.com/niri-wm/niri/wiki/Building)
in a checkout of the fork. Then build the kitten here, with its frames from the release:

```sh
curl -L -o theme/kitten.frames https://github.com/yebei199/mewstep/releases/download/v0.7.0/kitten.frames
cargo build --release --locked
```

Start `mewstep run` with the session, for example as a systemd user service:

```ini
[Unit]
PartOf=graphical-session.target
After=graphical-session.target

[Service]
ExecStart=/path/to/mewstep run
Restart=on-failure

[Install]
WantedBy=graphical-session.target
```

Only a new niri needs a new login. A new kitten takes effect when its service
restarts, and the old one stays on screen until the new one has drawn itself.
If the kitten crashes, the ordinary pointer returns within two seconds.

| Command | Result |
| --- | --- |
| `mewstep run` | Draw the pointer of the running session |
| `mewstep run /path/to/theme.json` | The same with other artwork |
| `mewstep system` | Show ordinary pointers |
| `mewstep cat` | Show the kitten at its own size, 64 px |
| `mewstep 48` | Show it at another size, up to 512 |

The last three are remembered in `$XDG_STATE_HOME/mewstep/size` and reach the
running kitten within a second.

## Change the kitten

The kitten is a set of joints drawn by code. [The artwork guide](art/README.md)
explains where each pose lives and how to rebuild the frames.

## How it works

Moving states have 120 poses per second, sitting has 30, lying and sleep 15. Every
transition starts on the pose it leaves and ends on the pose it joins, so
the kitten can be interrupted at any time.

- [Architecture](docs/architecture/README.md) maps the pointer, artwork, playback and theme files.
- [Artwork and animation sources](art/README.md) explain how to regenerate the frames.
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
