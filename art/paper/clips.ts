// biome-ignore-all lint/suspicious/noThenProperty: a field of the theme file
// Every movement as frames at 120 per second. Lengths in the table count 60ths. A loop closes on itself, and a bridge
// starts exactly on the pose it leaves and ends exactly on the pose it joins.

import type { PoseName } from './poses.ts';
import { POSES, STRIDE } from './poses.ts';
import type { Parts, Picture, Pose } from './skeleton.ts';
import { LEGS, TAIL } from './skeleton.ts';

/** A pose on its way through a movement. */
type Moving = Parts & { extra: number[] };
interface Frame extends Pose {
  state: string;
  parts: Moving;
  turn: number;
}
/** A movement at any time, in seconds. */
type Clip = (t: number) => Frame;

export const FPS = 120;
const X = FPS / 60;
const RUN = 24 * X; // frames per stride
const TAU = Math.PI * 2;
const clamp = (v: number, a = 0, b = 1) => Math.min(b, Math.max(a, v));
const ease = (k: number) => k * k * (3 - 2 * k);
/** Where the loose end of the yarn is, see `looseEnd`. A held ball shows a short piece of it. */
const CURLED = 1,
  HELD = 0.55,
  TRAILING = -1;
/** Places in `extra`. */
const SPIN = 5,
  LOOSE = 6;

const keys = <T extends object>(o: T) => Object.keys(o) as (keyof T)[];

const pose = (name: PoseName): Pose => ({
  parts: Object.fromEntries(
    Object.entries(POSES[name].parts).map(([k, v]) => [k, v.slice()]),
  ) as Parts,
  front: POSES[name].front,
});
/** Fill in what a movement leaves unsaid. `extra` holds the numbers a bridge blends besides the joints. */
function frame(
  state: string,
  { parts, front }: Pose,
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
    state,
    front,
    parts: { ...parts, extra: [ear, twitch, blink, ...look, spin, loose] },
    turn,
  };
}
/** What the painter needs. */
export function finish(f: Frame): Picture {
  const { extra, ...parts } = f.parts,
    [ear, twitch, blink, lx, ly, spin, loose] = extra;
  return {
    parts,
    front: f.front,
    turn: f.turn,
    lean: 0,
    ear: [ear + twitch, ear],
    blink: clamp(blink),
    spin,
    loose: clamp(loose, TRAILING, CURLED),
    look: [lx, ly],
    state: f.state,
  };
}
/** Move one paw. The joints above follow less and less towards the body. */
function reach(l: number[], dx: number, dy: number, turn = 0) {
  [0, 0.38, 0.8, 1].forEach((k, i) => {
    l[i * 3] += dx * k;
    l[i * 3 + 1] += dy * k;
  });
  l[12] += dx;
  l[13] += dy;
  l[16] += turn;
}
function breathe(q: Parts, b: number, deep = 1) {
  q.spine[5] += 1.1 * b * deep;
  q.spine[8] += 1.3 * b * deep;
  q.spine[10] -= 0.9 * b * deep;
  q.head[1] -= 1.4 * b * deep;
}
function wag(q: Parts, size: number, a: number) {
  for (let i = 0; i < TAIL; i++) {
    const k = i / (TAIL - 1);
    q.tail[3 + i] += size * k * k * Math.sin(a - 2.4 * k);
  }
}
const pulse = (t: number, at: number, half: number) =>
  Math.max(0, 1 - Math.abs(t - at) / half);

