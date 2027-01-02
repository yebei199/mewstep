// How each movement plays, as a pose at any time. A loop closes on itself.

import type { Clip, Frame } from './motion.ts';
import {
  breathe,
  bridge,
  bump,
  clamp,
  ease,
  FPS,
  frame,
  HELD,
  keys,
  pose,
  pulse,
  reach,
  TAU,
  TRAILING,
  uncover,
  wag,
} from './motion.ts';
import { STRIDE } from './poses.ts';
import type { Parts } from './skeleton.ts';
import { LEGS, TAIL } from './skeleton.ts';

/** Frames per stride. */
export const RUN = FPS * 0.4;
/** Sit and look around. One round takes six seconds. */
export function sit(t: number): Frame {
  const p = pose('sit'),
    q = p.parts,
    a = (TAU * t) / 6,
    look = Math.sin(a) * 0.75;
  breathe(q, Math.sin(2 * a));
  wag(q, 0.26, 2 * a);
  q.head[0] += 2.2 * look;
  q.head[3] += 6 * look;
  q.head[4] += 3.4 * Math.sin(a + 1.1);
  const u = ((t % 6) + 6) % 6;
  return frame(p, {
    blink: Math.max(
      pulse(u, 2.1, 0.09),
      pulse(u, 4.9, 0.09),
      pulse(u, 5.18, 0.09),
    ),
    twitch: 0.16 * Math.sin(Math.PI * clamp((u - 3.5) / 0.22)),
    look: [0.78 + 0.2 * Math.sin(a), 0.7],
  });
}
const MEAN = Object.fromEntries(
  keys(STRIDE[0].parts).map((k) => [
    k,
    STRIDE[0].parts[k].map(
      (_, i) => STRIDE.reduce((a, p) => a + p.parts[k][i], 0) / STRIDE.length,
    ),
  ]),
) as Parts;
/** A gallop through the eight traced key poses. `c` counts strides. */
function run(c: number): Frame {
  const n = STRIDE.length,
    u = (((c % 1) + 1) % 1) * n,
    i = Math.floor(u),
    t = u - i,
    t2 = t * t,
    t3 = t2 * t;
  const w = [
    (-t3 + 2 * t2 - t) / 2,
    (3 * t3 - 5 * t2 + 2) / 2,
    (-3 * t3 + 4 * t2 + t) / 2,
    (t3 - t2) / 2,
  ];
  const near = [-1, 0, 1, 2].map((d) => STRIDE[(i + d + n) % n].parts),
    parts = {} as Parts;
  for (const k of keys(MEAN))
    parts[k] = MEAN[k].map((_, j) =>
      near.reduce((a, q, m) => a + w[m] * q[k][j], 0),
    );
  // The wave leaves the hips and reaches the tip last and widest.
  for (let j = 0; j < TAIL; j++) {
    const k = j / (TAIL - 1);
    parts.tail[3 + j] += (0.05 + 0.24 * k) * Math.sin(TAU * c - 2.9 * k + 0.4);
  }
  return frame(
    { parts, front: [], chin: [], under: [] },
    {
      ear: 0.3 + 0.07 * Math.sin(TAU * c + 1),
      look: [0.7, 0.35],
      spin: TAU * c,
      loose: TRAILING,
    },
  );
}
export const gallop: Clip = (t) => run((t * FPS) / RUN);
export const brake = () =>
  frame(pose('brake'), {
    ear: -0.08,
    look: [0.8, 0.7],
    loose: TRAILING,
  });
