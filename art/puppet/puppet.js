// SPDX-License-Identifier: GPL-3.0-or-later
// 贴纸风小猫：所有部位都是圆和粗线，坐标以毛线球球心为原点，1 单位 = 72 px 指针里的 1 像素，y 向下。
const { sin, cos, abs, max, min, PI, hypot, atan2, acos } = Math;
const TAU = 2 * PI;
export const BALL = 7.5;
export const GROUND = BALL;

const FUR = '#1f1a2b';
const SEAM = '#574f70';
const WHITE = '#fffdf8';
const AMBER = '#ffb11f';
const PINK = '#ff8fa3';
const YARN = '#ffc93c';
const YARN_LINE = '#d9920f';
const RIM = 1.7;

const ellipse = (x, y, rx, ry, rot = 0) => {
  const p = new Path2D();
  p.ellipse(x, y, max(rx, 0.01), max(ry, 0.01), rot, 0, TAU);
  return p;
};

/** 两个圆的凸包，当身体用。 */
function bean(x1, y1, r1, x2, y2, r2) {
  const d = hypot(x2 - x1, y2 - y1);
  if (d <= abs(r1 - r2) + 0.01) return r1 > r2 ? ellipse(x1, y1, r1, r1) : ellipse(x2, y2, r2, r2);
  const a = atan2(y2 - y1, x2 - x1);
  const b = acos((r1 - r2) / d);
  const p = new Path2D();
  p.arc(x1, y1, r1, a + b, a - b + TAU);
  p.arc(x2, y2, r2, a - b, a + b);
  p.closePath();
  return p;
}

function limb(x1, y1, x2, y2, bend) {
  const p = new Path2D();
  const dx = x2 - x1;
  const dy = y2 - y1;
  p.moveTo(x1, y1);
  p.quadraticCurveTo((x1 + x2) / 2 - dy * bend, (y1 + y2) / 2 + dx * bend, x2, y2);
  return p;
}

function tailPath(pose, d) {
  const p = new Path2D();
  let x = pose.hx + pose.tx;
  let y = pose.hy + pose.ty;
  let a = pose.ta;
  const n = 14;
  p.moveTo(x * d, y);
  for (let i = 0; i < n; i++) {
    a += pose.tc / n + (pose.tw * sin(pose.tp - i * 0.45)) / n;
    x += (cos(a) * pose.tl) / n;
    y += (sin(a) * pose.tl) / n;
    p.lineTo(x * d, y);
  }
  return p;
}

const HEAD = new Path2D(
  'M0 -13.2 C10.5 -13.2 16.6 -7.4 17 1 C17.3 8.6 11 13 0 13 C-11 13 -17.3 8.6 -17 1 C-16.6 -7.4 -10.5 -13.2 0 -13.2Z',
);
const EAR = new Path2D('M-6.4 3.5 C-6 -3 -3.6 -8.6 -.8 -10.3 Q.8 -11.2 2.2 -9.6 C5 -6.4 6.6 -1 6.8 4.5Z');
const EAR_IN = new Path2D('M-3 1.8 C-2.8 -2.4 -1.3 -5.7 .3 -7 C2.4 -4.8 3.7 -1.2 3.8 2.6Z');

/** 头的各部位。yaw 为 -1..1，只移动五官和耳朵，脑袋本身是球，不变形。 */
function headShapes(pose, d) {
  const yaw = pose.yaw * d;
  const m = new DOMMatrix()
    .translate(pose.X * d, pose.Y)
    .rotate((pose.roll * d * 180) / PI)
    .scale(pose.hw, pose.hh);
  const ears = [-1, 1].map((s) => {
    const flat = pose.ear + (s > 0 ? pose.earTwitch : 0);
    return m
      .translate(s * 10.2 - yaw * 2.6, -9.2 + abs(yaw) * 0.4 + flat * 3.2)
      .rotate(s * (12 + flat * 38))
      .scale(s * (1 - 0.16 * max(0, s * yaw)), 1 - 0.12 * flat);
  });
  return { m, ears, yaw };
}
const placed = (shape, m) => {
  const p = new Path2D();
  p.addPath(shape, m);
  return p;
};

