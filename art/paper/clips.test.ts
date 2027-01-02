import assert from 'node:assert/strict';
import { test } from 'node:test';
import { looseEnd, R } from './ball.ts';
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
const LINE = ['wait', 'push', 'play', 'kick', 'nap'];
const clip = (id: string) =>
  frames.slice(
    states[id].first,
    states[id].first + states[id].count * variants(id),
  );
/** Every state in which the program leaves the kitten where it is. */
const still = Object.keys(states).filter((id) => states[id].stride === 0);
test('the kitten and its ball keep to the outline that the program places', () => {
  for (const f of clip('wait')) {
    const { spine, legs, yarn } = open(finish(f));
    for (const [x, , r] of [
      ...spine,
      ...Object.values(legs).flatMap((l) => l.bones),
    ])
      assert.ok(x - r - BORDER >= LYING.tail, `back ${x - r}`);
    assert.ok(yarn[0] - R - BORDER >= LYING.ball, `ball ${yarn[0]}`);
  }
  for (const id of [...still, 'push'])
    for (const f of clip(id)) {
      const picture = finish(f),
        { head, yarn, legs } = open(picture),
        loose = Math.max(...looseEnd(picture).map(([x]) => x + 4));
      assert.ok(
        yarn[0] + Math.max(R, loose) + BORDER <= LYING.front,
        `${id}: ball ${yarn[0]}`,
      );
      // The head lies on its side while the kitten is on its back.
      assert.ok(head.x + 95 + BORDER <= LYING.front, `${id}: face ${head.x}`);
      for (const { paw } of Object.values(legs))
        assert.ok(
          paw[0] + paw[2] + BORDER <= LYING.front,
          `${id}: paw ${paw[0]}`,
        );
      // The ears are 87 above the middle of the head.
      assert.ok(head.y - 87 - BORDER >= LYING.ears, `${id}: ears ${head.y}`);
    }
});
test('nothing on the line reaches below its upper edge', () => {
  for (const id of [...still, 'push'])
    for (const f of clip(id)) {
      const picture = finish(f),
        { spine, tail, legs, yarn } = open(picture);
      const body = Object.values(legs).flatMap((leg) => leg.bones);
      for (const [, y, r] of [...spine, ...body])
        assert.ok(y + r + BORDER <= LYING.edge + 1, `${id}: belly ${y + r}`);
      // A third of a pixel.
      for (const [, y, r] of tail)
        assert.ok(y + r + BORDER <= LYING.edge + 1.5, `${id}: tail ${y + r}`);
      for (const { paw } of Object.values(legs))
        assert.ok(paw[1] + paw[3] + BORDER <= LYING.edge, `${id}: paw ${paw}`);
      assert.ok(yarn[1] + R + BORDER <= LYING.edge, `${id}: ball ${yarn[1]}`);
      for (const [, y] of looseEnd(picture))
        assert.ok(
          yarn[1] + y + 4 + BORDER <= LYING.edge + 1.5,
          `${id}: yarn ${y}`,
        );
    }
});
test('a paw that is down stays at its place while the kitten pushes', () => {
  const { first, count, stride = 0 } = states.push;
  assert.ok(stride > 0);
  for (const leg of LEGS) {
    // Down is what nobody has lifted. It lasts for two thirds of a round, and a round may begin in the middle of it.
    const paws = Array.from({ length: 2 * count }, (_, i) => {
      const [x, y] = open(finish(frames[first + (i % count)])).legs[leg].paw;
      return { on: x + (stride * i) / count, y };
    });
    const ground = Math.max(...paws.map((p) => p.y));
    let landed: number | undefined,
      down = 0;
    for (const { on, y } of paws) {
      if (y < ground - 0.01) landed = undefined;
      else {
        landed ??= on;
        down++;
        assert.ok(Math.abs(on - landed) < 0.01, `${leg} slips ${on - landed}`);
      }
    }
    assert.ok(down / count > 1.2, `${leg} is down for ${down} frames`);
  }
});
test('the ball rolls as far as it moves and never back while it is pushed', () => {
  const { first, count, stride = 0 } = states.push;
  for (let i = 1; i <= count; i++) {
    const [a, b] = [i - 1, i].map((i) => finish(frames[first + (i % count)])),
      way = b.parts.yarn[0] - a.parts.yarn[0] + stride / count,
      turned = b.spin - a.spin + (i === count ? 2 * Math.PI : 0);
    assert.ok(
      Math.abs(turned * R - way) < 0.01,
      `${i}: ${turned * R} of ${way}`,
    );
    assert.ok(way > 0, `${i}: back by ${way}`);
  }
});
test('the near forepaw touches the ball when it nudges it, and never reaches into it', () => {
  const gaps = clip('push').map((f) => {
    const { legs, yarn } = open(finish(f)),
      [x, y, long] = legs.nearfore.paw,
      // How far the ball reaches back at the height of the paw.
      back = Math.sqrt(Math.max(0, R * R - (y - yarn[1]) ** 2));
    return yarn[0] - back - (x + long);
  });
  const nearest = Math.min(...gaps);
  assert.ok(nearest > -4 && nearest < 3, `${nearest}`);
});
test('a ball on the ground rolls in every bridge on the line', () => {
  for (const id of still.filter(
    (id) => id.includes('-') && !/kick|nap/.test(id),
  ))
    for (let e = 0; e < variants(id); e++)
      for (let i = 1; i < states[id].count; i++) {
        const [a, b] = [i - 1, i].map((i) =>
            finish(frames[states[id].first + e * states[id].count + i]),
          ),
          way = b.parts.yarn[0] - a.parts.yarn[0];
        assert.ok(Math.abs((b.spin - a.spin) * R - way) < 0.01, `${id} ${i}`);
      }
});
test('every movement on the line goes back to work when somebody types', () => {
  for (const id of LINE.filter((id) => !['wait', 'push'].includes(id)))
    assert.ok(
      states[id].on?.some((r) => r.if === 'typing' && r.go === `${id}-wait`),
      id,
    );
  for (const id of LINE)
    for (const goal of ['needle', 'caret'])
      assert.ok(
        states[id].on?.some(
          (r) => r.if === 'off' && r.goal === goal && r.go.startsWith(id),
        ),
        id,
      );
});