/** Raise a paw, slap the ball and let it rest there. */
export function pat(t: number): Frame {
  const p = pose('pat'),
    q = p.parts,
    up = Math.sin(Math.PI * clamp(t / 0.18)),
    hit = t > 0.18 ? Math.exp(-(t - 0.18) * 9) : 0;
  reach(q.nearfore, -8 * up, -36 * up + 6 * hit, -0.5 * up);
  q.head[1] += -5 * up + 4 * hit;
  q.head[4] += 4 * up;
  return frame(p, {
    spin: 0.5 * (1 - hit) * Number(t > 0.18),
    ear: 0.12 * hit,
  });
}
/** Hold the ball and paw at it with alternating hands. Two rounds per turn of the ball. */
export function hug(t: number): Frame {
  const p = pose('hug'),
    q = p.parts,
    w = (TAU * t) / 0.8,
    a = Math.sin(w),
    b = Math.cos(w);
  reach(q.nearfore, 7 * a, -12 * b);
  reach(q.farfore, -6 * a, 13 * b);
  q.head[0] += 2.5 * a;
  q.head[4] += 5 * a;
  q.head[1] += 2 * b;
  q.spine[9] += 2 * a;
  q.spine[12] += 2.5 * a;
  reach(q.nearhind, 0, -4 * Math.max(0, a), -0.2 * Math.max(0, a));
  reach(q.farhind, 0, -7 * Math.max(0, -a), -0.3 * Math.max(0, -a));
  wag(q, 0.3, w / 2);
  return frame(p, {
    spin: w / 2,
    look: [0.5 + 0.3 * a, 0.9],
    loose: HELD,
  });
}
/** Lie on the back and juggle with all four feet. */
export function back(t: number): Frame {
  const p = pose('back'),
    q = p.parts,
    w = (TAU * t) / 0.8;
  LEGS.forEach((name, i) => {
    const a = w + [0, 2.6, 3.6, 5.6][i];
    reach(q[name], 9 * Math.cos(a), 10 * Math.sin(a) + 1, 0.22 * Math.cos(a));
  });
  const s = Math.sin(w / 2);
  q.head[4] += 4 * s;
  q.spine[3] += 3 * s;
  q.spine[0] += 4 * s;
  wag(q, 0.24, w / 2);
  return frame(p, { spin: w / 2, look: [-0.7, -0.5], loose: HELD });
}
/** Sleep. One breath takes four seconds. */
export function sleep(t: number): Frame {
  const p = pose('sleep'),
    a = (TAU * t) / 4;
  breathe(p.parts, Math.sin(a), 1.7);
  wag(p.parts, 0.03, a);
  return frame(p, { ear: 0.08 });
}

/** Turn round while the legs keep running. The last frame mirrors the run. */
export const turn = (i: number, n: number): Frame[] =>
  Array.from({ length: n }, (_, f) => ({
    ...gallop((i + f + 1) / FPS),
    turn: ease((f + 1) / (n + 1)),
  }));
/** Hide the bib under the head, or a splinter of it stays between the forelegs. */
export function tuck(q: Parts, share: number) {
  for (let y = 1; y < q.bib.length; y += 2) q.bib[y] -= 64 * share;
}
/** Where the lower side of a tail that sweeps over the line is. */
const GROUND = 31;
/** Curl up: the legs go under the body, then the tail sweeps round on the ground and wraps it. */
export function fold(from: Clip, loaf: Clip, n: number): Frame[] {
  const to: Clip = (t) => {
    const f = loaf(t),
      q = f.parts.tail.slice();
    for (let i = 0; i < TAIL; i++) {
      const k = ease(clamp((t * FPS) / n / 0.42 - 1.1 - (0.25 * i) / TAIL));
      // Stretched out behind until then.
      q[3 + i] = Math.PI + (q[3 + i] - Math.PI) * k;
    }
    return { ...f, parts: { ...f.parts, tail: q } };
  };
  return uncover(from, to, bridge(from, to, n)).map((f, i) => {
    tuck(f.parts, bump((i + 1) / (n + 1), 0, 0.5));
    return { ...f, floor: GROUND };
  });
}
/** Jump up from a line of text into a run. The tail of a loaf rises over the back, or it would drag through the ground. */
export function rise(from: Clip, to: Clip, n: number): Frame[] {
  const wrapped = from(0).parts.wrap[0] > 0,
    free: Clip = (t) => {
      const f = from(t),
        tail = f.parts.tail.map((v, i) => (i < 3 ? v : v + TAU));
      return wrapped ? { ...f, parts: { ...f.parts, tail } } : f;
    };
  return uncover(from, to, bridge(free, to, n)).map((f, i) => {
    tuck(f.parts, bump((i + 1) / (n + 1), 0, 0.8));
    return f;
  });
}