function drawEye(c, s, pose, yaw) {
  const face = 7.4 * s + yaw * 5.6;
  const squeeze = 1 - 0.3 * max(0, s * yaw);
  c.save();
  c.translate(face, 1.2 + pose.pitch * 4);
  c.scale(squeeze, 1);
  c.lineCap = c.lineJoin = 'round';
  const line = (path, w = 1.35, color = WHITE) => {
    c.lineWidth = w;
    c.strokeStyle = color;
    c.stroke(new Path2D(path));
  };
  const open = pose.eye;
  if (pose.look === 'happy') line('M-3.7 1.3 Q0 -3.7 3.7 1.3');
  else if (pose.look === 'squeeze') line(s < 0 ? 'M-3 -2.6 L2.6 0 L-3 2.6' : 'M3 -2.6 L-2.6 0 L3 2.6');
  else if (pose.look === 'dizzy') {
    c.fillStyle = WHITE;
    c.fill(ellipse(0, 0, 4.9, 5.2));
    const p = new Path2D();
    for (let i = 0; i <= 40; i++) {
      const a = i * 0.34 * s + pose.t * 9 * s;
      const r = i * 0.105;
      p.lineTo(cos(a) * r, sin(a) * r);
    }
    c.lineWidth = 1.05;
    c.strokeStyle = FUR;
    c.stroke(p);
  } else if (open < 0.16) line('M-3.7 .4 Q0 3.5 3.7 .4');
  else {
    const ry = 5.7 * min(1, open) * (1 + 0.1 * max(0, open - 1));
    const shape = ellipse(0, 0.2, 4.8 * (0.94 + 0.06 * open), ry);
    c.save();
    c.clip(shape);
    c.fillStyle = AMBER;
    c.fill(shape);
    const pupil = pose.pupil;
    const px = pose.ex * (pose.exFlip ? yaw / max(0.01, abs(yaw)) : 1) * 1.5;
    c.fillStyle = '#120e1b';
    c.fill(ellipse(px, 0.1 + pose.ey * 1.5, 3.75 * pupil, 4.7 * pupil));
    c.fillStyle = WHITE;
    c.fill(ellipse(px - 1.35, -1.9 + pose.ey, 1.5, 1.65));
    c.fill(ellipse(px + 1.5, 2.2 + pose.ey, 0.7, 0.75));
    c.restore();
  }
  c.restore();
}

function drawFace(c, pose, m, yaw) {
  c.save();
  c.transform(m.a, m.b, m.c, m.d, m.e, m.f);
  c.save();
  c.clip(HEAD);
  const mx = yaw * 7.4;
  const my = 6.9 + pose.pitch * 4;
  c.fillStyle = WHITE;
  c.fill(ellipse(mx - 2.4, my + 0.6, 3.6, 3));
  c.fill(ellipse(mx + 2.4, my + 0.6, 3.6, 3));
  c.globalAlpha = 0.85;
  c.fillStyle = PINK;
  for (const s of [-1, 1]) {
    c.fill(ellipse(s * 12.4 + yaw * 4.4, 6.4 + pose.pitch * 4, 2.3 * (1 - 0.35 * max(0, s * yaw)), 1.35));
  }
  c.globalAlpha = 1;
  drawEye(c, -1, pose, yaw);
  drawEye(c, 1, pose, yaw);
  // 张嘴盖在白嘴上，闭嘴是 w 形。
  if (pose.mouth > 0.08) {
    const r = pose.mouth;
    c.fillStyle = '#7d2438';
    c.fill(ellipse(mx, my + 0.6 + 2.2 * r, 1.5 + 1.5 * r, 0.8 + 3.1 * r));
    c.fillStyle = PINK;
    c.fill(ellipse(mx, my + 1 + 3.6 * r, 1 + 1.1 * r, 0.3 + 1.6 * r));
  } else {
    c.lineWidth = 0.75;
    c.lineCap = 'round';
    c.strokeStyle = FUR;
    c.stroke(new Path2D(`M${mx - 2.3} ${my + 0.9} q1.15 1.6 2.3 0 q1.15 1.6 2.3 0`));
  }
  if (pose.tongue > 0.05) {
    c.fillStyle = PINK;
    c.fill(ellipse(mx + 1, my + 2 + pose.tongue, 1.3, 1.5 * pose.tongue));
  }
  c.fillStyle = '#ff6f8c';
  c.fill(ellipse(mx, my - 1.1, 1.35, 0.95));
  c.restore();
  c.restore();
}

