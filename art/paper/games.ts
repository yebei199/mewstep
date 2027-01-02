// What the kitten does with its ball on a line of text while nobody types, and the bridges between these movements. The
// place that the program moves stays where it is. Whenever the ball goes forward or back on the ground, it rolls.

import { R } from './ball.ts';
import type { Clip, Frame } from './motion.ts';
import {
  breathe,
  bridge,
  bump,
  clamp,
  ease,
  frame,
  pose,
  pulse,
  reach,
  SPIN,
  TAU,
  uncover,
} from './motion.ts';
import { fold, tuck } from './moves.ts';
import type { LegName, Parts } from './skeleton.ts';
import { LEGS, TAIL } from './skeleton.ts';

/** How far the loose end of the yarn lies ahead of a resting ball. */
const LOOSE = 0.36;
const round = (t: number, seconds: number) =>
  ((t % seconds) + seconds) % seconds;
/** Let the tail swing, the tip most. */
function swish(q: Parts, size: number, a: number) {
  for (let i = 0; i < TAIL; i++) {
    const k = i / (TAIL - 1);
    q.tail[3 + i] += size * k * k * Math.sin(a - 2 * k);
  }
}
/** Roll the ball this far along the ground. Returns by how much that turns it. */
function roll(q: Parts, far: number): number {
  q.yarn[0] += far;
  return far / R;
}

/** Crouch with a paw on the ball. One round takes four seconds, a breath two. */
export function wait(t: number): Frame {
  const p = pose('wait'),
    q = p.parts,
    u = round(t, 4),
    b = Math.sin(TAU * (t / 2));
  for (const i of [1, 2, 3]) {
    q.spine[i * 3 + 1] -= 0.8 * b;
    q.spine[i * 3 + 2] += 0.8 * b;
  }
  q.head[1] -= 0.8 * b;
  swish(q, 0.3, TAU * (t / 4));
  return frame(p, {
    blink: pulse(u, 2.6, 0.14),
    look: [0.95, 0.6],
    loose: LOOSE,
  });
}
/** How high a paw is that is raised slowly and comes down fast, from 0 to 1. */
const slap = (u: number) =>
  u <= 0 || u >= 1
    ? 0
    : ease(clamp(u / 0.62)) * (1 - clamp((u - 0.7) / 0.3) ** 2);
/** The rump up, slap the ball twice and wait what it does. One round takes 1.6 seconds. */
export function play(t: number): Frame {
  const p = pose('play'),
    q = p.parts,
    u = round(t, 1.6),
    tap = slap(u / 0.48) + slap((u - 0.48) / 0.48),
    a = TAU * (t / 1.6);
  // Each slap rolls the ball a little to and fro under the paw.
  const spin = roll(q, 7.5 * Math.sin(TAU * clamp(u / 1.4)) * bump(u, 0, 1.4));
  reach(
    q.nearfore,
    2 + 6 * tap + 0.5 * q.yarn[0] - 28.5,
    -46 * tap,
    -0.7 * tap,
  );
  q.head[1] += 3 * tap;
  q.head[4] += 2.5 * Math.sin(2 * a);
  // The rump wiggles.
  const wiggle = Math.sin(3 * a) * bump(u, 0.7, 1.6);
  for (const [i, k] of [1, 0.8, 0.4].entries())
    q.spine[i * 3] += 4 * wiggle * k;
  for (const leg of ['nearhind', 'farhind'] as const)
    for (const [i, k] of [1, 0.5, 0.1].entries())
      q[leg][i * 3] += 4 * wiggle * k;
  q.tail[0] += 4 * wiggle;
  swish(q, 0.22, a);
  return frame(p, { spin, look: [0.95, 0.75], ear: 0.05, loose: LOOSE });
}
/** On the back, hug the ball and kick it. One round takes two seconds. */
export function kick(t: number): Frame {
  const p = pose('kick'),
    q = p.parts,
    u = round(t, 2),
    wild = bump(u, 0.1, 1.5),
    a = TAU * 4 * u;
  // The hind feet rub the ball in turn, which turns it between the paws.
  reach(q.nearhind, 9 * wild * Math.cos(a), 11 * wild * Math.sin(a));
  reach(q.farhind, -9 * wild * Math.cos(a), -11 * wild * Math.sin(a) - 2);
  const held = 2.2 * wild * Math.sin(a + 0.6);
  q.yarn[1] += held;
  reach(q.nearfore, 0, held);
  reach(q.farfore, 0, held);
  q.head[4] += 4 * Math.sin(TAU * (t / 2)) * (1 - wild);
  q.head[0] += 2 * wild * Math.sin(a / 2);
  breathe(q, Math.sin(TAU * t), 0.5);
  swish(q, 0.35, TAU * (t / 2));
  return frame(p, {
    spin: 0.35 * wild * Math.sin(a),
    look: [-0.8, 0.5],
    ear: 0.25 * wild,
    blink: pulse(u, 1.75, 0.12),
    loose: 0,
  });
}
/** Asleep with the chin on the ball. One breath takes four seconds. */
export function nap(t: number): Frame {
  const p = pose('nap'),
    b = Math.sin(TAU * (t / 4)),
    q = p.parts;
  for (const i of [1, 2, 3]) {
    q.spine[i * 3 + 1] -= 1.5 * b;
    q.spine[i * 3 + 2] += 1.5 * b;
  }
  q.head[1] -= 0.8 * b;
  return frame(p, { ear: 0.08, loose: LOOSE });
}

