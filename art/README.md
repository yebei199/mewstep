# Artwork

Only artwork changes need these tools. The finished frames are attached to the
[release](https://github.com/yebei199/mewstep/releases) that first used them,
because every new pack would stay in the history of the repository forever.

## The paper kitten

Everything in [paper/](paper/) is code. No model, texture or font is involved.

| File | Contents |
| --- | --- |
| [poses.js](paper/poses.js) | Sitting, slapping, hugging, juggling, sleeping and braking: joints, thickness, paws, chest |
| [run-keys.js](paper/run-keys.js) | Eight key poses of one gallop stride |
| [clips.js](paper/clips.js) | How each movement plays, the bridges between them, and the rules that lead from one to the next |
| [draw.js](paper/draw.js) | Joints to paper: skin, face, whiskers, yarn, cream gaps and the white border |
| [needle.js](paper/needle.js) | The needle, its scarf and where the thread is tied |
| [pack.mjs](paper/pack.mjs) | Draws and trims every frame and writes `theme/kitten.json` and `theme/kitten.frames` |

The spine has five joints, the tail thirteen and each leg four and a paw.
A bridge lets the head arrive first and the tip of the tail last. The poses
were traced from the [target sheets](../docs/concept/README.md#the-paper-kitten).

With Node.js 24, a Chromium browser, playwright-core and pngquant, run:

```sh
export CHROME=/usr/bin/chromium
npm install --no-save --package-lock=false playwright-core@1.66.0
node --test art/paper/clips.test.mjs
node art/paper/pack.mjs node_modules/playwright-core
cargo test --locked
```

The first test checks that no joint jumps where two clips meet. Rasterization
can vary slightly by browser.

Attach the new `theme/kitten.frames` to the next release, and put its address
and hash into [flake.nix](../flake.nix). `nix hash file theme/kitten.frames`
prints the hash. `node art/paper/preview.mjs target/release/mewstep` renews the picture in the
README.

# The earlier Blender kitten

Version 0.2.0 shipped a kitten built from `kit.py`, with Blender's bundled
Rigify cat metarig, and a flat face drawn by `portrait.js`. Its sources are
still here. They no longer produce the theme.

## What the Blender file contains

`blender -b --factory-startup --python-exit-code 1 -P art/kit.py` requires
only Blender 5.3 with Rigify. It creates the `Tuxedo` mesh, the `Kit` armature,
the `Focus` target, materials, a blink shape key and a studio camera.
The file is generated locally and is excluded from Git. Save manual edits
under another name before running the generator again.

| Frames at 120 fps | Action |
| --- | --- |
| 1–48 | Run |
| 49–112 | Sit down |
| 113–304 | Look around and blink |
| 305–368 | Bat a paw |
| 369–472 | Lie down |
| 473–568 | Sleep |

The preview uses the sleep frames at a slower pace. Direction changes
are rendered separately in [sheets.py](sheets.py). The flat rendering
pass leaves the 3D head out of the body layer and records its pose.
[expression.js](expression.js) attaches the drawn head from
[portrait.js](portrait.js) to that pose. Rendering the Blender scene
alone shows the underlying 3D design.

## Rebuild its atlas

Use Blender 5.3 with Rigify and a working EEVEE renderer, ImageMagick 7,
Node.js 24, playwright-core and a local Chromium browser. Run these commands
from the repository root. Set CHROME to your browser executable first.

```sh
export CHROME=/usr/bin/chromium
npm install --no-save --package-lock=false playwright-core@1.66.0
blender -b --factory-startup --python-exit-code 1 -P art/kit.py
blender -b --factory-startup --python-exit-code 1 -P art/check-kit.py
blender -b --factory-startup --python-exit-code 1 -P art/sheets.py
node art/finish.mjs node_modules/playwright-core
node art/check-sheets.mjs
node art/check-sheets.mjs acting/large
node --test art/acting.test.mjs
node art/native.mjs node_modules/playwright-core
```

The scripts regenerate `target/kit/kit.blend`, render the intermediate
layers and build a browser player in `target/ink/acting/`. Serve that
directory through a local HTTP server to try it. The final export writes
`theme/kitten.png`, which nothing reads any more. Save manual edits elsewhere
before regenerating.
Rasterization and palette selection can vary by renderer and version.

The scripts use Blender and Chromium locally. They require no external
character model, texture pack, credentials or remote service.
