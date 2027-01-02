// SPDX-License-Identifier: GPL-3.0-or-later
// The ball of yarn: a sphere wound with a few thick strands, cream paper in the gaps, and its
// loose end. Units are those of the kitten, with the middle of the ball at (0, 0).
import type { Ctx, Picture, Point } from './skeleton.ts';

type Vector = [x: number, y: number, z: number];
/** Its radius. */
export const R = 32;
const CORAL = [242, 112, 95],
  CREAM = [255, 241, 222],
  /** Width of the loose end. */
  WIDTH = 8;
/** Half a gap and the distance between two, as angles on the sphere. */
const GAP = 0.058,
  PITCH = 0.52,
  /** How wide the gap is where one bundle casts its shadow on the other. */
  SHADOW = 0.085,
  /** The coral left unbroken along the silhouette. */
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
/** Whether a point of the picture of the ball is in a gap between two strands. */
function between(x: number, y: number): boolean {
  const r = Math.hypot(x, y);
  // Unbroken coral along the silhouette.
  if (r > 1 - RIM) return false;
  return clearance([x, y, Math.sqrt(1 - r * r)]) < GAP;
}

const SAMPLES = 4;
/**
 * The gaps between the strands, with the radius of the ball as `long` pixels. The program lays them over every ball it
 * shows, turned as far as the ball has rolled.
 */
export function drawGaps(c: Ctx, long: number) {
  const n = 2 * long,
    img = c.createImageData(n, n),
    at = (v: number, sample: number) =>
      (v + (sample + 0.5) / SAMPLES) / long - 1;
  for (let i = 0; i < n * n; i++) {
    let hit = 0;
    for (let t = 0; t < SAMPLES * SAMPLES; t++)
      hit += Number(
        between(
          at(i % n, t % SAMPLES),
          -at(Math.floor(i / n), Math.floor(t / SAMPLES)),
        ),
      );
    img.data.set([...CREAM, (255 * hit) / (SAMPLES * SAMPLES)], i * 4);
  }
  c.putImageData(img, 0, 0);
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

/** The middle of the ball. It changes sides while the kitten turns round. */
export const middle = ({
  parts: { yarn },
  turn,
}: Pick<Picture, 'parts' | 'turn'>): Point => [
  yarn[0] * Math.cos(turn * Math.PI),
  yarn[1],
];

/** The ball without the gaps between its strands, and its loose end, which does not turn with it. */
export function drawYarn(c: Ctx, frame: Picture) {
  c.save();
  c.beginPath();
  for (const p of looseEnd(frame)) c.lineTo(...p);
  c.strokeStyle = c.fillStyle = `rgb(${CORAL})`;
  c.lineWidth = WIDTH;
  c.lineCap = c.lineJoin = 'round';
  c.stroke();
  c.beginPath();
  c.arc(0, 0, R * 1.01, 0, 2 * Math.PI);
  c.fill();
  c.restore();
}
