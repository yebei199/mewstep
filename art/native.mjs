// SPDX-License-Identifier: GPL-3.0-or-later
// Render the approved portrait at the real cursor scale, including the small-size eyes.
import { execFileSync } from 'node:child_process';
import { readFileSync, renameSync } from 'node:fs';
import { resolve, join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { deepStrictEqual } from 'node:assert';
const root = resolve(import.meta.dirname, '../target/ink/acting');
const { chromium } = await import(pathToFileURL(resolve(process.argv[2], 'index.mjs')));
const spec = JSON.parse(readFileSync(join(root, 'clips.json')));
deepStrictEqual(spec.frames, {
  run: 48,
  sit: 64,
  idle: 192,
  tap: 64,
  lie: 104,
  sleep: 96,
});
deepStrictEqual([spec.angles, spec.entries, spec.pivot, spec.fps], [20, 8, 32, 120]);
const clips = ['idle10', 'sleep10', 'lie10', 'sit10', 'tap10'];
for (let i = 10; i <= 20; i++) clips.push('run' + i);
for (let i = 0; i < spec.entries; i++)
  clips.push('pivot1_' + (i * spec.frames.run) / spec.entries);
const paths = new Map(
  clips.map((key) => ['/' + key, join(root, 'large/body', key + '.webp')]),
);
for (const name of ['face.js', 'portrait.js', 'expression.js'])
  paths.set('/' + name, join(import.meta.dirname, name));
paths.set('/tracks.json', join(root, 'tracks.json'));
const chrome = await chromium.launch({
  headless: true,
  executablePath: process.env.CHROME,
  args: ['--ozone-platform=headless', '--disable-background-networking'],
});
try {
  const tab = await chrome.newPage();
  await tab.route('**/*', (route) => {
    const path = new URL(route.request().url()).pathname;
    if (path === '/')
      return route.fulfill({ body: '<!doctype html>', contentType: 'text/html' });
    if (!paths.has(path)) return route.abort();
    return route.fulfill({ path: paths.get(path) });
  });
  await tab.goto('http://sprite.local/');
  const result = await tab.evaluate(
    async ({ clips, spec }) => {
      const { express } = await import('./expression.js');
      const tracks = await (await fetch('tracks.json')).json();
      const size = 72,
        cols = 4,
        sourceCols = 8;
      // Each intermediate yaw is visited once at takeoff and once at landing.
      function indices(name) {
        if (name.startsWith('run') && name !== 'run20') {
          const i = Number(name.slice(3)) - 10;
          return [i, spec.frames.run - 1 - i];
        }
        return tracks[name].keys().toArray();
      }
      const atlas = document.createElement('canvas');
      const total = clips.reduce((sum, name) => sum + indices(name).length, 0);
      atlas.width = size * cols;
      atlas.height = (size * total) / cols;
      const ctx = atlas.getContext('2d');
      ctx.imageSmoothingQuality = 'high';
      let n = 0;
      for (const name of clips) {
        const source = new Image();
        source.src = name;
        await source.decode();
        const tile = source.width / sourceCols;
        const action = [...Object.keys(spec.frames), 'pivot'].find((a) =>
          name.startsWith(a),
        );
        const frames = tracks[name];
        if (frames.length !== (spec.frames[action] ?? spec.pivot)) throw Error(name);
        for (const i of indices(name)) {
          const pose = frames[i];
          ctx.save();
          ctx.translate((n % cols) * size, Math.floor(n / cols) * size);
          ctx.drawImage(
            source,
            (i % sourceCols) * tile,
            Math.floor(i / sourceCols) * tile,
            tile,
            tile,
            0,
            0,
            size,
            size,
          );
          ctx.scale(size / 116, size / 116);
          express(ctx, pose, action, i / (frames.length - 1));
          ctx.restore();
          n++;
        }
      }
      return atlas.toDataURL('image/png');
    },
    { clips, spec },
  );
  const dest = resolve(import.meta.dirname, '../src/cat/kitten.png');
  execFileSync(
    'magick',
    [
      'png:-',
      '+dither',
      '-colors',
      '256',
      '-strip',
      '-define',
      'png:compression-level=9',
      'PNG:' + dest + '.tmp',
    ],
    { input: Buffer.from(result.split(',')[1], 'base64') },
  );
  renameSync(dest + '.tmp', dest);
} finally {
  await chrome.close();
}