const GROUND = 27.5;
/** The share of a roll in which the ball passes the face. */
const LIFTED = 0.66;
/** Whether a paw stands on the line. */
const stands = (leg: number[]) => leg[13] + leg[15] > GROUND - 8;
/** Feet that change their place step there, and the ball rolls there. */
function step(from: Clip, to: Clip, list: Frame[]): Frame[] {
  const a = from(0),
    b = to(0),
    far = (k: LegName) => Math.abs(a.parts[k][12] - b.parts[k][12]),
    steps = LEGS.filter(
      (k) => stands(a.parts[k]) && stands(b.parts[k]) && far(k) > 6,
    ),
    start = a.parts.extra[SPIN] - a.parts.yarn[0] / R;
  return list.map((f, i) => {
    const u = (i + 1) / (list.length + 1);
    for (const k of steps)
      reach(f.parts[k], 0, -Math.min(10, far(k) / 3) * bump(u, 0, 0.66));
    f.parts.extra[SPIN] = start + f.parts.yarn[0] / R;
    return { ...f, front: [...new Set([...a.front, ...b.front])] };
  });
}
/** From one crouch to another. */
export const shift = (from: Clip, to: Clip, n: number): Frame[] =>
  step(from, to, uncover(from, to, bridge(from, to, n)));

/** Both paws around the ball and the rump down, about to roll over. */
const grab: Clip = (t) => {
  const f = wait(0),
    q = f.parts;
  reach(q.farfore, 104, -38, -0.6);
  reach(q.nearfore, 8, -2);
  q.head[0] += 10;
  q.head[1] += 4 + 0 * t;
  q.head[4] += 8;
  return { ...f, front: ['nearfore', 'farfore'] };
};
/** Carry the ball past the face, in front of it, or it would be out of sight while the kitten rolls over. */
function lift(f: Frame, u: number): Frame {
  const high = 16 * bump(u, 0, LIFTED);
  f.parts.yarn[1] -= high;
  for (const k of ['nearfore', 'farfore'] as const) reach(f.parts[k], 0, -high);
  return u < LIFTED
    ? { ...f, lifted: true, front: ['farfore', 'nearfore'] }
    : f;
}
/** Grab the ball and roll onto the back with it. */
export function tumble(from: Clip, to: Clip, n: number): Frame[] {
  const first = Math.round(n * 0.3),
    rest = n - first,
    held = grab(0).front,
    down = shift(from, grab, first).map((f, i) => ({
      ...f,
      // The far paw comes out from behind the near leg.
      front: i < first / 2 ? from(0).front : held,
    })),
    over = uncover(grab, to, bridge(grab, to, rest)).map((f, i) => {
      const u = (i + 1) / (rest + 1);
      f.parts.head[1] -= 14 * bump(u, 0, 0.8);
      tuck(f.parts, bump(u, 0, 0.9));
      // Around the ball and not over the head.
      reach(f.parts.farfore, 0, 30 * bump(u, 0.05, 0.75));
      return lift(
        u < 0.35
          ? { ...f, front: held }
          : { ...f, front: to(0).front, under: [] },
        u,
      );
    });
  return [...down, ...over];
}
/** Back onto the feet, a share of the way: the far forepaw goes down first, or it would wave behind the head. */
function land(f: Frame, u: number, from: Clip, to: Clip): Frame {
  reach(f.parts.farfore, 0, 36 * bump(u, 0, 0.56));
  const { front, under } = u < 0.42 ? { ...from(0), under: [] } : to(0);
  return { ...f, front, under };
}
/** Roll back onto the feet and put the ball down in front. */
export const recover = (from: Clip, to: Clip, n: number): Frame[] =>
  uncover(from, to, bridge(from, to, n)).map((f, i) => {
    const u = (i + 1) / (n + 1);
    f.parts.head[1] -= 12 * bump(u, 0, 0.8);
    tuck(f.parts, bump(u, 0, 0.9));
    return lift(land(f, u, from, to), u);
  });
/** Roll back and curl up with the chin on the ball. */
export const curl = (from: Clip, to: Clip, n: number): Frame[] =>
  fold(from, to, n).map((f, i) => {
    const u = (i + 1) / (n + 1);
    return lift(land(f, u, from, to), u);
  });
/** Wake up: the tail sweeps back behind, and the paw pushes the ball ahead. */
export const wake = (from: Clip, to: Clip, n: number): Frame[] =>
  step(from, to, [
    ...fold(to, () => from(0), n)
      .slice(0, -1)
      .reverse(),
    to(0),
  ]).map((f, i) => (i < 0.7 * n ? f : { ...f, front: to(0).front }));
