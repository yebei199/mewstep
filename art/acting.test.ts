// SPDX-License-Identifier: GPL-3.0-or-later
import assert from 'node:assert/strict';
import test from 'node:test';
import type { Mode, Spec } from './acting.ts';
import { Acting } from './acting.ts';

const spec: Spec = {
  frames: { run: 48, idle: 192, tap: 64, sit: 64, lie: 104, sleep: 96 },
  angles: 20,
  pivot: 32,
  entries: 8,
  fps: 120,
};
function simulate(hz: number) {
  const cat = new Acting(spec, 200, 200, 112);
  const sequence: Mode[] = [];
  function play(seconds: number) {
    for (let i = 0; i < Math.round(seconds * hz); i++) {
      const { id } = cat.step(1 / hz, 112);
      assert.ok(
        id >= 0 &&
          id < (cat.mode === 'pivot' ? spec.pivot : spec.frames[cat.mode]),
      );
      if (sequence.at(-1) !== cat.mode) sequence.push(cat.mode);
    }
  }
  return { cat, play, sequence };
}
for (const hz of [30, 60, 120, 144]) {
  test('small moves, rest and wake at ' + hz, () => {
    const { cat, play, sequence } = simulate(hz);
    const home = cat.cx;
    cat.point(208, 200);
    play(0.4);
    assert.equal(cat.cx, home);
    assert.ok(cat.look > 0);
    play(4.5);
    assert.deepEqual(sequence, ['idle', 'lie', 'sleep']);
    cat.point(209, 200);
    play(0.5);
    assert.equal(cat.mode, 'idle');
    cat.press();
    play(0.1);
    assert.equal(cat.mode, 'tap');
    play(0.6);
    assert.equal(cat.mode, 'idle');
  });
  test('reversal finishes facing target and falls asleep at ' + hz, () => {
    const { cat, play, sequence } = simulate(hz);
    cat.point(820, 205);
    play(0.5);
    cat.point(75, 196);
    play(7);
    assert.ok(sequence.includes('pivot'));
    assert.equal(cat.side, -1);
    assert.equal(cat.mode, 'sleep');
    assert.ok(Math.abs(cat.cx - 75) < 32);
  });
  test('wake midway through lying down at ' + hz, () => {
    const { cat, play } = simulate(hz);
    play(3.6);
    assert.equal(cat.mode, 'lie');
    cat.point(203, 200);
    play(0.45);
    assert.equal(cat.mode, 'idle');
  });
}
