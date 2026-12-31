// SPDX-License-Identifier: GPL-3.0-or-later
import { drawing } from './face.ts';

const { sin, cos, abs, max, min } = Math;
const ease = (x: number) => {
  const a = max(0, min(1, x));
  return a * a * (3 - 2 * a);
};
const ink = '#171623';
const cheek = new Path2D(
  'M-18 1 C-18 -9 -11 -15.6 0 -15.6 S18 -9 18 1 Q18 3 19.7 4.1 L18.1 4.45 Q18.5 5.8 19.6 6.55 Q18 7.3 16.6 7 C14 11.3 7.8 13 0 13 S-14 11.3 -16.6 7 Q-18 7.3 -19.6 6.55 Q-18.5 5.8 -18.1 4.45 L-19.7 4.1 Q-18 3 -18 1Z',
);
const ear = new Path2D(
  'M-7 -2 Q-3 -8 3.8 -10.2 Q5.5 -10.8 6.1 -8.65 Q8 -2 5.5 5Z',
);
const shell = new Path2D('M-2.4 -3.6 Q.9 -6.6 3.65 -7.3 Q4.7 -5.1 4.55 -.9Z');
const nose = new Path2D(
  'M-1.23 0 Q0 -.45 1.23 0 C1.62 .35 .62 1.28 0 1.34 C-.62 1.28 -1.62 .35 -1.23 0',
);
// Draw a rounded upper lid and a heavier lower arc in eye-local coordinates.
const opening = new Path2D(
  'M-1 .06 C-.98 -.63 -.59 -.96 .06 -.96 C.67 -.96 1 -.56 1 .01 C1 .54 .67 1 .04 1 C-.62 1 -1 .62 -1 .06Z',
);
const restingLid = new Path2D(
  'M-3.34 -.42 Q-.3 1.72 3.34 -.42 Q.24 2.96 -3.34 -.42',
);

