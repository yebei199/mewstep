// SPDX-License-Identifier: GPL-3.0-or-later
// Validate the delivered WebP alpha, including all pivot entry phases.

import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import type { Action, Spec } from './acting.ts';

const dir = new URL(
  '../target/ink/' + (process.argv[2] ?? 'acting') + '/',
  import.meta.url,
);
const { size, angles, frames, pivot, entries, fps } = JSON.parse(
  readFileSync(new URL('clips.json', dir), 'utf8'),
) as Spec & { size: number };
assert.equal(fps, 120);
let total = 0;
function check(name: string, count: number) {
  const file = fileURLToPath(new URL(name + '.webp', dir));
  const alpha = execFileSync(
    'magick',
    [file, '-alpha', 'extract', '-depth', '8', 'gray:-'],
    { maxBuffer: size * size * count + 4096 },
  );
  assert.equal(alpha.length, size * size * count);
  for (let i = 0; i < count; i++) {
    const start = size * ((i % 8) + Math.floor(i / 8) * size * 8);
    let ink = 0;
    for (let y = 0; y < size; y++)
      for (let x = 0; x < size; x++) {
        if (alpha[start + y * size * 8 + x] === 0) continue;
        if (!x || !y || x === size - 1 || y === size - 1)
          throw Error('Clipped: ' + name + ' ' + i);
        ink++;
      }
    assert.ok(ink, 'Blank: ' + name + ' ' + i);
    total++;
  }
}
for (let i = -angles; i <= angles; i++) check('run' + i, frames.run);
for (const sign of [-1, 1]) {
  for (const action of (Object.keys(frames) as Action[]).filter(
    (a) => a !== 'run',
  ))
    check(action + (sign * angles) / 2, frames[action]);
  for (let i = 0; i < entries; i++)
    check('pivot' + sign + '_' + (i * frames.run) / entries, pivot);
}
console.log(total + ' transparent frames checked');
