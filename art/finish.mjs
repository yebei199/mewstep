// SPDX-License-Identifier: GPL-3.0-or-later
// Composite the Ink artwork on the projected skull before encoding the atlas.
import {
  mkdirSync,
  readFileSync,
  readdirSync,
  renameSync,
  writeFileSync,
  copyFileSync,
} from 'node:fs';
import { resolve, join } from 'node:path';
import { pathToFileURL } from 'node:url';
const here = import.meta.dirname;
const src = resolve(here, '../target/kit/layers');
const dest = resolve(here, '../target/ink/acting');
const runner = pathToFileURL(resolve(process.argv[2], 'index.mjs'));
const { chromium } = await import(runner.href);
const sample = process.argv.includes('--sample');
const hd = join(dest, 'large');
const dirs = [dest, hd, join(dest, 'body'), join(hd, 'body')];
for (const dir of dirs) mkdirSync(dir, { recursive: true });
const tracks = {};
const pages = readdirSync(src).filter((n) => n.endsWith('.png'));
const browser = await chromium.launch({
  headless: true,
  executablePath: process.env.CHROME,
  args: ['--ozone-platform=headless', '--disable-background-networking'],
});
try {
  const page = await browser.newPage();
  await page.route('**/*', (route) => {
    const name = new URL(route.request().url()).pathname.slice(1);
    if (!name)
      return route.fulfill({ contentType: 'text/html', body: '<!doctype html>' });
    if (['face.js', 'expression.js', 'portrait.js'].includes(name))
      return route.fulfill({ path: join(here, name) });
    if (pages.includes(name)) return route.fulfill({ path: join(src, name) });
    return route.abort();
  });
  await page.goto('http://art.local/');
  for (const file of sample
    ? [
        'run0.png',
        'run10.png',
        'run20.png',
        'idle10.png',
        'pivot1_0.png',
        'lie10.png',
        'sleep10.png',
      ]
    : pages) {
    const key = file.slice(0, -4);
    const poses = JSON.parse(readFileSync(join(src, key + '.json')));
    tracks[key] = poses.map((p) => p.map((v) => +v.toFixed(5)));
    const images = await page.evaluate(
      async ({ file, poses }) => {
        const { express } = await import('./expression.js');
        const body = new Image();
        body.src = file;
        await body.decode();
        const tile = body.width / 8;
        const canvas = document.createElement('canvas');
        canvas.width = body.width;
        canvas.height = body.height;
        const c = canvas.getContext('2d');
        c.drawImage(body, 0, 0);
        function encode() {
          const out = document.createElement('canvas');
          out.width = canvas.width / 2;
          out.height = canvas.height / 2;
          const ctx = out.getContext('2d');
          ctx.imageSmoothingQuality = 'high';
          ctx.drawImage(canvas, 0, 0, out.width, out.height);
          return [out, canvas].map((image) => image.toDataURL('image/webp', 0.98));
        }
        const bases = encode();
        const action = ['pivot', 'idle', 'lie', 'sleep', 'tap', 'sit', 'run'].find(
          (a) => file.startsWith(a),
        );
        poses.forEach((pose, i) => {
          if (pose[0] < 0 || pose[0] > 1 || pose[1] < 0 || pose[1] > 1)
            throw Error('Invalid skull projection ' + file);
          c.save();
          c.translate((i % 8) * tile, Math.floor(i / 8) * tile);
          c.scale(tile / 116, tile / 116);
          express(c, pose, action, i / (poses.length - 1));
          c.restore();
        });
        return [...encode(), ...bases];
      },
      { file, poses },
    );
    for (const [index, uri] of images.entries()) {
      if (!uri.startsWith('data:image/webp;')) throw Error('WebP unavailable');
      const path = join(dirs[index], key + '.webp');
      writeFileSync(path + '.tmp', Buffer.from(uri.split(',')[1], 'base64'));
      renameSync(path + '.tmp', path);
    }
  }
  if (!sample) {
    const spec = JSON.parse(readFileSync(join(src, 'clips.json')));
    writeFileSync(
      join(hd, 'clips.json'),
      JSON.stringify({ ...spec, size: spec.size * 2 }),
    );
    writeFileSync(
      join(dest, 'clips.json'),
      JSON.stringify({ ...spec, large: spec.size * 2 }),
    );
    for (const directory of [dest, hd])
      copyFileSync(
        join(directory, 'clips.json'),
        join(directory, 'body', 'clips.json'),
      );
    writeFileSync(join(dest, 'tracks.json'), JSON.stringify(tracks));
    for (const name of [
      'face.js',
      'expression.js',
      'acting.mjs',
      'portrait.js',
      'portrait.html',
    ])
      copyFileSync(join(here, name), join(dest, name));
    copyFileSync(join(here, 'cel.html'), join(dest, 'index.html'));
  }
} finally {
  await browser.close();
}