interface Face {
  gaze: number;
  tilt: number;
  interest: number;
  blink: number;
  eyeX: number;
  eyeY: number;
  sleep?: number;
  flick?: number;
  dark?: boolean;
}
/** An open eye in its own coordinates. */
function drawEye(
  c: CanvasRenderingContext2D,
  { interest, eyeX, eyeY }: Pick<Face, 'interest' | 'eyeX' | 'eyeY'>,
  open: number,
  small: number,
) {
  const { fill, oval } = drawing(c);
  c.clip(opening);
  const lids = new Path2D();
  lids.moveTo(-1, -0.62 * open);
  lids.quadraticCurveTo(0, 0.39 - 1.8 * open, 1, -0.62 * open);
  lids.lineTo(1, open);
  lids.quadraticCurveTo(0, open + 0.38, -1, open);
  c.clip(lids);
  const iris = c.createLinearGradient(-0.12, -0.73, 0.16, 1);
  iris.addColorStop(0, '#483138');
  iris.addColorStop(0.44, small > 0.5 ? '#ffc356' : '#b76b29');
  iris.addColorStop(0.78, '#f7b546');
  iris.addColorStop(1, '#ffe898');
  fill(opening, iris);
  const pupil = 0.685 + 0.154 * interest - 0.22 * small;
  const dx = (1 - pupil) * eyeX * 0.84,
    dy = -0.19 + (1 - pupil) * eyeY * 0.8;
  const shade = c.createLinearGradient(0, -0.95, 0, 0.65);
  shade.addColorStop(0, '#282434');
  shade.addColorStop(0.6, '#0c0b18');
  shade.addColorStop(1, '#080916');
  oval(dx, dy, pupil, pupil * 1.13, shade);
  c.globalAlpha *= ease((open - 0.24) / 0.54);
  oval(
    -0.33 + dx * 0.4,
    -0.36 + dy * 0.28,
    0.215 + 0.071 * small,
    0.173 + 0.077 * small,
    '#fffaf0',
    -0.56,
  );
}
/** How large a pixel is in drawing units, and from 0 to 1 how small that makes the head. */
function resolution(c: CanvasRenderingContext2D) {
  const matrix = c.getTransform();
  const pixel = 1 / Math.hypot(matrix.a, matrix.b);
  return { pixel, small: ease((pixel - 0.9) / 2.3) };
}
/** The two whiskers of one side. */
function drawWhiskers(
  c: CanvasRenderingContext2D,
  start: number,
  end: number,
  sleep: number,
  color: string,
  { pixel, small }: ReturnType<typeof resolution>,
) {
  const { line } = drawing(c);
  for (const [y, delta] of [
    [6.22, -1.18],
    [7.94, 1.74],
  ] as const) {
    const strand = new Path2D();
    strand.moveTo(start, y);
    strand.quadraticCurveTo(
      18,
      y + delta * 0.14,
      end,
      y + delta + sleep * 1.15,
    );
    line(strand, max(0.47, 0.69 * pixel), color);
    c.save();
    c.clip(cheek);
    c.globalAlpha *= 0.61 - 0.47 * small;
    line(strand, max(0.39, 0.5 * pixel), '#d0c5bc');
    c.restore();
  }
}
// One scale unit is about a third of a pixel on the smallest sprite.
export function portrait(
  c: CanvasRenderingContext2D,
  center: [x: number, y: number],
  {
    gaze,
    tilt,
    interest,
    blink,
    eyeX,
    eyeY,
    sleep = 0,
    flick = 0,
    dark = false,
  }: Face,
) {
  const { fill, line } = drawing(c);
  const size = resolution(c);
  const { pixel, small } = size;
  const yaw = sin(gaze),
    front = cos(gaze);
  c.save();
  c.translate(...center);
  c.rotate(tilt);
  c.scale(1 + 0.11 * small, 1 + 0.08 * small);
  for (const s of [-1, 1]) {
    const far = s * yaw;
    c.save();
    c.scale(s, 1);
    c.translate(10.9 - 3.3 * yaw * yaw - 2.2 * far, -8.94 - 1.05 * far);
    c.scale(1 - 0.19 * abs(yaw), 1 - 0.11 * far);
    c.rotate(
      0.06 + 0.23 * sleep - 0.11 * interest + (s < 0 ? 0.22 * flick : 0),
    );
    fill(ear, ink);
    fill(shell, '#b77b82');
    c.restore();
  }
  fill(cheek, ink);
  const tip = yaw * (10.4 + 2.5 * (1 - front));
  c.save();
  c.clip(cheek);
  for (const s of [-1, 1]) {
    const facing = 0.88 * front - 0.48 * s * yaw;
    if (facing <= 0) continue;
    const rx = ease(facing / 0.59);
    const r = 3.94 + 0.31 * interest + 1.12 * small;
    c.save();
    c.translate(s * 7.5 * front + 10.9 * yaw, 2.06 + s * 0.34 * yaw);
    c.scale(rx, 1);
    const open = 1 - blink;
    if (open < 0.22) {
      fill(restingLid, '#f1cb90');
      line(restingLid, max(0.38, pixel * 0.65), '#f1cb90');
    } else {
      c.scale(r, r);
      c.rotate(-0.056 * s);
      drawEye(c, { interest, eyeX, eyeY }, open, small);
    }
    c.restore();
  }
  c.save();
  c.translate(tip, 6.36);
  c.scale(1 - 0.25 * abs(yaw), 1);
  fill(nose, '#ffb8ab');
  c.restore();
  c.restore();
  // Dark outer strokes cross the silhouette. Short silver roots keep them legible on dark fur.
  for (const s of [-1, 1]) {
    const far = s * yaw;
    const visible = ease((front - 0.53 * far + 0.14) / 0.48);
    if (!visible) continue;
    c.save();
    c.scale(s, 1);
    c.globalAlpha *= visible;
    const start = 12.1 + s * tip * 0.39;
    const end = 23.6 + small * 2.1 - 2 * far;
    drawWhiskers(c, start, end, sleep, dark ? '#cbc4be' : ink, size);
    c.restore();
  }
  c.restore();
}
