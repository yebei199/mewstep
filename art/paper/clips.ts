// biome-ignore-all lint/suspicious/noThenProperty: a field of the theme file
// Which movement leads to which, as frames at 120 per second. Lengths in the table count 60ths. A bridge starts exactly
// on the pose it leaves and ends exactly on the pose it joins.

import { crouch, PACE, push } from './crawl.ts';
import {
  curl,
  kick,
  nap,
  play,
  recover,
  shift,
  tumble,
  wait,
  wake as yawn,
} from './games.ts';
import type { Clip, Frame } from './motion.ts';
import { bridge, ease, FPS } from './motion.ts';
import {
  back,
  brake,
  gallop,
  hug,
  pat,
  RUN,
  rise,
  sit,
  sleep,
  turn,
} from './moves.ts';

export { FPS, finish } from './motion.ts';

const X = FPS / 60;

/** What the user does, or has not done for a while, and where the kitten wants to be. */
type Trigger =
  | { if: 'move'; travel: number }
  | { if: 'still' | 'quiet' | 'calm'; ms: number }
  | { if: 'press' | 'scroll' | 'keen' | 'back' }
  | { if: 'typing' }
  | {
      if: 'off' | 'near';
      /** The place on the line that is being written, or beside the needle. */
      goal: 'caret' | 'needle';
      by: number;
      /** Only if it is on the line of the kitten, or only if it is not. */
      line?: 'same' | 'other';
    };
/** A way out: when, where to, from how many places in the clip, and the length of each bridge. */
type Exit = [when: Trigger, goal: string, entries: number, length: number];
interface Movement {
  on: Exit[];
  lean?: true;
  /** On a line of text only the legs make the way: so much in one round, in drawing units. */
  pace?: number;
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
  /** In drawing units. */
  stride?: number;
  then: { go: string; at?: number; step?: number };
  on?: Rule[];
}

const still: Trigger = { if: 'still', ms: 110 },
  wake = (travel: number): Trigger => ({ if: 'move', travel }),
  typing: Trigger = { if: 'typing' },
  quiet = (ms: number): Trigger => ({ if: 'quiet', ms });
/** How far before its place on the line a runner crouches. */
const SHORT = 80;
/** How far the kitten crawls, and how far the caret may run ahead once it is on its way. */
const CRAWL = 96,
  BEHIND = 160;
/** Frames of one round of the crawl, and places in it where the kitten can stop. */
const ROUND = 72,
  STOPS = 8;
/** The program moves the kitten over this distance while it stops. */
const SETTLE = 4;
/** When the kitten puts its work aside after the last key: it plays, rolls onto its back and falls asleep. */
const PLAY = 1000,
  KICK = 3500,
  NAP = 7500;
/** The ball goes back to the needle, or the caret is on another line or too far away to crawl there. */
const getUp = (far: number, entries: number, length: number): Exit[] => [
  [{ if: 'off', goal: 'needle', by: 0 }, 'run', entries, length],
  [{ if: 'off', goal: 'caret', by: far }, 'run', entries, length],
  [
    { if: 'off', goal: 'caret', by: SETTLE, line: 'other' },
    'run',
    entries,
    length,
  ],
];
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
    loop: gallop,
    frames: RUN,
    hold: 1,
    lean: true,
    on: [
      [{ if: 'near', goal: 'caret', by: SHORT }, 'wait', 8, 25],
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
  // On the line that is being written.
  wait: {
    loop: wait,
    frames: 60,
    hold: 4 * X,
    pace: 0,
    on: [
      ...getUp(CRAWL, 2, 13),
      [{ if: 'off', goal: 'caret', by: SETTLE, line: 'same' }, 'push', 2, 10],
      [quiet(PLAY), 'play', 2, 18],
    ],
  },
  push: {
    loop: (t) => push((t * FPS) / ROUND),
    frames: ROUND,
    hold: 1,
    pace: PACE,
    on: [
      ...getUp(BEHIND, 6, 13),
      [{ if: 'near', goal: 'caret', by: SETTLE }, 'wait', STOPS, 16],
    ],
  },
  play: {
    loop: play,
    frames: 96,
    hold: X,
    pace: 0,
    on: [
      ...getUp(CRAWL, 4, 13),
      [typing, 'wait', 4, 14],
      [quiet(KICK), 'kick', 2, 45],
    ],
  },
  kick: {
    loop: kick,
    frames: 120,
    hold: X,
    pace: 0,
    on: [
      ...getUp(CRAWL, 4, 17),
      [typing, 'wait', 4, 22],
      [quiet(NAP), 'nap', 2, 45],
    ],
  },
  nap: {
    loop: nap,
    frames: 60,
    hold: 4 * X,
    pace: 0,
    on: [...getUp(CRAWL, 1, 15), [typing, 'wait', 1, 22]],
  },
};
const RAW: Record<string, Clip> = {
  sit,
  run: gallop,
  brake,
  pat,
  hug,
  back,
  sleep,
  wait,
  push: crouch(0),
  play,
  kick,
  nap,
};
const HOLD: Partial<Record<string, number>> = {
  sit: 2 * X,
  sleep: 4 * X,
  wait: 4 * X,
  play: X,
  kick: X,
  nap: 4 * X,
};
/** The frame that follows a bridge of n frames. */
const next = (n: number, goal: string) =>
  n && Math.round((n + 1) / (HOLD[goal] ?? 1));

