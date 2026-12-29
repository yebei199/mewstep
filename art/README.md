# Rebuild the artwork

The native patch already includes the final PNG. Only artwork changes
require these tools. The kitten mesh, skinning, material setup and animation
are defined in `kit.py`. It uses Blender's bundled Rigify cat metarig.
The flat face and whiskers are Canvas paths in `portrait.js`. The preview
GIF in the project README was rendered from the native Rust sampler.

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
`src/cat/kitten.png`. Save manual edits elsewhere before regenerating.
Rasterization and palette selection can vary by renderer and version.

The scripts use Blender and Chromium locally. They require no external
character model, texture pack, credentials or remote service.
