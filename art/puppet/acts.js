// SPDX-License-Identifier: GPL-3.0-or-later
// 每个动作是「时间 → 姿势」的纯函数。t 是进入动作后的秒数，in 是连续输入（步态相位、滚动量、速度）。
const { sin, cos, max, min, PI, abs } = Math;
const TAU = 2 * PI;
const PAW = 4.3; // 爪子着地时的 y
export const clamp = (x, a = 0, b = 1) => max(a, min(b, x));
export const ease = (x) => {
  const k = clamp(x);
  return k * k * (3 - 2 * k);
};
/** 从 a 秒升到 b 秒，再从 c 秒落到 d 秒。 */
const hold = (t, a, b, c, d) => ease((t - a) / (b - a)) * (1 - ease((t - c) / (d - c)));
const blinkAt = (t) => {
  const k = (t + 1.2) % 3.7;
  return k < 0.16 ? abs(k - 0.08) / 0.08 : 1;
};

export const SIT = {
  t: 0, oy: 0,
  hx: -36, hy: -4.5, hr: 12, cx: -28.5, cy: -10, cr: 9.6,
  X: -24.5, Y: -26.5, roll: 0, yaw: 0.5, pitch: 0, hw: 1, hh: 1,
  fnx: -17.5, fny: PAW, fnr: 0, ffx: -24.5, ffy: PAW, ffr: 0,
  bnx: -31, bny: PAW, bnr: 0, bfx: -36, bfy: PAW, bfr: 0,
  tx: -9, ty: 7, ta: PI, tc: 1.7, tl: 19, tw: 0, tp: 0, tailFront: 0,
  bx: 4.5, by: 3, bib: 1, belly: 0,
  eye: 1, pupil: 1, ex: 0.3, ey: 0.35, exFlip: 1, look: 'open', mouth: 0, tongue: 0,
  ear: 0, earTwitch: 0,
  squash: 0, spin: 0, strand: 0, bite: 0, slack: 0,
  tangle: 0, stars: 0, zzz: 0, over: [],
};
const sit = (t, more = {}) => ({
  ...SIT,
  t,
  cy: SIT.cy + 0.35 * sin(t * 2.6),
  Y: SIT.Y + 0.6 * sin(t * 2.6 - 0.5),
  tw: 1.1,
  tp: t * 2.2,
  eye: blinkAt(t),
  ...more,
});

