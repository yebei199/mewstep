// biome-ignore-all lint/suspicious/noThenProperty: a field of the theme file
// Which movement leads to which, as frames at 120 per second. Lengths in the table count 60ths. A bridge starts exactly
// on the pose it leaves and ends exactly on the pose it joins.

import type { Clip, Frame } from './motion.ts';
import { bridge, ease, FPS } from './motion.ts';
import {
  alone,
  back,
  brake,
  fold,
  gallop,
  hug,
  lie,
  pat,
  RUN,
  shuffle,
  sit,
  sleep,
  turn,
  unfold,
  without,
} from './moves.ts';

export { FPS, finish } from './motion.ts';

const X = FPS / 60;

/** What the user does, or has not done for a while, and where the kitten wants to be. */
type Trigger =
  | { if: 'move'; travel: number }
  | { if: 'still' | 'quiet' | 'calm'; ms: number }
  | { if: 'press' | 'scroll' | 'keen' | 'back' }
  | { if: 'off' | 'near'; goal: 'caret' | 'ball'; by: number }
  | { if: 'caught'; by: number };
/** A way out: when, where to, from how many places in the clip, and the length of each bridge. */
type Exit = [when: Trigger, goal: string, entries: number, length: number];
interface Movement {
  on: Exit[];
  lean?: true;
  /** The ball is somewhere else. */
  apart?: true;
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
  apart?: true;
  then: { go: string; at?: number; step?: number };
  on?: Rule[];
}

const still: Trigger = { if: 'still', ms: 110 },
  wake = (travel: number): Trigger => ({ if: 'move', travel }),
  called: Trigger = { if: 'off', goal: 'caret', by: 0 };
/** How far before its goal a runner lies or sits down, and how far the kitten shuffles without getting up. */
const SHORT = 80,
  SHUFFLE = 96;
/** The ball moves, or the caret is too far away to shuffle there. */
const GET_UP: Exit[] = [
  [{ if: 'off', goal: 'ball', by: 0 }, 'dash', 3, 15],
  [{ if: 'off', goal: 'caret', by: SHUFFLE }, 'dash', 3, 15],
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
      [called, 'dash', 3, 15],
      [{ if: 'quiet', ms: 10000 }, 'sleep', 1, 72],
    ],
  },
  run: {
    loop: gallop,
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
      [called, 'dash', 1, 24],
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
  // To the line that is being written, and back to the ball.
  dash: {
    loop: without(gallop, 'kitten'),
    frames: RUN,
    hold: 1,
    lean: true,
    apart: true,
    on: [
      [{ if: 'near', goal: 'caret', by: SHORT }, 'lie', 4, 29],
      [{ if: 'near', goal: 'ball', by: SHORT }, 'sit', 4, 25],
      [{ if: 'caught', by: 10 }, 'run', 8, 0],
      [{ if: 'back' }, 'turn', 4, 12],
    ],
  },
  lie: {
    loop: without(lie, 'kitten'),
    frames: 120,
    hold: 4 * X,
    apart: true,
    on: [...GET_UP, [{ if: 'off', goal: 'caret', by: 4 }, 'shuffle', 3, 24]],
  },
  // The ball while the kitten is away.
  yarn: {
    loop: alone(sit),
    frames: 1,
    hold: 120 * X,
    on: [[wake(7), 'roll', 1, 15]],
  },
  roll: {
    loop: alone(gallop),
    frames: RUN,
    hold: 1,
    lean: true,
    on: [
      [{ if: 'back' }, 'turn', 4, 10],
      [still, 'yarn', 4, 16],
    ],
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
  dash: without(gallop, 'kitten'),
  lie: without(lie, 'kitten'),
  yarn: alone(sit),
  roll: alone(gallop),
};
const hold = (c: Looping | Once) => ('loop' in c ? c.hold : 1);
const HOLD: Partial<Record<string, number>> = {
  sit: 2 * X,
  sleep: 4 * X,
  lie: 4 * X,
  yarn: 120 * X,
};
/** The frame that follows a bridge of n frames. */
const next = (n: number, goal: string) =>
  n && Math.round((n + 1) / (HOLD[goal] ?? 1));

const play = (c: Looping | Once) =>
  'loop' in c
    ? Array.from({ length: c.frames }, (_, f) => c.loop((f * c.hold) / FPS))
    : c.once();
/** The state of a movement itself, apart from its place in the theme. */
const itself = (name: string, c: Looping | Once) => ({
  ...('loop' in c && c.hold > 1 && { hold: c.hold }),
  ...(c.lean && { lean: c.lean }),
  ...(c.apart && { apart: c.apart }),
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
    if (goal === 'turn') return turn(i, n, list[i]);
    if (!n) return [RAW[goal]((i * hold(c)) / FPS)];
    // One frame before the entry gives its speed.
    const from: Clip = (t) => {
      if (!t) return list[i];
      return 'loop' in c
        ? c.loop((i * c.hold) / FPS + t)
        : list[Math.max(0, i - 1)];
    };
    if (goal === 'shuffle') return shuffle(from, n);
    if (goal === 'lie') return fold(from, n);
    if (goal === 'dash' && (c === TABLE.lie || c === TABLE.sleep))
      return unfold(from, RAW[goal], n);
    // Whoever leaves the ball or has yet to reach it is alone on the way.
    const { cast } = list[i];
    return bridge(from, RAW[goal], n).map((f) => ({
      ...f,
      cast: f.cast === 'both' ? cast : f.cast,
    }));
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
  if (goal === 'turn' || !n)
    return {
      lean: true,
      ...(goal === 'turn' && { flip: true }),
      then: {
        go: goal === 'turn' ? name : goal,
        at: n + 1,
        step: RUN / entries,
      },
    };
  const to = goal === 'shuffle' ? name : goal,
    then = { go: to, at: next(n, to) };
  return LEANING.has(goal) ? { then, lean: true } : { then };
}
/** The name of a way out. */
const way = (name: string, goal: string) =>
  name === 'run' ? goal : `${name}-${goal}`;
/** The name of a way out that turns round. A run is the ordinary one. */
const about = (name: string, goal: string) =>
  goal === 'run' ? `${name}-about` : `${name}-${goal}-about`;
const LEANING = new Set(['run', 'dash', 'roll']);
/** Whether a way out needs a second version that turns round on the way. */
const turns = (when: Trigger, goal: string) =>
  when.if === 'near' || (when.if !== 'caught' && LEANING.has(goal));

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
  /** Add the bridges of one way out, and with `turns` a second time turning round while getting up. */
  const open = (
    [name, c, list]: (typeof clips)[number],
    [when, goal, entries, length]: Exit,
  ) => {
    const n = length * X,
      all = leave(c, list, goal, entries, n),
      s: State = {
        first: add(all),
        count: n || 1,
        ...arrive(name, goal, entries, n),
        ...(all[0].cast === 'kitten' && { apart: true }),
      };
    states[way(name, goal)] = s;
    if (!turns(when, goal)) return;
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
      if (turns(when, goal))
        on.push({ ...when, about: true, go: about(name, goal), entries });
      on.push({ ...when, go: way(name, goal), entries });
    }
  }
  return { frames, states };
}
