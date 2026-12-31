// SPDX-License-Identifier: GPL-3.0-or-later
// A bamboo knitting needle with a little scarf on it. Its point is at (0, 0) and it lies down to
// the right at 45°. The scarf hangs from it and swings; the needle itself never moves.
import type { Ctx, Point } from './skeleton.ts';

/** Traces the outline of something. */
type Shape = (c: Ctx) => void;
/** Half the side of a square around the point that holds all of it. */
export const REACH = 46;
/** How far the end of the scarf swings to either side, and in how many steps it is drawn. */
export const SWING = 9,
  STEPS = 73;

const INK = '#2a2631',
  CORAL = '#f2705f',
  DEEP = '#cf5344',
  SHINE = '#ffd0c6',
  CREAM = '#ffeed2';
const WOOD = '#e3b373',
  LIGHT = '#f0c98d',
  SHADE = '#cf9550',
  TIP = '#8a5a2b';
const LENGTH = 34,
  HALF = 1.6,
  TAPER = 10,
  KNOB = { at: 35.4, radius: 3.8 };
/** The stitches around the needle. The scarf hangs from the middle one. */
const STITCHES = [20.2, 24.2, 28.2],
  HANG = STITCHES[1] * Math.SQRT1_2;
/** Half the width of the scarf, the end of its cloth, the end of its fringe and where that is. */
const WIDE = 4.9,
  CLOTH = 15.4,
  FRINGE = 19.2,
  STRANDS = [-3.75, -1.25, 1.25, 3.75];

/** A place on the scarf, seen from its upper end. The further down, the more it swings. */
function place(swing: number, x: number, y: number): Point {
  const k = Math.max(0, y) / 19;
  return [
    HANG + x + swing * k ** 1.5,
    HANG + y - Math.abs(swing) * k * k * 0.18,
  ];
}
/** Where the thread is tied, behind the cloth: the scarf hides it when the two are not in step. */
export const knot = (swing: number) => place(swing, 1.5, 11.5);

function shaft(c: Ctx) {
  c.beginPath();
  c.moveTo(0, 0);
  c.quadraticCurveTo(TAPER * 0.55, -HALF * 0.8, TAPER, -HALF);
  c.lineTo(LENGTH, -HALF);
  c.lineTo(LENGTH, HALF);
  c.lineTo(TAPER, HALF);
  c.quadraticCurveTo(TAPER * 0.55, HALF * 0.8, 0, 0);
  c.closePath();
}
function knob(c: Ctx) {
  c.beginPath();
  c.arc(KNOB.at, 0, KNOB.radius, 0, Math.PI * 2);
}
const stitch =
  (x: number): Shape =>
  (c) => {
    c.beginPath();
    c.ellipse(x, 0, 1.55, 3.3, 0.18, 0, Math.PI * 2);
  };
/** A shape that lies along the needle. */
const along =
  (shape: Shape): Shape =>
  (c) => {
    c.save();
    c.rotate(Math.PI / 4);
    shape(c);
    c.restore();
  };
function inside(c: Ctx, shape: Shape, paint: () => void) {
  c.save();
  shape(c);
  c.clip();
  paint();
  c.restore();
}

function scarf(swing: number) {
  const outline =
    (points: Point[]): Shape =>
    (c) => {
      c.beginPath();
      for (const p of points) c.lineTo(...place(swing, ...p));
    };
  /** A line across the scarf that sags a little, and one down its side. */
  const across = (from: number, to: number, y: number): Point[] =>
    Array.from({ length: 9 }, (_, i) => [
      from + ((to - from) * i) / 8,
      y + 0.5 * Math.sin((Math.PI * i) / 8),
    ]);
  const down = (x: number, from: number, to: number): Point[] =>
    Array.from({ length: 9 }, (_, i) => [x, from + ((to - from) * i) / 8]);
  return {
    // Its upper edge follows the needle.
    cloth: outline([
      [-WIDE, -WIDE],
      ...down(WIDE, WIDE, CLOTH),
      ...down(-WIDE, CLOTH, -WIDE),
    ]),
    stripe: outline([...across(-9, 9, 7.4), ...across(9, -9, 11)]),
    hem: outline([
      [-9, 14.6],
      [9, 14.6],
    ]),
    fringe: STRANDS.map((x) =>
      outline([
        [x, 15],
        [x * 1.06, FRINGE],
      ]),
    ),
  };
}

export function drawNeedle(c: Ctx, scale: number, swing: number) {
  const { cloth, stripe, hem, fringe } = scarf(swing);
  c.save();
  c.scale(scale, scale);
  c.lineJoin = c.lineCap = 'round';

  // White paper with a shadow, then a dark edge: it stands out on light and dark windows.
  const border = (width: number, color: string) => {
    c.fillStyle = c.strokeStyle = color;
    c.lineWidth = width;
    for (const part of [
      cloth,
      ...[shaft, knob, ...STITCHES.map(stitch)].map(along),
    ]) {
      part(c);
      c.closePath();
      c.stroke();
      c.fill();
    }
    c.lineWidth = width + 2;
    for (const strand of fringe) {
      strand(c);
      c.stroke();
    }
  };
  c.save();
  c.shadowColor = '#0005';
  c.shadowBlur = 2.4 * scale;
  c.shadowOffsetY = scale;
  border(4.4, '#fff');
  c.restore();
  border(1.7, INK);

  c.strokeStyle = CORAL;
  c.lineWidth = 1.7;
  for (const strand of fringe) {
    strand(c);
    c.stroke();
  }
  inside(c, cloth, () => {
    c.fillStyle = CORAL;
    cloth(c);
    c.fill();
    c.fillStyle = CREAM;
    stripe(c);
    c.fill();
    c.strokeStyle = DEEP;
    c.lineWidth = 0.8;
    hem(c);
    c.stroke();
  });

  // The needle lies on the scarf. Lit from above; the darker point is easier to aim with.
  c.rotate(Math.PI / 4);
  c.strokeStyle = INK;
  c.lineWidth = 1.7;
  for (const part of [shaft, knob]) {
    part(c);
    c.stroke();
  }
  inside(c, shaft, () => {
    c.fillStyle = WOOD;
    c.fillRect(0, -HALF, LENGTH, HALF * 2);
    c.fillStyle = LIGHT;
    c.fillRect(0, -HALF, LENGTH, HALF * 0.8);
    c.fillStyle = SHADE;
    c.fillRect(0, HALF * 0.4, LENGTH, HALF);
    const tip = c.createLinearGradient(0, 0, TAPER, 0);
    tip.addColorStop(0, TIP);
    tip.addColorStop(1, `${TIP}00`);
    c.fillStyle = tip;
    c.fillRect(0, -HALF, TAPER, HALF * 2);
  });
  c.lineWidth = 1.5;
  c.fillStyle = CORAL;
  for (const x of STITCHES) {
    stitch(x)(c);
    c.stroke();
    c.fill();
  }
  inside(c, knob, () => {
    const { at, radius } = KNOB;
    c.fillStyle = DEEP;
    c.fillRect(at - radius, -radius, radius * 2, radius * 2);
    c.fillStyle = CORAL;
    c.beginPath();
    c.arc(at - 0.8, -0.8, radius * 1.02, 0, Math.PI * 2);
    c.fill();
    c.fillStyle = SHINE;
    c.beginPath();
    c.arc(at - radius * 0.42, 0, radius * 0.24, 0, Math.PI * 2);
    c.fill();
  });
  c.restore();
}
