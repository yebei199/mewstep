import assert from 'node:assert/strict';
import { test } from 'node:test';
import { looseEnd } from './ball.ts';
import { finish, theme } from './clips.ts';
import { LYING, open } from './poses.ts';
import { LEGS } from './skeleton.ts';

const { frames, states } = theme();
type Frame = (typeof frames)[number];
// Where every joint and the ends of the tail are, in drawing units.
function places(f: Frame) {
  const p = f.parts,
    out = [p.head[0], p.head[1]];
  for (let i = 0; i < 5; i++) out.push(p.spine[i * 3], p.spine[i * 3 + 1]);
  for (const k of LEGS)
    for (const i of [0, 1, 3, 4, 6, 7, 9, 10, 12, 13]) out.push(p[k][i]);
  let x = p.tail[0],
    y = p.tail[1];
  out.push(x, y);
  for (let i = 3; i < p.tail.length; i++) {
    x += Math.cos(p.tail[i]) * p.tail[2];
    y += Math.sin(p.tail[i]) * p.tail[2];
    out.push(x, y);
  }
  return out;
}
const jump = (a: Frame, b: Frame) =>
  Math.max(...places(a).map((v, i) => Math.abs(v - places(b)[i])));
// Where the loose end of the yarn is, mirrored when `side` is -1.
const yarn = (f: Frame, side = 1) =>
  looseEnd(finish(f), 8).map(([x, y]) => [x * side, y]);
const slip = (a: number[][], b: number[][]) =>
  Math.max(...a.map(([x, y], i) => Math.hypot(x - b[i][0], y - b[i][1])));
const variants = (id: string) =>
  Math.max(
    1,
    ...Object.values(states)
      .flatMap((s) => s.on ?? [])
      .filter((r) => r.go === id)
      .map((r) => r.entries),
  );

test('frames cover the index range exactly once', () => {
  const used = new Uint8Array(frames.length);
  for (const [id, s] of Object.entries(states))
    for (let i = 0; i < s.count * variants(id); i++) used[s.first + i]++;
  assert.ok(used.every((n) => n === 1));
});
test('every seam moves no joint further than the gallop itself does in a frame', () => {
  const run = states.run,
    stride = Math.max(
      ...Array.from({ length: run.count }, (_, i) =>
        jump(frames[run.first + i], frames[run.first + ((i + 1) % run.count)]),
      ),
    );
  for (const [id, s] of Object.entries(states))
    for (let e = 0; e < variants(id); e++) {
      const last = frames[s.first + (e + 1) * s.count - 1],
        goal = states[s.then.go];
      const first =
        frames[
          goal.first +
            (((s.then.at ?? 0) + (s.then.step ?? 0) * e) % goal.count)
        ];
      assert.ok(
        jump(last, first) <= stride,
        `${id}[${e}] to ${s.then.go}: ${jump(last, first).toFixed(1)} of ${stride.toFixed(1)}`,
      );
      // A turn ends with the whole picture mirrored, and so does what comes after it.
      const end = slip(yarn(last), yarn(first, s.flip ? -1 : 1));
      assert.ok(
        end <= stride,
        `loose end, ${id}[${e}] to ${s.then.go}: ${end.toFixed(1)}`,
      );
    }
  for (const [id, s] of Object.entries(states))
    for (const r of s.on ?? [])
      for (let e = 0; e < r.entries; e++) {
        const from = frames[s.first + Math.floor((e * s.count) / r.entries)],
          into = frames[states[r.go].first + e * states[r.go].count];
        assert.ok(
          jump(from, into) <= stride * 1.35,
          `${id}[${e}] into ${r.go}: ${jump(from, into).toFixed(1)}`,
        );
        const end = slip(yarn(from), yarn(into));
        assert.ok(
          end <= stride * 1.35,
          `loose end, ${id}[${e}] into ${r.go}: ${end.toFixed(1)}`,
        );
      }
});
test('no frame inside a clip jumps', () => {
  for (const [id, s] of Object.entries(states))
    for (let e = 0; e < variants(id); e++)
      for (let i = 1; i < s.count; i++) {
        const d = jump(
          frames[s.first + e * s.count + i - 1],
          frames[s.first + e * s.count + i],
        );
        assert.ok(d < 100, `${id}[${e}] frame ${i}: ${d.toFixed(1)}`);
        const end = slip(
          yarn(frames[s.first + e * s.count + i - 1]),
          yarn(frames[s.first + e * s.count + i]),
        );
        assert.ok(
          end < 30,
          `loose end, ${id}[${e}] frame ${i}: ${end.toFixed(1)}`,
        );
      }
});
test('the painter gets finite numbers', () => {
  for (const f of frames) {
    const p = finish(f);
    assert.ok(
      [...Object.values(p.parts).flat(), ...p.ear, p.blink, p.spin].every(
        Number.isFinite,
      ),
    );
  }
});
test('the loose end lies curled ahead, is drawn in and trails behind', () => {
  const at = (loose: number, turn = 0, spin = 0) =>
    looseEnd({ loose, turn, spin }).map((p) =>
      p.map((v) => Math.round(v * 10) / 10 + 0),
    );
  // It starts under the ball, whose radius is 32.
  assert.deepEqual(at(1)[0], [0, 27]);
  assert.deepEqual(at(-1)[0], [0, 27]);
  assert.deepEqual(at(1).at(-1), [49, 13]);
  // 68 back, and 4 up plus 5 sin 5 = -4.8.
  assert.deepEqual(at(-1).at(-1), [-68, 18.2]);
  assert.ok(at(0).every(([x, y]) => x === 0 && y === 27));
  assert.deepEqual(at(1, 1).at(-1), [-49, 13]);
  assert.ok(at(1, 0.5).every(([x]) => x === 0));
  // It does not turn with the ball.
  assert.deepEqual(at(1, 0, 2), at(1));
});
test('the loose end rests curled and trails while the ball rolls', () => {
  const of = (id: string) => {
    const s = states[id];
    return frames.slice(s.first, s.first + s.count).map((f) => finish(f).loose);
  };
  for (const id of ['sit', 'sleep', 'pat'])
    assert.ok(
      of(id).every((v) => v === 1),
      id,
    );
  for (const id of ['run', 'brake', 'turn'])
    assert.ok(
      of(id).every((v) => v === -1),
      id,
    );
});

