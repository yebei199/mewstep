// What every movement is built from: a frame, single parts to move in it, and the bridge from one pose to another.

import type { PoseName } from './poses.ts';
import { POSES } from './poses.ts';
import type { Cast, Parts, Picture, Pose } from './skeleton.ts';
import { TAIL } from './skeleton.ts';

/** A pose on its way through a movement. */
type Moving = Parts & { extra: number[] };
export interface Frame extends Pose {
  cast: Cast;
  parts: Moving;
  turn: number;
}
/** A movement at any time, in seconds. */
export type Clip = (t: number) => Frame;

export const FPS = 120;
export const TAU = Math.PI * 2;
export const clamp = (v: number, a = 0, b = 1) => Math.min(b, Math.max(a, v));
export const ease = (k: number) => k * k * (3 - 2 * k);
/** Where the loose end of the yarn is, see `looseEnd`. A held ball shows a short piece of it. */
const CURLED = 1;
export const HELD = 0.55,
  TRAILING = -1;
/** Places in `extra`. */
const SPIN = 5,
  LOOSE = 6;

export const keys = <T extends object>(o: T) => Object.keys(o) as (keyof T)[];

export const pose = (name: PoseName): Pose => ({
  parts: Object.fromEntries(
    Object.entries(POSES[name].parts).map(([k, v]) => [k, v.slice()]),
  ) as Parts,
  front: POSES[name].front,
  chin: POSES[name].chin,
  under: POSES[name].under,
});
/** Fill in what a movement leaves unsaid. `extra` holds the numbers a bridge blends besides the joints. */
export function frame(
  { parts, front, chin, under }: Pose,
  {
    ear = 0,
    twitch = 0,
    blink = 0,
    look = [0.8, 0.7],
    spin = 0,
    turn = 0,
    loose = CURLED,
  } = {},
): Frame {
  return {
    cast: 'both',
    front,
    chin,
    under,
    parts: { ...parts, extra: [ear, twitch, blink, ...look, spin, loose] },
    turn,
  };
}
/** Where the lower side of a tail on the ground is. */
const GROUND = 31;
/** What the painter needs. */
export function finish(f: Frame): Picture {
  const { extra, ...parts } = f.parts,
    [ear, twitch, blink, lx, ly, spin, loose] = extra;
  return {
    cast: f.cast,
    parts,
    front: f.front,
    chin: f.chin,
    under: f.under,
    floor: f.cast === 'kitten' ? GROUND : Number.POSITIVE_INFINITY,
    turn: f.turn,
    lean: 0,
    ear: [ear + twitch, ear],
    blink: clamp(blink),
    spin,
    loose: clamp(loose, TRAILING, CURLED),
    look: [lx, ly],
  };
}
/** Move one paw. The joints above follow less and less towards the body. */
export function reach(l: number[], dx: number, dy: number, turn = 0) {
  [0, 0.38, 0.8, 1].forEach((k, i) => {
    l[i * 3] += dx * k;
    l[i * 3 + 1] += dy * k;
  });
  l[12] += dx;
  l[13] += dy;
  l[16] += turn;
}
export function breathe(q: Parts, b: number, deep = 1) {
  q.spine[5] += 1.1 * b * deep;
  q.spine[8] += 1.3 * b * deep;
  q.spine[10] -= 0.9 * b * deep;
  q.head[1] -= 1.4 * b * deep;
}
export function wag(q: Parts, size: number, a: number) {
  for (let i = 0; i < TAIL; i++) {
    const k = i / (TAIL - 1);
    q.tail[3 + i] += size * k * k * Math.sin(a - 2.4 * k);
  }
}
export const pulse = (t: number, at: number, half: number) =>
  Math.max(0, 1 - Math.abs(t - at) / half);
/** A bump that rises from 0 at `from` and is back at 0 at `to`. */
export const bump = (t: number, from: number, to: number) =>
  Math.sin(Math.PI * clamp((t - from) / (to - from))) ** 2;

