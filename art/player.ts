// SPDX-License-Identifier: GPL-3.0-or-later
// The page that plays the rendered sheets, opened as index.html.

import type { Action, Mode, Spec } from './acting.ts';
import { Acting } from './acting.ts';
import type { Skull } from './expression.ts';
import { express as drawExpression } from './expression.ts';
import { context, find } from './page.ts';

const stage = find('main', HTMLElement),
  canvas = find('canvas', HTMLCanvasElement),
  point = find('i', HTMLElement),
  ctx = context(canvas);
const message = find('small', HTMLElement),
  zoom = find('select', HTMLSelectElement);
const button = (id: string) => find(id, HTMLButtonElement);
const { min, max, round, sin, PI } = Math;
const {
  size,
  frames,
  angles,
  fps,
  pivot,
  entries,
  large = 0,
} = (await (await fetch('clips.json')).json()) as Spec & {
  size: number;
  large?: number;
};
canvas.width = canvas.height = size;
const prefix = 'body/';
const tracks = (await (await fetch('tracks.json')).json()) as Record<
  string,
  Skull[]
>;
const actor = new Acting(
  { frames, angles, fps, pivot, entries },
  innerWidth / 2,
  innerHeight / 2,
  min(224, innerWidth * 0.65),
);
const sheets = new Map<string, HTMLImageElement>();
// Retain only the current and adjacent high resolution sheets. The base frames
// remain available during fast turns and while a larger sheet is decoding.
const detailed = new Map<
  string,
  { img: HTMLImageElement; loading: boolean; ready: boolean }
>();
function detail(key: string, base: HTMLImageElement) {
  const hit = detailed.get(key);
  if (hit) {
    detailed.delete(key);
    detailed.set(key, hit);
    return hit.ready ? hit.img : null;
  }
  if (detailed.size >= 4) {
    const oldest = Array.from(detailed.keys()).find(
      (k) => !detailed.get(k)?.loading,
    );
    if (!oldest) return null;
    detailed.delete(oldest);
  }
  const entry = { img: new Image(), loading: true, ready: false };
  detailed.set(key, entry);
  entry.img.src = 'large/' + prefix + key + '.webp';
  entry.img
    .decode()
    .then(() => {
      entry.ready =
        entry.img.width === large * 8 &&
        entry.img.height === (base.height * large) / size;
      if (!entry.ready) throw Error(key);
    })
    .catch((e) => console.warn('Using base resolution', key, e))
    .finally(() => {
      entry.loading = false;
    });
  return null;
}
const interval = entries ? frames.run / entries : 0;
const lengths: Record<Mode, number> = { ...frames, pivot };
async function load(action: Mode, index: string | number) {
  const img = new Image();
  img.src = prefix + action + index + '.webp';
  await img.decode();
  if (
    img.width !== 8 * size ||
    img.height !== Math.ceil(lengths[action] / 8) * size
  )
    throw Error(img.src);
  sheets.set(action + index, img);
}
async function prepare() {
  const jobs: [action: Mode, index: string | number][] = [];
  if (pivot)
    for (const s of [-1, 1])
      for (let i = 0; i < frames.run; i += interval)
        jobs.push(['pivot', s + '_' + i]);
  for (let i = -angles; i <= angles; i++) jobs.push(['run', i]);
  for (const a of (Object.keys(frames) as Action[]).filter((a) => a !== 'run'))
    for (const s of [-1, 1]) jobs.push([a, (s * angles) / 2]);
  await Promise.all(
    Array.from({ length: 4 }, async () => {
      for (let job = jobs.pop(); job; job = jobs.pop()) await load(...job);
    }),
  );
}
try {
  await prepare();
} catch (e) {
  message.textContent = 'Could not load the sheets. Reload to try again.';
  throw e;
}
message.textContent =
  'Move gently to catch its eye. Click to bat, or pause for a nap.';
canvas.hidden = point.hidden = false;
let auto = true,
  slow = false,
  last = 0,
  t = 0,
  x = innerWidth / 2,
  y = innerHeight / 2,
  home = 0;
const clamp = (x: number, a: number, b: number) => min(b, max(a, x));
function toggle(v: boolean) {
  auto = v;
  home = t;
  stage.classList.toggle('ready', !v);
  button('#auto').setAttribute('aria-pressed', String(v));
  button('#follow').setAttribute('aria-pressed', String(!v));
}
button('#auto').onclick = () => toggle(true);
button('#follow').onclick = () => toggle(false);
const speed = button('#speed');
speed.onclick = () => {
  slow = !slow;
  speed.setAttribute('aria-pressed', String(slow));
};
button('#bg').onclick = () => document.body.classList.toggle('night');
function move(a: number, b: number) {
  actor.point(a, b);
  x = a;
  y = b;
}
stage.onpointermove = (e) => {
  if (!auto) move(e.clientX, e.clientY);
};
stage.onpointerdown = (e) => {
  toggle(false);
  move(e.clientX, e.clientY);
  actor.press();
};
function tick(stamp: number) {
  const delta = last ? clamp((stamp - last) / 1000, 0, 0.05) : 0;
  last = stamp;
  const dt = delta * (slow ? 0.32 : 1);
  t += dt;
  if (auto) {
    const u = (t - home) % 11.5;
    const a = clamp((u - 0.45) / 3.8, 0, 1) * 4 * PI;
    move(
      innerWidth * (0.5 + 0.31 * sin(a)),
      innerHeight * (0.5 + 0.065 * sin(a * 2)),
    );
  }
  const width = min(+zoom.value, innerWidth * 0.65);
  const { key, id, attention } = actor.step(dt, width);
  const { cx, cy } = actor;
  const pixels = round(width * devicePixelRatio);
  const base = sheets.get(key);
  if (!base) throw Error('Missing sheet ' + key);
  const img = (large && pixels > size ? detail(key, base) : null) || base;
  const tile = img.width / 8;
  const resolution = min(pixels, large || size);
  if (canvas.width !== resolution) canvas.width = canvas.height = resolution;
  ctx.clearRect(0, 0, resolution, resolution);
  ctx.drawImage(
    img,
    (id % 8) * tile,
    Math.floor(id / 8) * tile,
    tile,
    tile,
    0,
    0,
    resolution,
    resolution,
  );
  ctx.save();
  ctx.scale(resolution / 116, resolution / 116);
  drawExpression(
    ctx,
    tracks[key][id],
    actor.mode,
    id / (lengths[actor.mode] - 1),
    { ...attention, dark: document.body.classList.contains('night') },
  );
  ctx.restore();
  canvas.dataset.action = actor.mode;
  const left = clamp(
    cx - width * 0.5,
    -width * 0.18,
    innerWidth - width * 0.82,
  );
  const top = clamp(
    cy - width * 0.5,
    -0.17 * width,
    innerHeight - 0.81 * width,
  );
  const snap = (v: number) => round(v * devicePixelRatio) / devicePixelRatio;
  canvas.style.width = width + 'px';
  canvas.style.transform =
    'translate3d(' + snap(left) + 'px,' + snap(top) + 'px,0)';
  point.style.transform =
    'translate3d(' + (x - 4.5) + 'px,' + (y - 4.5) + 'px,0)';
  requestAnimationFrame(tick);
}
requestAnimationFrame(tick);