/** 步态：phase 走一圈是一步，amp 0 是小步走，1 是飞奔。 */
function gait(phase, amp) {
  const a = phase * TAU;
  const foot = (o, r) => {
    const p = a + o;
    return [cos(p) * r, -max(0, sin(p)) * (3.2 + 4.6 * amp)];
  };
  // 走路四拍错开，奔跑时前后腿各自成对。
  const w = 1 - amp;
  const r = 5 + 6.5 * amp;
  return {
    fn: foot(0, r),
    ff: foot(PI * w + 0.5 * amp, r),
    bn: foot(PI * (0.5 * w + 1.05 * amp), r),
    bf: foot(PI * (1.5 * w + 1.2 * amp), r),
    lift: amp * 3.6 * max(0, sin(a - 0.8)) + w * 0.6 * abs(sin(a)),
    rock: amp * 0.13 * sin(a),
    a,
  };
}
function move(t, { phase = t * 1.6, speed = 0 }) {
  const amp = clamp((speed - 260) / 700);
  const g = gait(phase, amp);
  const y = -g.lift;
  const back = amp * 4;
  return {
    ...SIT,
    t,
    hx: -40 - back - amp * 2 * cos(g.a), hy: -6.2 + y - g.rock * 14, hr: 10.3 - amp * 0.8,
    cx: -26 - back + amp * 1.5 * cos(g.a), cy: -6.5 + y + g.rock * 14, cr: 9.3 - amp * 0.6,
    X: -20 - back, Y: -20.5 + y * 0.7 + amp * 1.5, roll: g.rock * 0.7, pitch: 0.12, yaw: 0.62,
    fnx: -22 - back + g.fn[0], fny: PAW + g.fn[1] + y * 0.5, fnr: -g.fn[0] * 0.02 * amp,
    ffx: -17 - back + g.ff[0], ffy: PAW + g.ff[1] + y * 0.5,
    bnx: -42 - back + g.bn[0], bny: PAW + g.bn[1] + y * 0.5, bnr: amp * 0.4,
    bfx: -36 - back + g.bf[0], bfy: PAW + g.bf[1] + y * 0.5, bfr: amp * 0.4,
    tx: -7, ty: -4, ta: PI + 0.9 - amp * 0.75, tc: 1.1 - amp * 0.7, tl: 20, tw: 0.9, tp: g.a,
    bib: 0.85, by: 4,
    eye: 1 + 0.12 * amp, ear: amp * 0.55, mouth: amp > 0.7 ? 0.32 : 0, ex: 0.6, ey: 0.45,
    strand: sin(g.a) * (0.3 + amp * 0.7),
  };
}
function skid(t) {
  const k = 1 - ease((t - 0.18) / 0.3);
  const p = move(t, { phase: 0, speed: 0 });
  return {
    ...p,
    hx: -41, hy: -3 + 0.6 * sin(t * 50) * k, cx: -29, cy: -9, X: -26, Y: -23, roll: -0.16 * k,
    fnx: -14, ffx: -18, bnx: -31, bfx: -27, fnr: -0.35 * k, ffr: -0.35 * k,
    ta: PI + 1.4, tc: 0.4, eye: 1.2, pupil: 0.82, ear: 0.2, mouth: 0.25 * k,
  };
}
/** 仰躺蹬球：四爪沿球面轮流推，roll 是累计滚动量，所以快慢和方向跟着滚轮。 */
function juggle(t, { roll = t * 5, zeal = 0.6 }) {
  const paw = (o, bx) => {
    const a = roll * 1.15 + o;
    return [bx + cos(a) * 4.2, 9.2 + sin(a) * 2.8 - 2.2 * (1 - abs(bx) / 14)];
  };
  const [fnx, fny] = paw(0, 5.5);
  const [ffx, ffy] = paw(PI, 1.5);
  const [bnx, bny] = paw(PI * 0.5, -8.6);
  const [bfx, bfy] = paw(PI * 1.5, -3.6);
  const wob = sin(roll * 1.15);
  return {
    ...SIT,
    t,
    hx: -15, hy: 25.4 + wob * 0.5, hr: 11.4, cx: 2, cy: 26, cr: 10,
    X: 24.5, Y: 22 - wob * 0.5, roll: 0.5 + wob * 0.05, yaw: -0.42, pitch: -0.12,
    fnx, fny, fnr: 0.3, ffx, ffy, ffr: 0.2, bnx, bny, bnr: -0.3, bfx, bfy, bfr: -0.2,
    tx: -9, ty: 6, ta: PI + 0.2, tc: 1.5, tl: 19, tw: 1.2, tp: t * 7,
    bib: 0, belly: 1,
    eye: 1.12, ex: 1, ey: -0.8, pupil: 0.98, mouth: 0.25 + 0.35 * zeal, ear: 0.12,
    strand: sin(roll) * 0.6,
    over: ['bn', 'fn'],
  };
}
function tangled(t) {
  const shake = hold(t, 0.35, 0.45, 1.0, 1.15);
  const s = sin(t * 42) * shake;
  return sit(t, {
    tangle: 1 - ease((t - 0.7) / 0.45),
    roll: s * 0.24, yaw: 0.2 + s * 0.35, hx: SIT.hx + s, cx: SIT.cx - s * 0.7,
    look: t < 1.05 ? 'squeeze' : 'happy', ear: 0.5 * (1 - ease((t - 1.1) / 0.2)), tw: 2.2, tp: t * 16,
  });
}
function tap(t) {
  const k = hold(t, 0, 0.07, 0.13, 0.32);
  return sit(t, {
    cx: SIT.cx + 4 * k, cy: SIT.cy + 1.5 * k, X: SIT.X + 6 * k, Y: SIT.Y + 4.5 * k, roll: 0.12 * k,
    fnx: SIT.fnx + 15 * k, fny: PAW - 12 * sin(min(1, t / 0.32) * PI) * (1 - 0.2 * k), fnr: 0.2 * k,
    ex: 0.8, ey: 0.7, eye: 1.12, squash: 0.24 * hold(t, 0.05, 0.09, 0.1, 0.2) - 0.1 * hold(t, 0.18, 0.23, 0.24, 0.32),
    ear: -0.1, tw: 2, tp: t * 14, over: ['fn'],
  });
}
/** 双击：撅屁股扭两下，扑上去抱住球，再坐回来。 */
function pounce(t) {
  const crouch = ease(t / 0.1) * (1 - ease((t - 0.52) / 0.08));
  const leap = hold(t, 0.52, 0.66, 0.92, 1.15);
  const wig = sin(t * 34) * crouch;
  const arc = sin(clamp((t - 0.52) / 0.2) * PI);
  const mix = (a, b, c) => a + (b - a) * crouch + (c - a) * leap;
  return sit(t, {
    hx: mix(SIT.hx, -49, -25) + wig * 1.8, hy: mix(SIT.hy, -13.5, -7) - arc * 9, hr: 11,
    cx: mix(SIT.cx, -31, -13), cy: mix(SIT.cy, -1, -8) - arc * 8, cr: 9,
    X: mix(SIT.X, -25.5, -10), Y: mix(SIT.Y, -6, -17) - arc * 7, pitch: 0.2 * crouch, roll: 0.14 * leap,
    fnx: mix(SIT.fnx, -11, 5), fny: PAW - 7 * leap - arc * 4, ffx: mix(SIT.ffx, -16, -4), ffy: PAW - 8 * leap - arc * 4,
    bnx: mix(SIT.bnx, -48, -28), bny: PAW - arc * 8, bfx: mix(SIT.bfx, -42, -23), bfy: PAW - arc * 8,
    tx: -7, ty: 7 - 11 * crouch - 6 * leap, ta: PI + 1.15 * crouch + 0.7 * leap, tc: 1.5, tw: 1.6, tp: t * 18,
    eye: 1.15, pupil: 1.1, ex: 0.7, ey: 0.5, ear: -0.1, mouth: 0.4 * leap,
    look: t > 0.7 && t < 1.1 ? 'happy' : 'open',
    squash: 0.26 * hold(t, 0.64, 0.7, 0.72, 0.86), over: leap > 0.35 ? ['fn', 'ff'] : [],
  });
}
function curious(t) {
  const k = hold(t, 0, 0.16, 0.85, 1.1);
  return sit(t, {
    roll: 0.42 * k, X: SIT.X + 2.5 * k, Y: SIT.Y - 0.5 * k, yaw: SIT.yaw - 0.2 * k,
    eye: 1.16, pupil: 1.12, ex: 0.4, ey: 0.4, earTwitch: 0.35 * sin(clamp((t - 0.35) / 0.2) * TAU), ear: -0.15 * k,
    tc: 1.7 + 0.8 * k,
  });
}
/** 拖动：咬住线头跟着走，慢时后仰拔河。 */
function tow(t, input) {
  const p = move(t, input);
  const pull = 1 - clamp((input.speed ?? 0) / 420);
  const tug = pull * sin(t * 13);
  return {
    ...p,
    hx: p.hx - 7 - 3 * pull, hy: p.hy + 2.5 * pull, cx: p.cx - 8 - tug * 0.7, cy: p.cy + pull,
    X: p.X - 11 - tug, Y: p.Y + 2, roll: -0.12 * pull + p.roll, pitch: 0,
    fnx: p.fnx - 4 + 3 * pull, ffx: p.ffx - 4 + 3 * pull, bnx: p.bnx - 6 + 4 * pull, bfx: p.bfx - 6 + 4 * pull,
    look: pull > 0.6 ? 'squeeze' : 'open', mouth: 0, bite: 1, slack: 1 - pull, ear: 0.45,
  };
}
function dizzy(t) {
  const k = 1 - ease((t - 1.5) / 0.4);
  return sit(t, {
    X: SIT.X + cos(t * 5) * 3.4 * k, Y: SIT.Y + 1 + sin(t * 5) * 1.6 * k, roll: sin(t * 5) * 0.2 * k, yaw: 0.15,
    cx: SIT.cx + cos(t * 5 - 0.6) * 1.4 * k, look: k > 0.3 ? 'dizzy' : 'open', stars: k, ear: 0.45 * k, mouth: 0.2 * k,
  });
}
function lick(t) {
  const k = hold(t, 0, 0.3, 2.1, 2.45);
  const l = sin(t * 11);
  return sit(t, {
    fnx: SIT.fnx + 5.5 * k, fny: PAW - 22 * k + l * 0.9 * k, fnr: -0.9 * k, roll: 0.14 * k,
    pitch: (0.1 + 0.09 * l) * k, tongue: k * (0.6 + 0.5 * l), look: k > 0.5 ? 'happy' : 'open', over: ['fn'],
  });
}
function wash(t) {
  const k = hold(t, 0, 0.25, 1.9, 2.2);
  const l = sin(t * 10);
  return sit(t, {
    fnx: SIT.fnx + 7.5 * k, fny: PAW - (31 + 5 * l) * k, fnr: -0.5 * k, roll: (0.24 + 0.05 * l) * k,
    Y: SIT.Y + 2 * k, earTwitch: (0.55 + 0.35 * l) * k, look: k > 0.4 ? 'happy' : 'open', over: ['fn'],
  });
}
function yawn(t) {
  const k = hold(t, 0.1, 0.55, 1.1, 1.5);
  return sit(t, {
    mouth: k, look: k > 0.35 ? 'squeeze' : 'open', pitch: -0.45 * k, Y: SIT.Y - 1.5 * k, hh: 1 + 0.05 * k, ear: 0.6 * k, roll: -0.08 * k,
  });
}
function stretch(t) {
  const k = hold(t, 0, 0.4, 1.35, 1.8);
  const mix = (a, b) => a + (b - a) * k;
  const s = 0.4 * sin(t * 30) * hold(t, 0.55, 0.65, 1.1, 1.3);
  return sit(t, {
    hx: mix(SIT.hx, -51), hy: mix(SIT.hy, -14) + s, hr: 11, cx: mix(SIT.cx, -31), cy: mix(SIT.cy, -1.5), cr: 9,
    X: mix(SIT.X, -26), Y: mix(SIT.Y, -10), pitch: -0.3 * k, fnx: mix(SIT.fnx, -5.5), ffx: mix(SIT.ffx, -12),
    bnx: mix(SIT.bnx, -51), bfx: mix(SIT.bfx, -45), tx: mix(-9, -7), ty: mix(7, -5), ta: PI + 1.15 * k, tc: 1.6, tw: 1.2,
    look: k > 0.4 ? 'squeeze' : 'open', mouth: 0.85 * hold(t, 0.4, 0.7, 1.1, 1.4), ear: 0.4 * k,
  });
}
/** 绕着球跑两圈：转身量由 orbit 给出。 */
function circle(t) {
  const p = move(t, { phase: t * 3.4, speed: 640 });
  return { ...p, look: 'open', mouth: 0.4, orbit: cos(ease(t / 1.7) * 2 * TAU), bite: 0 };
}
const CURL = {
  ...SIT,
  hx: -37, hy: -6.4, hr: 14, cx: -25, cy: -3, cr: 10.6, X: -18.5, Y: -6.4, roll: 0.16, yaw: 0.34, pitch: 0.12,
  fnx: -3.4, fny: 5, fnr: -0.2, ffx: -8, ffy: PAW, bnx: -30, bny: PAW - 1, bfx: -36, bfy: PAW - 1,
  tx: -11.5, ty: 6, ta: TAU + 0.62, tc: -0.95, tl: 25, tailFront: 1, bib: 0, over: ['fn'],
};
function drowsy(t) {
  const k = ease((t - 0.7) / 0.8);
  const nod = 0.5 * abs(sin(t * 3.2)) * (1 - k);
  const p = sit(t);
  const out = { ...CURL, t };
  for (const [key, v] of Object.entries(p)) if (typeof v === 'number') out[key] = v + (CURL[key] - v) * k;
  return { ...out, t, eye: 0.5 * (1 - ease(t / 0.8)), pitch: out.pitch + nod, over: k > 0.5 ? ['fn'] : [], tailFront: +(k > 0.85), tw: 0 };
}
function sleep(t) {
  const b = sin(t * 2.1);
  return { ...CURL, t, eye: 0, hr: 14 + 0.45 * b, hy: -6.4 - 0.4 * b, cy: -3 - 0.2 * b, Y: -6.4 - 0.35 * b, zzz: ease((t - 0.5) / 1), earTwitch: 0.4 * hold(t % 4.5, 3, 3.06, 3.1, 3.2) };
}

