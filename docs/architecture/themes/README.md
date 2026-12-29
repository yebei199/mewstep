# Themes

Run `niri msg -j version` inside the session. Read the **compositor**
field. The CLI can already be newer than the process displaying your desktop.

| Running build | Artwork | How to change it |
| --- | --- | --- |
| Stock niri | XCursor or client surface | Use niri's normal cursor settings |
| Embedded build, `-mewstep-` | Atlas compiled into the 26.04 package | Toggle or resize live. New artwork needs a new binary. |
| [Experimental fork](https://github.com/yebei199/niri/tree/mewstep), `-animated-cursor-v1` | External JSON and PNG | Change either file or select another manifest live |

## Configuration ownership

Place this line at the top level of the niri configuration, after the base
cursor settings.

```kdl
include "./mewstep.kdl" optional=true
```

The [helper](../../../cli.rs) writes its own file in the standard niri
configuration directory and renames it into place after syncing it.
Each selection replaces the complete override. With a custom configuration
directory, manage the cursor block there directly.

| Command | Embedded | Experimental |
| --- | --- | --- |
| `mewstep cat` | Built-in kitten | Packaged kitten manifest |
| `mewstep 96` | 96 px kitten | 96 px kitten |
| `mewstep system` | Set size to zero | Clear the animation path |
| `mewstep theme NAME` | Native shapes with the selected XCursor theme | Same |
| `mewstep animation /path/to/blink.json` | Unsupported | Select an external theme |

## External files and recovery

Run `nix build .#theme` to get `result/share/mewstep/kitten.json`
and `kitten.png`. Keep a stable path to the pair. The fork watches
the manifest and the adjacent PNG. It checks frame counts, dimensions,
timing and pixel format before replacing the active theme.

An invalid reload leaves the last working configuration active. The
invalid file can still be on disk. Fix it or run `mewstep system`, then
check with the fork's `niri validate`. An invalid theme at startup falls
back to ordinary pointers. Installing another niri binary takes effect
when the next session starts.

[External format](https://github.com/yebei199/niri/blob/mewstep/ANIMATED-CURSORS.md) ·
[Theme decision](../../adr/themes/external.md)