const act = (c: Looping | Once) =>
  'loop' in c
    ? Array.from({ length: c.frames }, (_, f) => c.loop((f * c.hold) / FPS))
    : c.once();
/** The state of a movement itself, apart from its place in the theme. */
const itself = (name: string, c: Looping | Once) => ({
  ...('loop' in c && c.hold > 1 && { hold: c.hold }),
  ...(c.lean && { lean: c.lean }),
  ...(c.pace !== undefined && { stride: c.pace }),
  then:
    'then' in c
      ? { go: c.then[0], at: next(c.then[1], c.then[0]) }
      : { go: name },
});
/** Movements on a line of text. */
const onLine = (name: string) => TABLE[name]?.pace !== undefined;
/** The bridge between two movements. Those on a line of text need special ones. */
function between(name: string, goal: string) {
  if (goal === 'run') return onLine(name) ? rise : bridge;
  if (!onLine(goal)) return bridge;
  if (goal === 'kick') return tumble;
  if (goal === 'nap') return curl;
  if (name === 'kick') return recover;
  return name === 'nap' ? yawn : shift;
}
/** Bridges of n frames from `entries` places in a clip, one after another. */
function leave(
  name: string,
  c: Looping | Once,
  list: Frame[],
  goal: string,
  entries: number,
  n: number,
): Frame[] {
  return Array.from({ length: entries }, (_, e) => {
    const i = Math.floor((e * list.length) / entries);
    if (goal === 'turn') return turn(i, n);
    // One frame before the entry gives its speed.
    const from: Clip = (t) => {
      if (!t || c.pace) return list[i];
      return 'loop' in c
        ? c.loop((i * c.hold) / FPS + t)
        : list[Math.max(0, i - 1)];
    };
    return between(name, goal)(from, RAW[goal], n);
  }).flat();
}
/** What a bridge does besides moving, and where it leads. */
function arrive(
  name: string,
  goal: string,
  entries: number,
  n: number,
): Omit<State, 'first' | 'count'> {
  if (goal === 'brake') return { then: { go: 'settle' } };
  if (goal === 'turn')
    return {
      lean: true,
      flip: true,
      then: { go: name, at: n + 1, step: RUN / entries },
    };
  const then = { go: goal, at: goal === 'push' ? 0 : next(n, goal) };
  if (goal === 'run') return { then, lean: true };
  // Between two movements on the line no leg moves the kitten on.
  return onLine(name) && onLine(goal) ? { then, stride: 0 } : { then };
}
/** The name of a way out. */
const way = (name: string, goal: string) =>
  name === 'run' && !onLine(goal) ? goal : `${name}-${goal}`;
/** The name of a way out that turns round. A run is the ordinary one. */
const about = (name: string, goal: string) =>
  goal === 'run' ? `${name}-about` : `${name}-${goal}-about`;
/** Whether a way out needs a second version that turns round on the way. On a line the kitten faces the caret. */
const turns = (name: string, when: Trigger, goal: string) =>
  goal === 'run' || (when.if === 'near' && name === 'run');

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
    ([name, c]) => [name, c, act(c)] as const,
  );
  /** Add the bridges of one way out, and with `turns` a second time turning round while getting up. */
  const open = (
    [name, c, list]: (typeof clips)[number],
    [when, goal, entries, length]: Exit,
  ) => {
    const n = length * X,
      all = leave(name, c, list, goal, entries, n),
      s: State = {
        first: add(all),
        count: n,
        ...arrive(name, goal, entries, n),
      };
    states[way(name, goal)] = s;
    if (!turns(name, when, goal)) return;
    const turned = all.map((f, i) => ({
      ...f,
      turn: ease(((i % n) + 1) / (n + 1)),
    }));
    states[about(name, goal)] = { ...s, first: add(turned), flip: true };
  };
  for (const [name, c, list] of clips)
    states[name] = { first: add(list), count: list.length, ...itself(name, c) };
  for (const clip of clips) {
    const [name, c] = clip,
      on: Rule[] = [];
    states[name].on = on;
    for (const exit of c.on) {
      const [when, goal, entries] = exit;
      // Two reasons to leave can share a way.
      if (!states[way(name, goal)]) open(clip, exit);
      if (turns(name, when, goal))
        on.push({ ...when, about: true, go: about(name, goal), entries });
      on.push({ ...when, go: way(name, goal), entries });
    }
  }
  return { frames, states };
}