/**
 * Lines on the fur go before a leg or the tail comes over the body and appear once it lies there. Each is a shift of
 * the upper sheet and how far it stays hidden. A very thin one would show as a hair around the whole limb.
 */
function line(from: number[], to: number[], k: number): number[] {
  if (from.every((v, i) => v === to[i])) return to;
  const out = 1 - ease(clamp(k / 0.1)),
    [[dx, dy, hide], share] = out
      ? [from, out]
      : [to, ease(clamp((k - 0.7) / 0.28))];
  return share * Math.hypot(dx, dy) < 2
    ? [0, 0, 0]
    : [dx * share, dy * share, hide];
}
/** Let every line of a frame, a share of the way through a bridge, appear and disappear in this way. */
function lines(from: Moving, to: Moving, parts: Moving, k: number) {
  const triple = (q: Moving, i: number) => q.gaps.slice(i, i + 3);
  parts.gaps = [];
  for (let i = 0; i < to.gaps.length; i += 3)
    parts.gaps.push(...line(triple(from, i), triple(to, i), k));
  parts.wrap = [line([from.wrap[0], 0, 0], [to.wrap[0], 0, 0], k)[0]];
}
/** Do so in a whole bridge. Bridges between standing and sitting need none of this. */
export function uncover(from: Clip, to: Clip, list: Frame[]): Frame[] {
  const a = from(0).parts;
  list.forEach((f, i) => {
    lines(a, to((i + 1) / FPS).parts, f.parts, (i + 1) / list.length);
  });
  return list;
}
/** How soon each part arrives, as a share of the bridge: the head leads and the tail tip comes last. */
const ARRIVE: Record<keyof Moving, number> = {
  head: 0.62,
  spine: 0.74,
  bib: 0.74,
  tail: 1,
  tailfat: 0.9,
  wrap: 1,
  gaps: 0.8,
  mood: 0.6,
  nearhind: 0.62,
  farhind: 0.68,
  nearfore: 0.56,
  farfore: 0.62,
  extra: 0.6,
};
function arrival(part: keyof Moving, i: number) {
  // The loose end of the yarn is the last thing to come to rest.
  if (part === 'extra' && i === LOOSE) return 1;
  if (part !== 'tail') return ARRIVE[part];
  if (i < 2) return ARRIVE.spine;
  return i === 2 ? 0.8 : 0.7 + (0.3 * (i - 3)) / (TAIL - 1);
}
/** Leave `from(0)` with its speed and join `to(t)`. The result has n frames and its last neighbour is `to(n / FPS)`. */
export function bridge(from: Clip, to: Clip, n: number): Frame[] {
  const dt = 1 / FPS,
    a = from(0).parts,
    a1 = from(-dt).parts,
    b = to(0).parts,
    b1 = to(-dt).parts,
    under = [...new Set([...from(0).under, ...to(0).under])],
    off = {} as Moving,
    vel = {} as Moving;
  const whole = (v: number) => v - TAU * Math.round(v / TAU);
  for (const k of keys(b)) {
    off[k] = b[k].map((v, i) =>
      k === 'extra' && i === SPIN ? whole(a[k][i] - v) : a[k][i] - v,
    );
    vel[k] = b[k].map((v, i) =>
      clamp((a[k][i] - a1[k][i] - v + b1[k][i]) / dt, -700, 700),
    );
  }
  return Array.from({ length: n }, (_, f) => {
    const t = (f + 1) * dt,
      goal = to(t),
      parts = {} as Moving;
    for (const k of keys(goal.parts))
      parts[k] = goal.parts[k].map((v, i) => {
        const span = arrival(k, i) * n * dt,
          u = t / span;
        if (u >= 1) return v;
        const rest = 1 - u;
        // Quintic: position and speed match at both ends and there is no jerk at arrival.
        return (
          v +
          off[k][i] * rest ** 3 * (1 + 3 * u + 6 * u * u) +
          vel[k][i] * span * u * rest ** 3 * (1 + 3 * u)
        );
      });
    return { ...goal, under, parts };
  });
}