function drawBall(c, pose, d) {
  c.save();
  const sq = pose.squash;
  c.translate(0, BALL * sq);
  c.scale(1 + sq * 0.8, 1 - sq);
  // 线头：拖动时绷到嘴边，平时搭在地上。
  const strand = new Path2D();
  if (pose.bite > 0.5) {
    const m = [(pose.X + 11) * d, pose.Y + 8];
    strand.moveTo(-5 * d, -3);
    strand.quadraticCurveTo(m[0] * 0.5, m[1] * 0.4 + pose.slack * 9, m[0], m[1]);
  } else {
    const w = pose.strand;
    strand.moveTo(2 * d, BALL - 1);
    strand.bezierCurveTo(8 * d, BALL + 1.5 - w * 3, 10 * d, BALL - 4 + w * 3, 14 * d, BALL - 0.6 - w * 2);
  }
  c.lineCap = 'round';
  c.lineWidth = 1.7 + 1.8;
  c.strokeStyle = WHITE;
  c.stroke(strand);
  const disc = ellipse(0, 0, BALL, BALL);
  c.lineWidth = RIM * 1.7;
  c.stroke(disc);
  c.lineWidth = 1.7;
  c.strokeStyle = YARN;
  c.stroke(strand);
  c.fillStyle = YARN;
  c.fill(disc);
  c.clip(disc);
  c.rotate(pose.spin);
  c.strokeStyle = YARN_LINE;
  c.lineWidth = 0.85;
  for (const o of [-4.6, -1.6, 1.4, 4.4]) {
    c.beginPath();
    c.moveTo(-9, o - 3);
    c.quadraticCurveTo(0, o + 2.6, 9, o - 3);
    c.stroke();
  }
  c.beginPath();
  c.moveTo(-3, -9);
  c.quadraticCurveTo(2.8, 0, -3, 9);
  c.moveTo(1, -9);
  c.quadraticCurveTo(6.8, 0, 1, 9);
  c.stroke();
  c.restore();
  // 点击点：永远在球心，不跟着球转。
  c.fillStyle = FUR;
  c.fill(ellipse(0, 0, 1.75, 1.75));
  c.fillStyle = WHITE;
  c.fill(ellipse(0, 0, 1.05, 1.05));
}

