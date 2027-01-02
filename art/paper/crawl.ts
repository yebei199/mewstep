// Crawl on the belly along a line of text. The way comes from the legs: a paw that is down stays at its place while the
// body passes over it, so the ground under the kitten moves by one `PACE` in each round.

import { R } from './ball.ts';
import type { Clip, Frame } from './motion.ts';
import { clamp, frame, pose, TAU } from './motion.ts';
import type { Knot, LegName } from './skeleton.ts';
import { LEGS, TAIL } from './skeleton.ts';

/** The length of one round in drawing units. A ball pushed along the line turns once on the way. */
export const PACE = TAU * R;
/** The share of a round that a paw is down. Three or four are down at any time, or a belly could not stay this low. */
const DOWN = 0.64;
/** How each leg walks: when it comes down, how far ahead, how high it is lifted, where it hangs and how long it is. */
interface Gait {
  lands: number;
  ahead: number;
  lift: number;
  root: Knot;
  /** How high the shoulder or hip rises, and how far it goes forward with that and with the stretching back. */
  rise: number;
  sway: [rise: number, stretch: number];
  /** The upper and lower half, and the side to which the joint between them bends. */
  bones: [upper: number, lower: number, bend: number];
  thick: [middle: number, ankle: number, heel: number];
  /** Where the joint between the halves stays: below the back, and not too far behind the root. */
  knee: [top: number, back: number];
  /** The lower side of the paw, a little higher on the far side, its size, and where the ankle is behind it. */
  paw: [ground: number, length: number, width: number, ankle: number];
}
const FORE = {
    lift: 15,
    rise: 27,
    sway: [6, 4.5],
    bones: [80, 84, -1],
  } satisfies Partial<Gait>,
  HIND = {
    lift: 10,
    rise: 17,
    sway: [0, -4.5],
    bones: [52, 50, 1],
  } satisfies Partial<Gait>,
  FREE = Number.NEGATIVE_INFINITY;
const GAIT: Record<LegName, Gait> = {
  nearfore: {
    ...FORE,
    lands: 0,
    ahead: 14,
    lift: 23,
    root: [-204, -18, 32],
    thick: [20, 13.5, 12.5],
    knee: [-37, FREE],
    paw: [27.5, 19, 12.5, 17],
  },
  farfore: {
    ...FORE,
    lands: 0.5,
    ahead: 18,
    root: [-184, -18, 30],
    thick: [18, 13, 12],
    knee: [-28, FREE],
    paw: [26, 18, 12, 17],
  },
  nearhind: {
    ...HIND,
    lands: 0.78,
    ahead: -240,
    root: [-330, -14, 36],
    thick: [27, 15, 13],
    knee: [-30, 30],
    paw: [27.5, 19, 12, 15],
  },
  farhind: {
    ...HIND,
    lands: 0.28,
    ahead: -232,
    root: [-318, -14, 33],
    thick: [22, 14, 12],
    knee: [-24, 30],
    paw: [22.5, 18, 11.5, 15],
  },
};
const share = (v: number) => ((v % 1) + 1) % 1;