/** Sit and look around. One round takes six seconds. */
function sit(t: number): Frame {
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
  return frame('sit', p, {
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
    'run',
    { parts, front: [] },
    {
      ear: 0.3 + 0.07 * Math.sin(TAU * c + 1),
      look: [0.7, 0.35],
      spin: TAU * c,
      loose: TRAILING,
    },
  );
}
const brake = () =>
  frame('brake', pose('brake'), {
    ear: -0.08,
    look: [0.8, 0.7],
    loose: TRAILING,
  });
/** Raise a paw, slap the ball and let it rest there. */
function pat(t: number): Frame {
  const p = pose('pat'),
    q = p.parts,
    up = Math.sin(Math.PI * clamp(t / 0.18)),
    hit = t > 0.18 ? Math.exp(-(t - 0.18) * 9) : 0;
  reach(q.nearfore, -8 * up, -36 * up + 6 * hit, -0.5 * up);
  q.head[1] += -5 * up + 4 * hit;
  q.head[4] += 4 * up;
  return frame('pat', p, {
    spin: 0.5 * (1 - hit) * Number(t > 0.18),
    ear: 0.12 * hit,
  });
}
/** Hold the ball and paw at it with alternating hands. Two rounds per turn of the ball. */
function hug(t: number): Frame {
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
  return frame('hug', p, {
    spin: w / 2,
    look: [0.5 + 0.3 * a, 0.9],
    loose: HELD,
  });
}
/** Lie on the back and juggle with all four feet. */
function back(t: number): Frame {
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
  return frame('back', p, { spin: w / 2, look: [-0.7, -0.5], loose: HELD });
}
/** Sleep. One breath takes four seconds. */
function sleep(t: number): Frame {
  const p = pose('sleep'),
    a = (TAU * t) / 4;
  breathe(p.parts, Math.sin(a), 1.7);
  wag(p.parts, 0.03, a);
  return frame('sleep', p, { ear: 0.08 });
}

/** How soon each part arrives, as a share of the bridge: the head leads and the tail tip comes last. */
const ARRIVE: Record<keyof Moving, number> = {
  head: 0.62,
  spine: 0.74,
  bib: 0.74,
  tail: 1,
  tailfat: 0.9,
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
function bridge(from: Clip, to: Clip, n: number): Frame[] {
  const dt = 1 / FPS,
    a = from(0).parts,
    a1 = from(-dt).parts,
    b = to(0).parts,
    b1 = to(-dt).parts,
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
    return { ...goal, parts };
  });
}
/** Turn round while the legs keep running. The last frame mirrors the run. */
function turn(phase: number, n: number): Frame[] {
  return Array.from({ length: n }, (_, f) => ({
    ...run(phase + (f + 1) / RUN),
    turn: ease((f + 1) / (n + 1)),
  }));
}

// ── The theme: clips, and what leads from one to the next ──
/** What the user does, or has not done for a while. */
type Trigger =
  | { if: 'move'; travel: number }
  | { if: 'still' | 'quiet' | 'calm'; ms: number }
  | { if: 'press' | 'scroll' | 'keen' | 'back' };
/** A way out: when, where to, from how many places in the clip, and the length of each bridge. */
type Exit = [when: Trigger, goal: string, entries: number, length: number];
interface Movement {
  on: Exit[];
  lean?: true;
}
interface Looping extends Movement {
  loop: Clip;
  frames: number;
  hold: number;
}
interface Once extends Movement {
  once: () => Frame[];
  then: [goal: string, after: number];
}
type Rule = Trigger & { go: string; entries: number; about?: true };
/** A state of the theme file. */
interface State {
  first: number;
  count: number;
  hold?: number;
  lean?: true;
  flip?: true;
  then: { go: string; at?: number; step?: number };
  on?: Rule[];
}

const still: Trigger = { if: 'still', ms: 110 },
  wake = (travel: number): Trigger => ({ if: 'move', travel });
const TABLE: Record<string, Looping | Once> = {
  sit: {
    loop: sit,
    frames: 180,
    hold: 2 * X,
    on: [
      [wake(7), 'run', 6, 15],
      [{ if: 'press' }, 'pat', 3, 7],
      [{ if: 'scroll' }, 'hug', 3, 22],
      [{ if: 'quiet', ms: 10000 }, 'sleep', 1, 72],
    ],
  },
  run: {
    loop: (t) => run((t * FPS) / RUN),
    frames: RUN,
    hold: 1,
    lean: true,
    on: [
      [{ if: 'back' }, 'turn', 8, 15],
      [still, 'brake', 8, 13],
    ],
  },
  settle: {
    once: () => bridge(brake, sit, 46 * X),
    then: ['sit', 46 * X],
    on: [
      [wake(7), 'run', 5, 13],
      [{ if: 'press' }, 'pat', 2, 9],
      [{ if: 'scroll' }, 'hug', 2, 22],
    ],
  },
  pat: {
    once: () => Array.from({ length: 24 * X }, (_, f) => pat(f / FPS)),
    then: ['unpat', 0],
    on: [[wake(7), 'run', 4, 13]],
  },
  hug: {
    loop: hug,
    frames: 96 * X,
    hold: 1,
    on: [
      [wake(24), 'run', 4, 17],
      [{ if: 'keen' }, 'back', 4, 34],
      [{ if: 'calm', ms: 800 }, 'sit', 4, 34],
    ],
  },
  back: {
    loop: back,
    frames: 96 * X,
    hold: 1,
    on: [
      [wake(24), 'run', 4, 22],
      [{ if: 'calm', ms: 900 }, 'sit', 4, 46],
    ],
  },
  sleep: {
    loop: sleep,
    frames: 60,
    hold: 4 * X,
    on: [
      [wake(7), 'run', 1, 24],
      [{ if: 'press' }, 'sit', 1, 40],
      [{ if: 'scroll' }, 'hug', 1, 34],
    ],
  },
  // A slap may repeat before the paw is back.
  unpat: {
    once: () => bridge((t) => pat((24 * X - 1) / FPS + t), sit, 26 * X),
    then: ['sit', 26 * X],
    on: [
      [wake(7), 'run', 3, 13],
      [{ if: 'press' }, 'pat', 2, 6],
      [{ if: 'scroll' }, 'hug', 2, 22],
    ],
  },
};
const RAW: Record<string, Clip> = {
  sit,
  run: (t) => run((t * FPS) / RUN),
  brake,
  pat,
  hug,
  back,
  sleep,
};
const HOLD: Partial<Record<string, number>> = { sit: 2 * X, sleep: 4 * X };
/** The frame that follows a bridge of n frames. */
const next = (n: number, goal: string) =>
  n && Math.round((n + 1) / (HOLD[goal] ?? 1));