/** 画一帧。d 为 1 朝右、-1 朝左，中间值是正在转身：位置按它压扁，圆不变形，所以像真的在转。 */
export function draw(c, pose, d = 1) {
  c.save();
  c.translate(0, pose.oy);
  const X = (x) => x * d;
  const legs = {
    bf: limb(X(pose.hx + 5), pose.hy + 1, X(pose.bfx), pose.bfy, -0.12 * d),
    ff: limb(X(pose.cx + 5), pose.cy + 2, X(pose.ffx), pose.ffy, 0.08 * d),
    bn: limb(X(pose.hx + 2), pose.hy + 3, X(pose.bnx), pose.bny, -0.12 * d),
    fn: limb(X(pose.cx + 2), pose.cy + 4, X(pose.fnx), pose.fny, 0.08 * d),
  };
  const paws = {
    bf: ellipse(X(pose.bfx), pose.bfy, 4.5, 3.4, pose.bfr * d),
    ff: ellipse(X(pose.ffx), pose.ffy, 4.1, 3.3, pose.ffr * d),
    bn: ellipse(X(pose.bnx), pose.bny, 4.9, 3.5, pose.bnr * d),
    fn: ellipse(X(pose.fnx), pose.fny, 4.3, 3.4, pose.fnr * d),
  };
  const tail = tailPath(pose, d);
  const body = bean(X(pose.hx), pose.hy, pose.hr, X(pose.cx), pose.cy, pose.cr);
  const { m, ears, yaw } = headShapes(pose, d);
  const head = placed(HEAD, m);
  const earPaths = ears.map((e) => placed(EAR, e));
  const LEG = 7.4;
  const TAIL = 6.4;

  c.lineCap = c.lineJoin = 'round';
  // 白边：先把所有部位描粗，再往上盖，边只留在最外圈。
  c.strokeStyle = WHITE;
  c.lineWidth = TAIL + 2 * RIM;
  c.stroke(tail);
  c.lineWidth = LEG + 2 * RIM;
  for (const p of Object.values(legs)) c.stroke(p);
  c.lineWidth = 2 * RIM;
  for (const p of [body, head, ...earPaths, ...Object.values(paws)]) c.stroke(p);

  const furTail = () => {
    c.strokeStyle = SEAM;
    c.lineWidth = TAIL + (pose.tailFront > 0.5 ? 1.1 : 0);
    c.stroke(tail);
    c.strokeStyle = FUR;
    c.lineWidth = TAIL;
    c.stroke(tail);
  };
  const leg = (k, seam = 1, pawOnly = false) => {
    if (pawOnly) {
      c.strokeStyle = SEAM;
      c.lineWidth = 1.1;
      c.stroke(paws[k]);
      c.fillStyle = WHITE;
      c.fill(paws[k]);
      return;
    }
    if (seam) {
      c.strokeStyle = SEAM;
      c.lineWidth = LEG + 1.1;
      c.stroke(legs[k]);
      c.lineWidth = 1.1;
      c.stroke(paws[k]);
    }
    c.strokeStyle = FUR;
    c.lineWidth = LEG;
    c.stroke(legs[k]);
    c.fillStyle = WHITE;
    c.fill(paws[k]);
  };
  const over = new Set(pose.over);
  if (pose.tailFront <= 0.5) furTail();
  if (!over.has('bf')) leg('bf', 0);
  if (!over.has('ff')) leg('ff', 0);
  c.fillStyle = FUR;
  c.fill(body);
  c.save();
  c.clip(body);
  c.fillStyle = WHITE;
  if (pose.belly > 0.05) {
    c.fill(
      ellipse(X((pose.hx + pose.cx) / 2), (pose.hy + pose.cy) / 2 - 5, 13 * pose.belly, 7.5 * pose.belly),
    );
  }
  c.fill(ellipse(X(pose.cx + pose.bx), pose.cy + pose.by, 5.6 * pose.bib, 6.4 * pose.bib));
  c.restore();
  if (!over.has('bn')) leg('bn');
  if (!over.has('fn') || pose.tailFront > 0.5) leg('fn');
  if (pose.tailFront > 0.5) furTail();

  ears.forEach((e, i) => {
    c.fillStyle = FUR;
    c.fill(earPaths[i]);
    c.fillStyle = PINK;
    c.fill(placed(EAR_IN, e));
  });
  c.strokeStyle = SEAM;
  c.lineWidth = 0.9;
  c.stroke(head);
  c.fillStyle = FUR;
  c.fill(head);
  drawFace(c, pose, m, yaw);

  c.translate(0, -pose.oy);
  drawBall(c, pose, d);
  c.translate(0, pose.oy);
  for (const k of ['bf', 'ff', 'bn', 'fn']) if (over.has(k)) leg(k, 1, pose.tailFront > 0.5);

  if (pose.tangle > 0.02) {
    c.lineCap = 'round';
    for (const [w, color] of [
      [3.1, WHITE],
      [1.6, YARN],
    ]) {
      c.lineWidth = w;
      c.strokeStyle = color;
      for (let i = 0; i < 4; i++) {
        const k = pose.tangle;
        const grow = 1 + (1 - k) * 0.9;
        c.beginPath();
        c.globalAlpha = min(1, k * 2);
        c.ellipse(
          X((pose.hx + pose.cx) / 2 + (i % 2) * 5 - 1),
          pose.cy - 6 + i * 5.2 - (1 - k) * 8,
          15 * grow,
          4.2,
          (i % 2 ? 0.28 : -0.24) * d,
          0.1,
          PI - 0.1,
        );
        c.stroke();
      }
    }
    c.globalAlpha = 1;
  }
  if (pose.stars > 0.05) {
    for (let i = 0; i < 3; i++) {
      const a = pose.t * 5 + (i * TAU) / 3;
      const x = X(pose.X) + cos(a) * 16;
      const y = pose.Y - 17 + sin(a) * 4;
      c.save();
      c.translate(x, y);
      c.scale(pose.stars, pose.stars);
      const s = new Path2D('M0 -3.4 L1 -1 L3.4 -.8 L1.6 .8 L2.1 3.2 L0 1.9 L-2.1 3.2 L-1.6 .8 L-3.4 -.8 L-1 -1Z');
      c.lineWidth = 1.8;
      c.strokeStyle = WHITE;
      c.stroke(s);
      c.fillStyle = YARN;
      c.fill(s);
      c.restore();
    }
  }
  if (pose.zzz > 0.05) {
    c.font = '800 9px ui-rounded, system-ui, sans-serif';
    for (let i = 0; i < 2; i++) {
      const k = (pose.t * 0.42 + i * 0.5) % 1;
      c.globalAlpha = pose.zzz * sin(k * PI);
      c.save();
      c.translate(X(pose.X) + 9 + k * 7, pose.Y - 14 - k * 13);
      c.scale(0.6 + k * 0.5, 0.6 + k * 0.5);
      c.lineWidth = 2.4;
      c.strokeStyle = WHITE;
      c.strokeText('z', 0, 0);
      c.fillStyle = '#5b5fc7';
      c.fillText('z', 0, 0);
      c.restore();
    }
    c.globalAlpha = 1;
  }
  c.restore();
}
