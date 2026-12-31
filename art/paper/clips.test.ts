import assert from 'node:assert/strict';
import { test } from 'node:test';
import { finish, theme } from './clips.ts';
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
