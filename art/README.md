# Rebuild the artwork

The repository already includes the final PNG. Only artwork changes
require these tools. The kitten mesh, skinning, material setup and animation
are defined in `kit.py`. It uses Blender's bundled Rigify cat metarig.
The flat face and whiskers are Canvas paths in `portrait.js`. The preview
GIF in the project README was rendered from the Rust player in v0.1.0,
which the fork reproduces frame for frame.

## What the Blender file contains

The [model build](../README.md#build-the-editable-model) requires only
Blender with Rigify. It creates the `Tuxedo` mesh, the `Kit` armature,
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

## Rebuild the full cursor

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
cargo test --locked
```

The scripts regenerate `target/kit/kit.blend`, render the intermediate
layers and build a browser player in `target/ink/acting/`. Serve that
directory through a local HTTP server to try it. The final export replaces
`theme/kitten.png`. Save manual edits elsewhere before regenerating.
Rasterization and palette selection can vary by renderer and version.

The scripts use Blender and Chromium locally. They require no external
character model, texture pack, credentials or remote service.
