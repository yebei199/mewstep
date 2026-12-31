// SPDX-License-Identifier: GPL-3.0-or-later
import type { Attention, Mode } from './acting.ts';
import { portrait } from './portrait.ts';

/** The projected skull in one frame. Position is a share of the tile. */
export type Skull = [
  x: number,
  y: number,
  heading: number,
  roll: number,
  blink: number,
  angle: number,
];
const { sin, cos, max, min, PI } = Math;
const ease = (x: number) => {
  const a = max(0, min(1, x));
  return a * a * (3 - 2 * a);
};
const tuft = new Path2D(
  'M-8 -3 Q0 -7 8 -3 L9 5 L6 4 Q6 9 4 10 L4 8 Q2 11 0 14 Q-3 11 -4 7 L-5 9 L-6 4 L-9 6Z',
);

const seated: Mode[] = ['idle', 'lie', 'sleep', 'tap'];
/** From 0, up, to 1, lying down. */
function resting(action: Mode, phase: number) {
  if (action === 'sleep') return 1;
  return action === 'lie' ? phase : 0;
}

// The offline sheets and interactive player use the same head attachment and eyelids.
export function express(
  c: CanvasRenderingContext2D,
  pose: Skull,
  action: Mode,
  phase: number,
  attention: Partial<Attention> & { dark?: boolean } = {},
) {
  const [x, y, heading, roll, blink, angle] = pose;
  const yaw = angle + heading;
  const side = Math.sign(angle);
  const rest = resting(action, phase);
  const droop = ease((rest - 0.28) / 0.72);
  const reach = action === 'tap' ? sin(phase * PI) ** 2 : 0;
  const glance = seated.includes(action)
    ? (attention.look ?? 0) * (1 - droop)
    : 0;
  const gaze = yaw - 0.32 * sin(yaw) + glance - side * 0.16 * droop;
  const curious = attention.interest ?? 0.65;
  const tilt =
    roll * 0.48 +
    side * (droop * 0.09 + reach * 0.07) +
    (attention.tilt ?? 0) * (1 - droop);
  c.save();
  c.translate(
    x * 116 - 1.7 * sin(yaw) + glance * 4 + side * (reach * 2 + droop * 2),
    y * 116 - 1.7 + droop * 5.3 + reach * 2,
  );
  c.save();
  c.globalCompositeOperation = 'source-atop';
  c.translate(-2.5 * sin(yaw), 10);
  c.rotate(0.22 * sin(yaw));
  c.scale(0.87 - 0.32 * Math.abs(sin(yaw)), 0.86);
  c.globalAlpha = ease((cos(yaw) - 0.18) * 2.3) * (1 - droop);
  c.fillStyle = '#fff9eb';
  c.fill(tuft);
  c.restore();
  // The forepaws tuck under the cheek as the weight settles.
  if (droop > 0) {
    c.save();
    c.globalAlpha = droop;
    c.fillStyle = '#fff9eb';
    for (const offset of [-5, 4]) {
      c.beginPath();
      c.ellipse(offset - side * 2, 11.3, 4.2, 2.55, 0, 0, 2 * PI);
      c.fill();
    }
    c.restore();
  }
  const close = ease((rest - 0.26) / 0.32);
  portrait(c, [0, 0], {
    gaze,
    tilt,
    dark: attention.dark ?? false,
    sleep: droop,
    interest: (1 - close) * curious,
    blink: max(attention.blink ?? blink, close),
    eyeX: attention.eyeX ?? 0.7 * sin(gaze),
    eyeY: attention.eyeY ?? 0.42,
    flick: (attention.flick ?? 0) * (1 - droop),
  });
  c.restore();
}