/** Where a paw is, `c` rounds after the near forepaw came down. */
function tread(name: LegName, c: number) {
  const { lands, ahead, lift } = GAIT[name],
    u = share(c - lands);
  if (u < DOWN) return { x: ahead - PACE * u, up: 0, tilt: 0, down: true };
  // It leaves the ground and comes down with the speed of the ground.
  const v = (u - DOWN) / (1 - DOWN),
    slope = -PACE * (1 - DOWN),
    back = ahead - PACE * DOWN,
    x =
      back * (2 * v ** 3 - 3 * v * v + 1) +
      slope * (v ** 3 - 2 * v * v + v) +
      ahead * (3 * v * v - 2 * v ** 3) +
      slope * (v ** 3 - v * v);
  return {
    x,
    up: lift * Math.sin(Math.PI * v) ** 1.5,
    tilt: 0.5 * Math.sin(TAU * v) * Math.sin(Math.PI * v),
    down: false,
  };
}
/** The joint between two bones that reach from a to b. */
function joint(
  [ax, ay]: number[],
  [bx, by]: number[],
  [upper, lower, bend]: Gait['bones'],
) {
  const dx = bx - ax,
    dy = by - ay,
    d = Math.max(1, Math.hypot(dx, dy)),
    along = clamp(
      (d * d + upper * upper - lower * lower) / (2 * d),
      -upper,
      upper,
    ),
    out = bend * Math.sqrt(Math.max(0, upper * upper - along * along)),
    stretch = Math.max(1, d / (upper + lower));
  return [
    ax + ((dx * along) / d) * stretch + (dy / d) * out,
    ay + ((dy * along) / d) * stretch - (dx / d) * out,
  ];
}
/** All joints of one leg. `long` says how far the back is stretched, from -1 to 1. */
function leg(name: LegName, c: number, long: number): number[] {
  const { lands, root, rise, sway, bones, thick, knee, paw } = GAIT[name],
    { x, up, tilt } = tread(name, c),
    [ground, length, width, behind] = paw,
    // The shoulder or hip stands highest while the body passes over the paw.
    high = Math.max(0, Math.cos(TAU * (c - lands - 0.42))) ** 1.5,
    from = [root[0] + sway[0] * high + sway[1] * long, root[1] - rise * high],
    y = ground - width - up,
    ankle = [x - behind, y - 5],
    bent = joint(from, ankle, bones),
    // The thigh of a crouching cat points forward even while it pushes.
    middle = [
      Math.max(bent[0], from[0] + knee[1]),
      clamp(bent[1], knee[0], 27 - thick[0]),
    ];
  return [
    ...[...from, root[2]],
    ...[...middle, thick[0]],
    ...[...ankle, thick[1]],
    ...[x - 8, y - 1, thick[2]],
    ...[x, y, length, width, tilt],
  ];
}

/** How far the ball gets ahead of the kitten when the paw nudges it. */
const NUDGE = 15;
/** Where the near forepaw turns back, which is when the ball leaves it. */
const LEAVES = 0.97;
/** Where the ball is: the near forepaw nudges it from behind, it rolls on by itself, and the kitten comes up to it again. */
function nudged(rest: number, c: number): number {
  const u = share(c - LEAVES),
    { x } = tread('nearfore', c),
    { length } = { length: GAIT.nearfore.paw[1] };
  if (u > 0.7) return Math.max(rest, x + length + R - 2);
  return rest + NUDGE * (0.5 + 0.5 * Math.cos((Math.PI * u) / 0.7));
}

/** Crawl behind the ball and push it along. `c` counts rounds. */
export function push(c: number): Frame {
  const p = pose('push'),
    q = p.parts,
    // Twice in a round a forepaw pulls, the back bunches, and the hind legs push it long again.
    long = Math.sin(2 * TAU * (c - 0.02));
  for (let j = 0; j < 5; j++) {
    const k = j / 4,
      // The belly stays on the ground.
      arch = 3 * (1 - long) * Math.sin(Math.PI * k);
    q.spine[j * 3] += 12.6 * long * (k - 0.45);
    q.spine[j * 3 + 1] -= arch;
    q.spine[j * 3 + 2] += arch;
  }
  for (const name of LEGS) q[name] = leg(name, c, long);
  // The line around the thigh stays off the back while the foot pushes behind it.
  const foot = tread('nearhind', c).x - GAIT.nearhind.ahead,
    forward = clamp(1 + foot / (PACE * DOWN));
  q.gaps[1] = -1.6 * forward;
  q.gaps[2] += 9 * forward;
  // The head floats: the eyes do not leave the ball.
  q.head[1] += 1.5 * Math.cos(2 * TAU * c);
  for (let i = 0; i < TAIL; i++) {
    const k = i / (TAIL - 1);
    q.tail[3 + i] += 0.3 * k * (Math.sin(TAU * c - 2.6 * k) + 0.15);
  }
  const [rest] = q.yarn;
  q.yarn[0] = nudged(rest, c);
  // It turns as far as it has rolled.
  const spin = (PACE * c + q.yarn[0] - rest) / R;
  return frame(p, { ear: 0.1, look: [0.95, 0.6], spin, loose: 0 });
}
/** Hold still in the middle of a round. Nothing but the way moves a crawling kitten. */
export const crouch =
  (c: number): Clip =>
  () =>
    push(c);