/** 名字、函数、时长（秒，没有就是循环）、融合进来的时间。 */
export const ACTS = {
  sit: { f: (t) => sit(t), fade: 0.2 },
  move: { f: move, fade: 0.12 },
  skid: { f: skid, len: 0.5, fade: 0.06 },
  juggle: { f: juggle, fade: 0.17 },
  tangled: { f: tangled, len: 1.4, fade: 0.14 },
  tap: { f: tap, len: 0.36, fade: 0.04 },
  pounce: { f: pounce, len: 1.2, fade: 0.06 },
  curious: { f: curious, len: 1.15, fade: 0.08 },
  tow: { f: tow, fade: 0.12 },
  dizzy: { f: dizzy, len: 1.95, fade: 0.12 },
  lick: { f: lick, len: 2.5, fade: 0.15 },
  wash: { f: wash, len: 2.3, fade: 0.15 },
  yawn: { f: yawn, len: 1.6, fade: 0.15 },
  stretch: { f: stretch, len: 1.85, fade: 0.12 },
  circle: { f: circle, len: 1.75, fade: 0.12 },
  drowsy: { f: drowsy, len: 1.6, fade: 0.2 },
  sleep: { f: sleep, fade: 0.2 },
};

/** 两个姿势按 k 混合；表情这类离散的值过半才换。 */
export function blend(a, b, k) {
  if (k >= 1) return b;
  const out = { ...b };
  for (const key in b) if (typeof b[key] === 'number' && typeof a[key] === 'number') out[key] = a[key] + (b[key] - a[key]) * k;
  if (k < 0.5) Object.assign(out, { look: a.look, over: a.over });
  out.t = b.t;
  return out;
}
