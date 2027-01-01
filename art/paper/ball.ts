// SPDX-License-Identifier: GPL-3.0-or-later
// The ball of yarn: a sphere wound with a few thick strands, cream paper in the gaps, and its
// loose end. Units are those of the kitten, with the middle of the ball at (0, 0).
import type { Ctx, Picture, Point } from './skeleton.ts';

type Vector = [x: number, y: number, z: number];
const R = 32,
  CORAL = [242, 112, 95],
  CREAM = [255, 241, 222],
  /** Width of the loose end. */
  WIDTH = 8;
/** Half a gap and the distance between two, as angles on the sphere. */
const GAP = 0.058,
  PITCH = 0.52,
  /** How wide the gap is where one bundle casts its shadow on the other. */
  SHADOW = 0.085,
  /** How far every strand bulges at the silhouette, and the coral left unbroken along it. */
  BULGE = 0.05,
  RIM = 0.11;
/** Each point of the sphere belongs to the first bundle that reaches it: a belt over the rest. */
const unit = ([x, y, z]: Vector): Vector => {
  const d = Math.hypot(x, y, z);
  return [x / d, y / d, z / d];
};
const BUNDLES = [
  { axis: unit([0.62, 0.72, 0.3]), half: 0.52 },
  { axis: unit([-0.72, 0.62, 0.3]), half: Math.PI },
];

/** How far this point of the sphere is from the nearest gap between two strands. */
function clearance([x, y, z]: Vector): number {
  let over = 9;
  for (const { axis, half } of BUNDLES) {
    const dot = x * axis[0] + y * axis[1] + z * axis[2],
      lat = Math.abs(Math.asin(Math.max(-1, Math.min(1, dot))));
    if (lat > half) {
      over = Math.min(over, lat - half);
      continue;
    }
    // Gaps at half steps: a strand runs through the middle.
    const s = lat / PITCH + 0.5,
      mid = Math.abs(s - Math.round(s)) * PITCH;
    return Math.min(mid, half - lat, over - (SHADOW - GAP));
  }
  return 0;
}
/** The colour at a point of the picture of the ball, or null beside it. */
function colour(x: number, y: number, spin: number): number[] | null {
  const r = Math.hypot(x, y);
  if (r > 1.06) return null;
  const cs = Math.cos(spin),
    sn = Math.sin(spin),
    X = x * cs - y * sn,
    Y = x * sn + y * cs;
  const full = Math.min(
      1,
      Math.max(0, clearance([X / (r || 1), Y / (r || 1), 0])) / (PITCH / 2),
    ),
    edge = 1.03 - BULGE * (1 - Math.sqrt(1 - (1 - full) ** 2));
  if (r > edge) return null;
  if (r > edge - RIM) return CORAL;
  const out = Math.max(1, r),
    z = Math.sqrt(Math.max(0, 1 - r * r));
  return clearance([X / out, Y / out, z]) < GAP ? CREAM : CORAL;
}

const SAMPLES = 4;
/** One pixel of a picture of `n` pixels, red to alpha, averaged over its samples. */
function pixel(i: number, j: number, n: number, spin: number, k: number) {
  const sum = [0, 0, 0],
    at = (v: number, sample: number) =>
      (v + (sample + 0.5) / SAMPLES - n / 2) / (R * k);
  let hit = 0;
  for (let t = 0; t < SAMPLES * SAMPLES; t++) {
    const found = colour(
      at(i, t % SAMPLES),
      -at(j, Math.floor(t / SAMPLES)),
      spin,
    );
    if (!found) continue;
    hit++;
    for (let m = 0; m < 3; m++) sum[m] += found[m];
  }
  return hit
    ? [...sum.map((v) => v / hit), (255 * hit) / (SAMPLES * SAMPLES)]
    : [0, 0, 0, 0];
}

let canvas: HTMLCanvasElement | null = null;
/** The wound sphere, smoothed by taking several samples per pixel of `k` per unit. */
function sphere(spin: number, k: number): HTMLCanvasElement {
  canvas ??= document.createElement('canvas');
  const n = Math.ceil(R * 2 * k) + 6;
  canvas.width = canvas.height = n;
  const g = canvas.getContext('2d');
  if (!g) throw new Error('no 2D canvas');
  const img = g.createImageData(n, n);
  for (let j = 0; j < n; j++)
    for (let i = 0; i < n; i++)
      img.data.set(pixel(i, j, n, spin, k), (j * n + i) * 4);
  g.putImageData(img, 0, 0);
  return canvas;
}

/** A point of a cubic Bézier curve. */
function bezier(t: number, [a, b, c, d]: Point[]): Point {
  const u = 1 - t;
  return [0, 1].map(
    (i) =>
      u * u * u * a[i] +
      3 * u * u * t * b[i] +
      3 * u * t * t * c[i] +
      t * t * t * d[i],
  ) as Point;
}
/** Both shapes of the loose end start under the ball, here. */
const FOOT: Point = [0, 27];
/** Lying on the ground ahead of the ball and curled up at its end. */
const curled = (u: number): Point =>
  u < 0.65
    ? bezier(u / 0.65, [FOOT, [30, 31], [66, 36], [66, 15]])
    : bezier((u - 0.65) / 0.35, [
        [66, 15],
        [66, 1],
        [46, 2],
        [49, 13],
      ]);
/** Streaming behind the rolling ball in a wave that runs once for each turn. */
const trailing = (u: number, spin: number): Point => [
  FOOT[0] - 68 * u,
  FOOT[1] - 4 * u + 5 * u * Math.sin(5 * u - spin),
];
/**
 * The middle of the loose end from the ball to its tip. `loose` runs from 1, curled ahead, through
 * 0, drawn in, to -1, trailing behind. It turns round the ball with the kitten.
 */
export function looseEnd(
  { loose, spin, turn }: Pick<Picture, 'loose' | 'spin' | 'turn'>,
  pieces = 40,
): Point[] {
  const length = Math.min(1, Math.abs(loose)),
    ahead = Math.cos(turn * Math.PI);
  return Array.from({ length: pieces + 1 }, (_, i) => {
    const u = (length * i) / pieces,
      [x, y] = loose > 0 ? curled(u) : trailing(u, spin);
    return [x * ahead, y];
  });
}

/** The ball turns with `spin`; the loose end does not. */
export function drawYarn(c: Ctx, frame: Picture, k: number) {
  c.save();
  c.beginPath();
  for (const p of looseEnd(frame)) c.lineTo(...p);
  c.strokeStyle = `rgb(${CORAL})`;
  c.lineWidth = WIDTH;
  c.lineCap = c.lineJoin = 'round';
  c.stroke();
  c.scale(Math.cos(frame.turn * Math.PI) < 0 ? -1 : 1, 1);
  const ball = sphere(frame.spin, k),
    n = ball.width;
  c.drawImage(ball, -n / 2 / k, -n / 2 / k, n / k, n / k);
  c.restore();
}
