# Artwork

Only artwork changes need these tools. The finished frames are attached to the
[release](https://github.com/yebei199/mewstep/releases) that first used them,
because every new pack would stay in the history of the repository forever.

## The paper kitten

Everything in [paper/](paper/) is code. No model, texture or font is involved.

| File                             | Contents                                                                                        |
| -------------------------------- | ----------------------------------------------------------------------------------------------- |
| [skeleton.ts](paper/skeleton.ts) | Names, counts and types of the joints                                                           |
| [poses.ts](paper/poses.ts)       | Sitting, slapping, hugging, juggling, sleeping and braking: joints, thickness, paws, chest      |
| [run-keys.ts](paper/run-keys.ts) | Eight key poses of one gallop stride                                                            |
| [clips.ts](paper/clips.ts)       | How each movement plays, the bridges between them, and the rules that lead from one to the next |
| [draw.ts](paper/draw.ts)         | Joints to paper: skin, face, whiskers, yarn, cream gaps and the white border                    |
| [needle.ts](paper/needle.ts)     | The needle, its scarf and where the thread is tied                                              |
| [sheet.ts](paper/sheet.ts)       | Runs in the browser: draws and trims single frames for the packer                               |
| [pack.ts](paper/pack.ts)         | Draws and trims every frame and writes `theme/kitten.json` and `theme/kitten.frames`            |

The spine has five joints, the tail thirteen and each leg four and a paw.
A bridge lets the head arrive first and the tip of the tail last. The poses
were traced from the [target sheets](../docs/concept/README.md#the-paper-kitten).

The tools are TypeScript. Node.js 26 runs them as they are, and those that draw
in a browser first check and compile them into `target/art/`.
With Node.js 26, a Chromium browser and pngquant, run:

```sh
export CHROME=/usr/bin/chromium
npm ci
npm run typecheck
npm test
node art/paper/pack.ts
cargo test --locked
```

One test checks that no joint jumps where two clips meet. Rasterization
can vary slightly by browser.

Attach the new `theme/kitten.frames` to the next release, and put its address
and hash into [flake.nix](../flake.nix). `nix hash file theme/kitten.frames`
prints the hash. `node art/paper/preview.ts target/release/mewstep` renews the picture in the
README.

# The earlier Blender kitten

Version 0.2.0 shipped a kitten built from `kit.py`, with Blender's bundled
Rigify cat metarig, and a flat face drawn by `portrait.ts`. Its sources are
still here. They no longer produce the theme.

## What the Blender file contains

`blender -b --factory-startup --python-exit-code 1 -P art/kit.py` requires
only Blender 5.3 with Rigify. It creates the `Tuxedo` mesh, the `Kit` armature,
the `Focus` target, materials, a blink shape key and a studio camera.
The file is generated locally and is excluded from Git. Save manual edits
under another name before running the generator again.

| Frames at 120 fps | Action                |
| ----------------- | --------------------- |
| 1–48              | Run                   |
| 49–112            | Sit down              |
| 113–304           | Look around and blink |
| 305–368           | Bat a paw             |
| 369–472           | Lie down              |
| 473–568           | Sleep                 |

The preview uses the sleep frames at a slower pace. Direction changes
are rendered separately in [sheets.py](sheets.py). The flat rendering
pass leaves the 3D head out of the body layer and records its pose.
[expression.ts](expression.ts) attaches the drawn head from
[portrait.ts](portrait.ts) to that pose. Rendering the Blender scene
alone shows the underlying 3D design.

## Rebuild its atlas

Use Blender 5.3 with Rigify and a working EEVEE renderer, ImageMagick 7,
Node.js 26 and a local Chromium browser. Run these commands
from the repository root. Set CHROME to your browser executable first.

```sh
export CHROME=/usr/bin/chromium
npm ci
blender -b --factory-startup --python-exit-code 1 -P art/kit.py
blender -b --factory-startup --python-exit-code 1 -P art/check-kit.py
blender -b --factory-startup --python-exit-code 1 -P art/sheets.py
node art/finish.ts
node art/check-sheets.ts
node art/check-sheets.ts acting/large
node art/native.ts
```

The scripts regenerate `target/kit/kit.blend`, render the intermediate
layers and build a browser player in `target/ink/acting/`. Serve that
directory through a local HTTP server to try it. The final export writes
`theme/kitten.png`, which nothing reads any more. Save manual edits elsewhere
before regenerating.
Rasterization and palette selection can vary by renderer and version.

The scripts use Blender and Chromium locally. They require no external
character model, texture pack, credentials or remote service.