const play = (c: Looping | Once) =>
  'loop' in c
    ? Array.from({ length: c.frames }, (_, f) => c.loop((f * c.hold) / FPS))
    : c.once();
/** The state of a movement itself, apart from its place in the theme. */
const rest = (name: string, c: Looping | Once) => ({
  ...('loop' in c && c.hold > 1 && { hold: c.hold }),
  ...(c.lean && { lean: c.lean }),
  then:
    'then' in c
      ? { go: c.then[0], at: next(c.then[1], c.then[0]) }
      : { go: name },
});
/** Bridges of n frames from `entries` places in a clip, one after another. */
function leave(
  c: Looping | Once,
  list: Frame[],
  goal: string,
  entries: number,
  n: number,
): Frame[] {
  return Array.from({ length: entries }, (_, e) => {
    const i = Math.floor((e * list.length) / entries);
    if (goal === 'turn') return turn(i / RUN, n);
    // One frame before the entry gives its speed.
    const from: Clip = (t) => {
      if (!t) return list[i];
      return 'loop' in c
        ? c.loop((i * c.hold) / FPS + t)
        : list[Math.max(0, i - 1)];
    };
    return bridge(from, RAW[goal], n);
  }).flat();
}
/** What a bridge does besides moving, and where it leads. */
function arrive(
  goal: string,
  entries: number,
  n: number,
): Omit<State, 'first' | 'count'> {
  if (goal === 'brake') return { then: { go: 'settle' } };
  if (goal === 'turn')
    return {
      lean: true,
      flip: true,
      then: { go: 'run', at: n + 1, step: RUN / entries },
    };
  const then = { go: goal, at: next(n, goal) };
  return goal === 'run' ? { then, lean: true } : { then };
}

/** Everything the packer needs: a list of frames and the states that index it. */
export function theme() {
  const frames: Frame[] = [],
    states: Record<string, State> = {},
    add = (list: Frame[]) => {
      const at = frames.length;
      frames.push(...list);
      return at;
    };
  const clips = Object.entries(TABLE).map(
    ([name, c]) => [name, c, play(c)] as const,
  );
  for (const [name, c, list] of clips)
    states[name] = { first: add(list), count: list.length, ...rest(name, c) };
  for (const [name, c, list] of clips) {
    const on: Rule[] = [];
    states[name].on = on;
    for (const [when, goal, entries, length] of c.on) {
      const n = length * X,
        id = goal === 'brake' || goal === 'turn' ? goal : `${name}-${goal}`,
        all = leave(c, list, goal, entries, n);
      const s: State = {
        first: add(all),
        count: n,
        ...arrive(goal, entries, n),
      };
      states[id] = s;
      if (goal === 'run') {
        // Set off the other way: turn round while getting up.
        const about = all.map((f, i) => ({
          ...f,
          turn: ease(((i % n) + 1) / (n + 1)),
        }));
        states[`${name}-about`] = { ...s, first: add(about), flip: true };
        on.push({ ...when, about: true, go: `${name}-about`, entries });
      }
      on.push({ ...when, go: id, entries });
    }
  }
  return { frames, states };
}
