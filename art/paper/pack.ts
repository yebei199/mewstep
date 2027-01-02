// SPDX-License-Identifier: GPL-3.0-or-later
// Draw every frame, trim it and write theme/kitten.json with theme/kitten.frames.
// Needs pngquant on the PATH.
// Usage: CHROME=/path/to/browser node art/paper/pack.ts
import { spawn } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { compile, launch } from '../browser.ts';
import { FPS, theme } from './clips.ts';
import { MIDDLE } from './draw.ts';
import { AXES, knot, STEPS, SWING, winding } from './needle.ts';
import { LYING } from './poses.ts';

const SIZE = 64; // default on-screen size, the height of the sitting kitten with its border
const TALL = 330; // the same height in drawing units
const DENSITY = 2; // stored pixels per screen pixel at the default size
const WORKERS = 6;
const COLORS = 32; // flat artwork: more colors only make the file bigger

const reduce = (png: Buffer) =>
  new Promise<Buffer>((done, fail) => {
    const tool = spawn(
        'pngquant',
        ['--speed', '1', '--nofs', '--strip', String(COLORS), '-'],
        { stdio: ['pipe', 'pipe', 'inherit'] },
      ),
      out: Buffer[] = [];
    tool.on('error', fail);
    tool.stdout.on('data', (d) => out.push(d));
    tool.on('close', (code) =>
      code
        ? fail(new Error(`pngquant exited with ${code}`))
        : done(Buffer.concat(out)),
    );
    tool.stdin.end(png);
  });

const code = join(compile(), 'paper');
const { frames, states } = theme();
const chrome = await launch(
  (process.env.CHROME_ARGS ?? '').split(' ').filter(Boolean),
);
// The needle comes last: its scarf on the way from the left to the right, then the double needle.
const NEEDLE = frames.length,
  DOUBLE = NEEDLE + STEPS,
  packed = new Array<[png: Buffer, x: number, y: number]>(DOUBLE + AXES.length);
const swings = Array.from(
  { length: STEPS },
  (_, i) => SWING * ((2 * i) / (STEPS - 1) - 1),
);
try {
  await Promise.all(
    Array.from({ length: WORKERS }, async (_, worker) => {
      const tab = await chrome.newPage();
      tab.on('pageerror', (err) => {
        throw err;
      });
      await tab.route('**/*', (route) => {
        const name = new URL(route.request().url()).pathname.slice(1);
        return name
          ? route.fulfill({ path: join(code, name) })
          : route.fulfill({
              body: '<!doctype html><body>',
              contentType: 'text/html',
            });
      });
      await tab.goto('http://sprite.local/');
      for (let from = worker; from < packed.length; from += WORKERS * 32) {
        const mine: number[] = [];
        for (
          let i = from;
          i < Math.min(packed.length, from + WORKERS * 32);
          i += WORKERS
        )
          mine.push(i);
        const done = await tab.evaluate(
          async (order) => (await import('./sheet.js')).draw(order),
          {
            wanted: mine,
            scale: (SIZE * DENSITY) / TALL,
            density: DENSITY,
            swings,
          },
        );
        for (const [j, [text, x, y]] of done.entries()) {
          // A palette of its own for every picture would make the resting needle flicker.
          const png = Buffer.from(text, 'base64');
          packed[mine[j]] = [mine[j] < NEEDLE ? await reduce(png) : png, x, y];
        }
      }
    }),
  );
} finally {
  await chrome.close();
}

const dir = resolve(import.meta.dirname, '../../theme'),
  index: [at: number, x: number, y: number][] = [];
let at = 0;
for (const [png, x, y] of packed) {
  index.push([at, x, y]);
  at += png.length;
}
writeFileSync(
  join(dir, 'kitten.frames'),
  Buffer.concat(packed.map((p) => p[0])),
);
const row = (v: unknown) => JSON.stringify(v);
const rounded = (p: number[]) => p.map((v) => +v.toFixed(2));
const needle = {
  first: NEEDLE,
  swing: SWING,
  knots: swings.map((s) => rounded(knot(s))),
  double: Object.fromEntries(
    AXES.map((axis, i) => [
      axis,
      { frame: DOUBLE + i, knot: rounded(winding(axis)) },
    ]),
  ),
};
const short = (v: number) => +((v * SIZE) / TALL).toFixed(1);
/** What lets the kitten leave its ball: the state of the ball alone, and lengths from the middle of the kitten. */
const apart = {
  ball: 'yarn',
  beside: short(-MIDDLE),
  lie: {
    tail: short(LYING.tail - MIDDLE),
    ears: short(LYING.ears),
    edge: short(LYING.edge),
    caret: short(LYING.caret - MIDDLE),
    cheek: short(LYING.cheek - MIDDLE),
    face: short(LYING.face - MIDDLE),
  },
};
writeFileSync(
  join(dir, 'kitten.json'),
  `{
  "version": 2,
  "fps": ${FPS},
  "size": ${SIZE},
  "density": ${DENSITY},
  "start": "sit",
  "needle": ${row(needle)},
  "apart": ${row(apart)},
  "states": {
${Object.entries(states)
  .map(([k, s]) => `    ${row(k)}: ${row(s)}`)
  .join(',\n')}
  },
  "frames": [
${Array.from(
  { length: Math.ceil(index.length / 8) },
  (_, i) =>
    '    ' +
    index
      .slice(i * 8, i * 8 + 8)
      .map(row)
      .join(','),
).join(',\n')}
  ]
}
`,
);
console.log(`${packed.length} frames, ${(at / 1e6).toFixed(1)} MB`);
