// SPDX-License-Identifier: GPL-3.0-or-later
// 输入 → 动作。只有这里写状态，时间由外面传进来，所以能在测试里逐帧推进。
import { ACTS, blend, clamp, ease } from './acts.js';
import { BALL } from './puppet.js';

const PLAY = ['lick', 'wash', 'yawn', 'stretch', 'circle', 'curious'];
const DROWSY_AFTER = 9; // 秒，不动多久犯困
const HIDE_AFTER = 10; // 秒，睡多久后消失
const STILL = 0.13; // 秒，多久没动算停下

export class Player {
  constructor(random = Math.random) {
    this.random = random;
    this.now = 0;
    this.act = 'sit';
    this.start = 0;
    this.from = null;
    this.speed = 0;
    this.phase = 0;
    this.roll = 0;
    this.spin = 0;
    this.zeal = 0;
    this.d = 1;
    this.face = 1;
    this.against = 0;
    this.lastMove = -9;
    this.lastWheel = -9;
    this.lastInput = 0;
    this.lastPress = -9;
    this.nextPlay = 2.5;
    this.held = false;
    this.travel = 0;
    this.swings = [];
    this.lastPlay = '';
  }
  play(name) {
    this.from = this.pose();
    this.act = name;
    this.start = this.now;
  }
  touch() {
    this.lastInput = this.now;
    this.nextPlay = this.now + 2.2 + this.random() * 2.5;
    if (this.act === 'sleep' || this.act === 'drowsy') this.play('sit');
  }
  move(dx, dy) {
    const dist = Math.hypot(dx, dy);
    if (!dist) return;
    const gap = Math.max(0.004, this.now - this.lastMove);
    const long = this.now - this.lastInput;
    const wasAsleep = this.act === 'sleep' && this.now - this.start > 1;
    this.speed += (dist / Math.min(gap, 0.1) - this.speed) * (gap > 0.1 ? 1 : 0.2);
    this.lastMove = this.now;
    this.touch();
    this.phase += dist / (26 + Math.min(70, this.speed * 0.07));
    this.spin += (dx || dy) / BALL / 2;
    if (this.held) this.travel += dist;
    const side = Math.sign(dx);
    if (side && side !== this.face) {
      this.against += Math.abs(dx);
      if (this.against > 6) {
        this.face = side;
        this.against = 0;
        this.swings = [...this.swings.filter((s) => this.now - s < 0.9), this.now];
      }
    } else if (side) this.against = 0;
    if (this.swings.length >= 6 && this.act !== 'dizzy') {
      this.swings = [];
      this.play('dizzy');
      return;
    }
    // 慢慢碰醒先伸懒腰；真要干活就直接追上去。
    if (wasAsleep && this.speed < 500 && long > 3) this.play('stretch');
    else if (this.held && this.travel > 8) this.want('tow');
    else if (this.act === 'stretch' && this.speed < 500) return;
    else if (!['dizzy', 'pounce', 'tap'].includes(this.act)) this.want('move');
  }
  want(name) {
    if (this.act !== name) this.play(name);
  }
  wheel(delta) {
    this.touch();
    const step = clamp(delta / 100, -3, 3);
    this.roll += step * 1.1;
    this.zeal = Math.min(2.4, this.zeal + Math.abs(step) * 0.16);
    this.lastWheel = this.now;
    this.want('juggle');
  }
  press(button) {
    this.touch();
    if (button === 2) return this.play('curious');
    if (button !== 0) return;
    this.held = true;
    this.travel = 0;
    const twice = this.now - this.lastPress < 0.35;
    this.lastPress = twice ? -9 : this.now;
    this.play(twice ? 'pounce' : 'tap');
  }
  release() {
    this.held = false;
    if (this.act === 'tow') this.play('sit');
  }
  tick(dt) {
    this.now += dt;
    const still = this.now - this.lastMove;
    this.zeal *= Math.exp(-dt * 0.9);
    if (still > 0.05) this.speed *= Math.exp(-dt * 9);
    if (Math.abs(this.d - this.face) > 0.001) {
      const step = dt / 0.095;
      this.d += clamp(this.face - this.d, -step, step);
    }
    // 滚动的余势：停手后球还转一小会儿。
    if (this.act === 'juggle') {
      const idle = this.now - this.lastWheel;
      this.shown = (this.shown ?? this.roll) + (this.roll - (this.shown ?? this.roll)) * (1 - Math.exp(-dt * 11));
      if (idle > 0.75) this.play(this.zeal > 0.8 ? 'tangled' : 'sit');
    } else this.shown = this.roll;
    // 上面可能刚换过动作，时长要从新动作的起点算。
    const t = this.now - this.start;
    const { len } = ACTS[this.act];
    if (this.act === 'move' && still > STILL) this.play(this.peak > 900 ? 'skid' : 'sit');
    else if (this.act === 'drowsy' && t > len) this.play('sleep');
    else if (len && t > len) this.play(still < STILL ? (this.held && this.travel > 8 ? 'tow' : 'move') : 'sit');
    else if (this.act === 'sit' && !this.held) {
      if (this.now - this.lastInput > DROWSY_AFTER) this.play('drowsy');
      else if (this.now > this.nextPlay) {
        const pool = PLAY.filter((p) => p !== this.lastPlay);
        this.lastPlay = pool[Math.floor(this.random() * pool.length)];
        this.nextPlay = this.now + 5;
        this.play(this.lastPlay);
      }
    }
    this.peak = Math.max((this.peak ?? 0) * Math.exp(-dt * 6), this.speed);
  }
  get hidden() {
    return this.act === 'sleep' && this.now - this.start > HIDE_AFTER;
  }
  pose() {
    const t = this.now - this.start;
    const { f, fade } = ACTS[this.act];
    const target = f(t, { phase: this.phase, speed: this.speed, roll: this.shown ?? this.roll, zeal: clamp(this.zeal) });
    const pose = this.from ? blend(this.from, target, ease(t / fade)) : target;
    pose.spin = this.spin + (this.shown ?? this.roll);
    if (this.act !== 'circle') pose.orbit = undefined;
    return pose;
  }
  get heading() {
    const { orbit } = this.pose();
    // 转身时轻轻跳过球，d 过零就是正脸。
    return orbit === undefined ? this.d : this.d * orbit;
  }
}