/** The white border around everything. */
const BORDER = 11.5;
const clip = (id: string) =>
  frames.slice(states[id].first, states[id].first + states[id].count);
test('a state shows either the kitten with its ball, the kitten or the ball', () => {
  for (const [id, s] of Object.entries(states)) {
    const ball = /^(yarn|roll)/.test(id),
      cast = ball ? 'ball' : s.apart ? 'kitten' : 'both';
    for (let i = 0; i < s.count * variants(id); i++)
      assert.equal(frames[s.first + i].cast, cast, `${id} ${i}`);
  }
  assert.ok(states.lie.apart && !states.sit.apart);
});
test('the lying kitten keeps to the outline that the program places', () => {
  for (const id of ['lie', 'lie-shuffle'])
    for (const f of clip(id)) {
      const { head, spine, tail, legs } = open(finish(f));
      for (const [x, y, r] of [...spine, ...tail]) {
        // While it shuffles, its back may trail a little.
        const trail = id === 'lie' ? 0 : 15;
        assert.ok(x - r - BORDER >= LYING.tail - trail, `${id}: tail ${x}`);
        assert.ok(y + r + BORDER <= LYING.edge, `${id}: belly ${y + r}`);
      }
      // The ears are 87 above the middle of the head.
      assert.ok(head.y - 87 - BORDER >= LYING.ears, `${id}: ears ${head.y}`);
      for (const { paw } of Object.values(legs))
        assert.ok(paw[1] + paw[3] + BORDER <= LYING.edge, `${id}: paw ${paw}`);
    }
  for (const f of clip('lie')) {
    const { head, legs } = open(finish(f)),
      [x, , long] = legs.farfore.paw;
    assert.ok(head.x - 82 - BORDER >= LYING.cheek, `cheek ${head.x}`);
    assert.ok(Math.max(head.x + 82, x + long) + BORDER <= LYING.face, 'face');
  }
});
test('the caret calls a kitten that sits or sleeps, and no other', () => {
  const goals = (id: string) =>
    (states[id].on ?? []).map((r) => ('goal' in r ? r.goal : r.if));
  for (const id of ['sit', 'sleep']) assert.ok(goals(id).includes('caret'));
  for (const id of ['run', 'hug', 'back', 'pat', 'settle'])
    assert.ok(!goals(id).includes('caret'), id);
});
