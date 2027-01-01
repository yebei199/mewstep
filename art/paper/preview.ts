// SPDX-License-Identifier: GPL-3.0-or-later
// Film the real program for the release preview by playing niri to it for half a minute.
// Usage: node art/paper/preview.ts target/release/mewstep. Needs ffmpeg on the PATH.
import { spawn } from 'node:child_process';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:net';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import type { Point } from './skeleton.ts';

/** A picture as the program announces it to niri. */
interface Image {
  layer: number;
  anchor: string;
  x: number;
  y: number;
  width: number;
  height: number;
}

const WIDTH = 560,
  HEIGHT = 300,
  FPS = 12,
  SIZE = 88,
  PAPER = [216, 210, 200];
const TAU = Math.PI * 2,
  ease = (k: number) => {
    const t = Math.min(1, Math.max(0, k));
    return t * t * (3 - 2 * t);
  };
// Seconds, then where the pointer is during that part as a function of its progress.
const PATH: [seconds: number, at: (k: number) => Point][] = [
  [0.8, () => [90, 60]],
  [0.9, (k) => [90 + 330 * ease(k), 60 + 50 * ease(k)]],
  [1, () => [420, 110]],
  [0.8, (k) => [420 - 290 * ease(k), 110 - 40 * ease(k)]],
  [0.4, () => [130, 70]],
  [
    2.6,
    (k) => [240 - 110 * Math.cos(2 * TAU * k), 70 + 55 * Math.sin(2 * TAU * k)],
  ],
  [0.9, (k) => [130 + 110 * ease(k), 70]],
  [2.4, (k) => [240 + 50 * Math.sin(TAU * ease(k)), 70]],
  [1.2, () => [240, 70]],
  [2, (k) => [240 + 6 * Math.sin(k * 40), 70 + 4 * Math.cos(k * 31)]],
  [30, () => [240, 70]],
];
const EVENTS: [at: number, what: string][] = [
  [7.5, 'ew-resize'],
  [9.7, 'default'],
  [10.6, 'button'],
  ...Array.from({ length: 5 }, (_, i): [number, string] => [
    13.2 + i * 0.35,
    'scroll',
  ]),
  ...Array.from({ length: 24 }, (_, i): [number, string] => [
    15 + i * 0.08,
    'scroll',
  ]),
];
const END = 30.9;
function pointer(t: number): Point {
  for (const [length, at] of PATH) {
    if (t < length) return at(t / length);
    t -= length;
  }
  return [240, 70];
}

const dir = mkdtempSync(join(tmpdir(), 'mewstep-')),
  layers = new Map<number, { image: Image; pixels: Buffer }>(),
  started = performance.now();
const seconds = () => (performance.now() - started) / 1000;
mkdirSync(join(dir, 'mewstep'));
writeFileSync(join(dir, 'mewstep/size'), `${SIZE}\n`);
const film = spawn(
  'ffmpeg',
  [
    '-loglevel',
    'error',
    '-y',
    '-f',
    'rawvideo',
    '-pix_fmt',
    'rgb24',
    '-s',
    `${WIDTH}x${HEIGHT}`,
    '-r',
    String(FPS),
    '-i',
    '-',
    '-c:v',
    'libwebp_anim',
    '-q:v',
    '45',
    '-compression_level',
    '6',
    '-loop',
    '0',
    resolve(import.meta.dirname, '../../target/preview.webp'),
  ],
  { stdio: ['pipe', 'inherit', 'inherit'] },
);

function picture([px, py]: Point) {
  const out = Buffer.alloc(WIDTH * HEIGHT * 3);
  for (let i = 0; i < out.length; i++) out[i] = PAPER[i % 3];
  for (const [, { image, pixels }] of [...layers].sort((a, b) => a[0] - b[0])) {
    const left = Math.round(image.x + (image.anchor === 'pointer' ? px : 0)),
      top = Math.round(image.y + (image.anchor === 'pointer' ? py : 0));
    for (
      let y = Math.max(0, -top);
      y < Math.min(image.height, HEIGHT - top);
      y++
    )
      for (
        let x = Math.max(0, -left);
        x < Math.min(image.width, WIDTH - left);
        x++
      ) {
        const from = (y * image.width + x) * 4,
          to = ((y + top) * WIDTH + x + left) * 3,
          rest = 1 - pixels[from + 3] / 255;
        for (let c = 0; c < 3; c++)
          out[to + c] = Math.min(255, pixels[from + c] + out[to + c] * rest);
      }
  }
  return out;
}

const micros = () => Math.round(performance.now() * 1000);

/** What niri says about a click, a notch of the wheel or a new cursor shape. */
function report(what: string) {
  if (what === 'button')
    return { button: { t: micros(), code: 272, down: true } };
  if (what === 'scroll')
    return {
      scroll: {
        t: micros(),
        source: 'wheel',
        x: 0,
        y: 15,
        x120: null,
        y120: 120,
      },
    };
  return { look: { visible: true, shape: what } };
}

const server = createServer((kitten) => {
  const say = (message: object) => kitten.write(`${JSON.stringify(message)}\n`);
  let inbox = Buffer.alloc(0),
    last: Point = [0, 0],
    shot = 0,
    event = 0,
    asked = false;
  kitten.on('error', () => {});
  kitten.on('data', (data) => {
    inbox = Buffer.concat([
      inbox,
      typeof data === 'string' ? Buffer.from(data) : data,
    ]);
    for (let end = inbox.indexOf(10); end >= 0; end = inbox.indexOf(10)) {
      const header = JSON.parse(inbox.toString('utf8', 0, end)) as {
          bytes?: number;
          image?: Image;
          frame?: unknown;
        },
        size = header.bytes ?? 0;
      if (inbox.length < end + 1 + size) break;
      if (header.image)
        layers.set(header.image.layer, {
          image: header.image,
          pixels: Buffer.from(inbox.subarray(end + 1, end + 1 + size)),
        });
      if (header.frame) asked = true;
      inbox = inbox.subarray(end + 1 + size);
    }
  });
  say({ hello: { protocol: 1 } });
  say({ output: { scale: 1, refresh_us: 10000 } });
  say({ look: { visible: true, shape: 'default' } });
  function recordUntil(t: number, at: Point) {
    if (!layers.size) return;
    for (; shot < t * FPS; shot++) film.stdin.write(picture(at));
  }
  const clock = setInterval(() => {
    const t = seconds(),
      [x, y] = pointer(t),
      at: Point = [x - 32, y]; // Leave room for the kitten to overshoot on the right.
    if (at[0] !== last[0] || at[1] !== last[1]) {
      say({
        motion: {
          t: micros(),
          x: at[0],
          y: at[1],
          dx: at[0] - last[0],
          dy: at[1] - last[1],
        },
      });
      last = at;
    }
    for (; event < EVENTS.length && EVENTS[event][0] <= t; event++)
      say(report(EVENTS[event][1]));
    if (asked) {
      asked = false;
      say({ frame: { t: micros(), next: micros() + 10000 } });
    }
    recordUntil(t, at);
    if (t > END) {
      clearInterval(clock);
      film.stdin.end();
      kitten.destroy();
      server.close();
    }
  }, 10);
});
server.listen(join(dir, 'niri.companion'), () => {
  spawn(resolve(process.argv[2]), ['run'], {
    env: {
      ...process.env,
      NIRI_SOCKET: join(dir, 'niri.sock'),
      XDG_STATE_HOME: dir,
    },
    stdio: 'inherit',
  });
});
film.on('close', () => rmSync(dir, { recursive: true }));
