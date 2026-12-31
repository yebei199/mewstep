// 画：把关节变成一张张纸片叠起来。全部是代码算的，不需要任何图片。
import { open, spline } from './poses.ts';
import type {
  Ctx,
  Gap,
  Knot,
  LegName,
  Paw,
  Picture,
  Point,
} from './skeleton.ts';
import { LEGS } from './skeleton.ts';

/** Points of a smooth curve. The third number is how far it bends there. */
type Curve = [x: number, y: number, bend?: number][];
/** A canvas with its context at hand. */
type Layer = HTMLCanvasElement & { g: CanvasRenderingContext2D };
type Hair = [Point, Point, Point, Point];
interface Head {
  x: number;
  y: number;
  size: number;
  yaw: number;
  roll: number;
  pitch: number;
}

const INK = '#211c27',
  CREAM = '#fff1de',
  PINK = '#dc9189',
  NOSE = '#e8948d',
  AMBER = '#f6b84a',
  PUPIL = '#110f14';
const TAU = Math.PI * 2,
  rad = (d: number) => (d * Math.PI) / 180;
export const SPAN = 960; // 画布边长对应多少定稿像素
/** 毛线球中心在画布上的位置（0 到 1）。猫在球的左边还是右边，画布就往哪边让。 */
export const pivot = (turn: number): Point => [
  0.5 + 0.2 * Math.cos(turn * Math.PI),
  0.5,
];

function sheet(W: number): Layer {
  const c = document.createElement('canvas'),
    g = c.getContext('2d');
  if (!g) throw new Error('no 2D canvas');
  c.width = c.height = W;
  return Object.assign(c, { g });
}
const pool = new Map<string, Layer>();
function layer(name: string, W: number): Layer {
  let c = pool.get(name);
  if (!c || c.width !== W) {
    c = sheet(W);
    pool.set(name, c);
  }
  c.g.setTransform(1, 0, 0, 1, 0, 0);
  c.g.globalCompositeOperation = 'source-over';
  c.g.globalAlpha = 1;
  c.g.filter = 'none';
  c.g.clearRect(0, 0, W, W);
  return c;
}
let blur: Element | null = null;
function smoother(): Element {
  if (blur) return blur;
  document.body.insertAdjacentHTML(
    'beforeend',
    `<svg width="0" height="0" style="position:absolute"><filter id="paper-smooth" x="-5%" y="-5%" width="110%" height="110%" color-interpolation-filters="sRGB"><feGaussianBlur id="paper-blur" stdDeviation="4"/><feColorMatrix values="1 0 0 0 0 0 1 0 0 0 0 0 1 0 0 0 0 0 16 -7.2"/></filter></svg>`,
  );
  blur = document.getElementById('paper-blur');
  if (!blur) throw new Error('the paper filter is missing');
  return blur;
}

function curvePath(c: Ctx, knots: Curve, close: boolean) {
  // 经过每个点的平滑曲线
  const n = knots.length,
    at = (i: number) =>
      close ? knots[((i % n) + n) % n] : knots[Math.min(n - 1, Math.max(0, i))];
  c.beginPath();
  c.moveTo(knots[0][0], knots[0][1]);
  for (let i = 0; i < (close ? n : n - 1); i++) {
    const [a, b, d, e] = [at(i - 1), at(i), at(i + 1), at(i + 2)],
      s = b[2] ?? 1,
      r = d[2] ?? 1;
    c.bezierCurveTo(
      b[0] + ((d[0] - a[0]) / 6) * s,
      b[1] + ((d[1] - a[1]) / 6) * s,
      d[0] - ((e[0] - b[0]) / 6) * r,
      d[1] - ((e[1] - b[1]) / 6) * r,
      d[0],
      d[1],
    );
  }
}
function limb(c: Ctx, knots: Knot[]) {
  // 沿关节拉出有粗细的一条，两头圆
  const dots: Knot[] = [];
  for (let i = 0; i + 1 < knots.length; i++) {
    const b = knots[i],
      d = knots[i + 1],
      a = knots[i - 1] ?? b.map((v, k) => 2 * v - d[k]),
      e = knots[i + 2] ?? d.map((v, k) => 2 * v - b[k]);
    for (let s = i ? 1 : 0; s <= 12; s++)
      dots.push(
        [0, 1, 2].map((k) => spline(a[k], b[k], d[k], e[k], s / 12)) as Knot,
      );
  }
  for (let i = 0; i < dots.length; i++) {
    const [x, y, r] = dots[i];
    c.beginPath();
    c.arc(x, y, r, 0, TAU);
    c.fill();
    if (!i) continue;
    // 相邻两个圆之间补上切线围成的四边形，边缘才是直顺的
    const [px, py, pr] = dots[i - 1],
      dx = x - px,
      dy = y - py,
      d = Math.hypot(dx, dy);
    if (d <= Math.abs(r - pr) + 0.01) continue;
    const s = (pr - r) / d,
      k = Math.sqrt(1 - s * s),
      ux = dx / d,
      uy = dy / d;
    const n1 = [ux * s - uy * k, uy * s + ux * k],
      n2 = [ux * s + uy * k, uy * s - ux * k];
    c.beginPath();
    c.moveTo(px + n1[0] * pr, py + n1[1] * pr);
    c.lineTo(x + n1[0] * r, y + n1[1] * r);
    c.lineTo(x + n2[0] * r, y + n2[1] * r);
    c.lineTo(px + n2[0] * pr, py + n2[1] * pr);
    c.closePath();
    c.fill();
  }
}

// ── 头：一个略扁的球，耳朵是立在头顶的两片纸，五官贴在球面上 ──
const EARS: { outer: Knot[]; inner: Knot[] }[] = [-1, 1].map((s) => ({
  outer: [
    [14 * s, 44, 0.4],
    [20 * s, 62, 0.4],
    [44 * s, 80.5, 0.9],
    [59 * s, 87, 1],
    [69 * s, 82, 1],
    [76 * s, 64, 1],
    [81 * s, 18, 0.4],
    [50 * s, 8, 0.4],
  ],
  inner: [
    [37 * s, 60, 0.25],
    [59 * s, 76, 0.5],
    [66 * s, 72, 0.8],
    [71 * s, 38, 0.25],
    [56 * s, 49, 1],
  ],
}));
function headFrame(h: Head) {
  const cy = Math.cos(rad(h.yaw)),
    sy = Math.sin(rad(h.yaw)),
    cp = Math.cos(rad(h.pitch)),
    sp = Math.sin(rad(h.pitch)),
    cr = Math.cos(rad(h.roll)),
    sr = Math.sin(rad(h.roll));
  // 头里的点（x 右，y 朝镜头，z 上）→ 画面
  return (x: number, y: number, z: number): Point => {
    const y1 = y * cp + z * sp * -1,
      z1 = z * cp + y * sp,
      x2 = x * cy + y1 * sy;
    return [
      h.x + (x2 * cr - z1 * sr) * h.size,
      h.y - (x2 * sr + z1 * cr) * h.size,
    ];
  };
}
function drawHead(
  c: Ctx,
  f: Ctx,
  h: Head & { shut: number },
  ear: Picture['ear'],
  blink: number,
  look: Point,
): Hair[] {
  const put = headFrame(h),
    flat = headFrame({ ...h, pitch: h.pitch * 0.1 });
  c.fillStyle = INK;
  const ears = EARS.map((e, i) => {
    const s = i ? 1 : -1,
      far = h.yaw > 0 === (i === 1) ? 1 : 0,
      tilt = -s * ear[far] * 0.75,
      drop = 1 - Math.abs(ear[far]) * 0.45;
    const bend = ([x, z, k]: Knot): Knot => {
      const px = 50 * s,
        dx = x - px,
        dz = (z - 34) * (z > 34 ? drop : 1);
      const [X, Y] = flat(
        px + dx * Math.cos(tilt) - dz * Math.sin(tilt),
        -10,
        34 + dx * Math.sin(tilt) + dz * Math.cos(tilt),
      );
      return [X, Y, k];
    };
    return { outer: e.outer.map(bend), inner: e.inner.map(bend) };
  });
  for (const e of ears) {
    curvePath(c, e.outer, true);
    c.fill();
  }
  // 头的轮廓：球转动时宽窄只变一点点，下半张脸略宽
  const wide = Math.hypot(82 * Math.cos(rad(h.yaw)), 77 * Math.sin(rad(h.yaw))),
    tall = Math.hypot(66 * Math.cos(rad(h.pitch)), 70 * Math.sin(rad(h.pitch))),
    rim: Curve = [];
  for (let i = 0; i < 40; i++) {
    const a = (i / 40) * TAU,
      z = Math.sin(a),
      x = Math.sign(Math.cos(a)) * Math.abs(Math.cos(a)) ** 0.92,
      w = wide * (1 - 0.045 * z);
    const cr = Math.cos(rad(h.roll)),
      sr = Math.sin(rad(h.roll));
    rim.push([
      h.x + (x * w * cr - z * tall * sr) * h.size,
      h.y - (x * w * sr + z * tall * cr) * h.size,
    ]);
  }
  curvePath(c, rim, true);
  c.fill();
  c.fillStyle = PINK;
  for (const e of ears) {
    curvePath(c, e.inner, true);
    c.fill();
  }

  // 五官画在单独一层，裁在头里面
  const on = (turn: number, lift: number, out = 1) => {
    const a = rad(turn),
      b = rad(lift);
    return put(
      82 * Math.sin(a) * Math.cos(b) * out,
      76 * Math.cos(a) * Math.cos(b) * out,
      66 * Math.sin(b) * out,
    );
  };
  const shut = Math.max(h.shut, blink);
  for (const s of [-1, 1]) {
    const [x, y] = on(23.7 * s, -13.2),
      a = rad(23.7 * s + h.yaw),
      w = Math.cos(a * 0.92),
      k = (0.88 + 0.12 * Math.cos(a)) * h.size;
    f.save();
    f.translate(x, y);
    f.rotate(-rad(h.roll));
    f.scale(w * h.size, k);
    if (shut < 0.72) {
      f.save();
      f.scale(1, 1 - 0.92 * (shut / 0.72) ** 1.5);
      f.translate(0, shut * 7);
      f.fillStyle = AMBER;
      f.beginPath();
      f.arc(0, 0, 19.6, 0, TAU);
      f.fill();
      f.save();
      f.beginPath();
      f.arc(0, 0, 19.6, 0, TAU);
      f.clip();
      const cr = Math.cos(rad(h.roll)),
        sr = Math.sin(rad(h.roll)),
        gx = look[0] * cr - look[1] * -sr * -1,
        gy = look[1] * cr + look[0] * sr;
      f.fillStyle = PUPIL;
      f.beginPath();
      f.arc(4.6 * gx, -2.6 + 1.6 * gy, 16.1, 0, TAU);
      f.fill();
      f.restore();
      f.fillStyle = '#fff';
      f.beginPath();
      f.arc(4.6 * gx - 3, -12.5 + 1.2 * gy, 4.9, 0, TAU);
      f.fill();
      f.beginPath();
      f.arc(4.6 * gx + 6, 5 + gy, 1.7, 0, TAU);
      f.fill();
      f.restore();
    } else {
      const t = (shut - 0.72) / 0.28;
      f.fillStyle = CREAM;
      curvePath(
        f,
        [
          [-21, -8 - 1 * t, 0.2],
          [-12, 0.5, 1],
          [0, 3.6, 1],
          [12, 0.5, 1],
          [21, -8 - t, 0.2],
          [13, 5.6, 1],
          [0, 9.8, 1],
          [-13, 5.6, 1],
        ],
        true,
      );
      f.fill();
    }
    f.restore();
  }
  const [nx, ny] = on(0, -30, 1.12);
  f.save();
  f.translate(nx, ny);
  f.rotate(-rad(h.roll));
  f.scale(h.size * Math.cos(rad(h.yaw) * 0.7), h.size);
  f.fillStyle = NOSE;
  curvePath(
    f,
    [
      [-7.4, -2.6, 0.9],
      [0, -4.6, 1],
      [7.4, -2.6, 0.9],
      [4, 2.6, 0.9],
      [0, 5.2, 0.8],
      [-4, 2.6, 0.9],
    ],
    true,
  );
  f.fill();
  f.restore();
  // 胡须
  const hairs: Hair[] = [];
  for (const s of [-1, 1])
    for (const [turn, lift, dx, dz, sag] of [
      [46, -23, 40, 5, 4],
      [47, -30, 41, -3, 5],
      [48, -37, 36, -14, 5],
    ]) {
      const a = rad(turn * s),
        b = rad(lift),
        x = 80 * Math.sin(a) * Math.cos(b),
        y = 70 * Math.cos(a) * Math.cos(b),
        z = 66 * Math.sin(b);
      const root = flat(x, y, z),
        way = (t: number) => {
          const q = flat(
            x + s * dx * t,
            y,
            z + dz * t + sag * Math.sin(Math.PI * t) - ear[0] * 14 * t * t,
          );
          return q;
        };
      hairs.push([root, way(0.33), way(0.66), way(1)]);
    }
  return hairs;
}
function whisker(c: Ctx, h: Hair, color: string, big: number) {
  c.strokeStyle = color;
  c.lineCap = 'round';
  // 由粗到细：三段叠着画
  for (const [end, w] of [
    [1, 0.9],
    [0.72, 1.7],
    [0.45, 2.3],
  ]) {
    const [a, b, d, e] = h,
      m = 3 * end;
    c.lineWidth = w * big;
    c.beginPath();
    c.moveTo(...a);
    const pts = [a, b, d, e];
    for (let i = 1; i <= 12; i++) {
      const u = (m * i) / 12,
        j = Math.min(2, Math.floor(u)),
        t = u - j,
        q = [pts[j - 1] ?? pts[0], pts[j], pts[j + 1], pts[j + 2] ?? pts[3]];
      c.lineTo(
        spline(q[0][0], q[1][0], q[2][0], q[3][0], t),
        spline(q[0][1], q[1][1], q[2][1], q[3][1], t),
      );
    }
    c.stroke();
  }
}

// ── 毛线球：真的一个球，几条宽线带互相压着，逐像素算出滚到哪一面 ──
const R = 32,
  unit = (v: number[]) => {
    const d = Math.hypot(...v);
    return v.map((x) => x / d);
  };
const BANDS = [
  { axis: unit([0.34, 0.86, 0.38]), half: 0.52, step: 0.26 },
  { axis: unit([0.93, 0.1, 0.36]), half: 0.6, step: 0.24 },
  { axis: unit([-0.45, 0.8, 0.4]), half: 2, step: 0.27 },
];
const ballSheet = sheet(0);
/** 球面上这一点有多少是线与线之间的暗缝，0 到 1。 */
function groove(point: [x: number, y: number, z: number], soft: number) {
  const [X, Y, z] = point,
    thick = 0.034;
  for (const b of BANDS) {
    const lat = Math.asin(
      Math.max(-1, Math.min(1, X * b.axis[0] + Y * b.axis[1] + z * b.axis[2])),
    );
    if (Math.abs(lat) > b.half) continue;
    const m = Math.abs(lat / b.step - Math.round(lat / b.step)) * b.step,
      edge = b.half < 2 ? b.half - Math.abs(lat) : 9,
      s = soft / Math.max(0.35, z);
    return Math.max(0, Math.min(1, (thick + s - Math.min(m, edge)) / (2 * s)));
  }
  return 0;
}
function drawBall(c: Ctx, spin: number, k: number) {
  const n = Math.max(24, Math.ceil(R * 2 * k) + 4);
  if (ballSheet.width !== n) ballSheet.width = ballSheet.height = n;
  const { g } = ballSheet,
    img = g.createImageData(n, n),
    d = img.data,
    cs = Math.cos(spin),
    sn = Math.sin(spin),
    soft = 1.1 / (R * k);
  for (let j = 0; j < n; j++)
    for (let i = 0; i < n; i++) {
      const x = (i + 0.5 - n / 2) / (R * k),
        y = -(j + 0.5 - n / 2) / (R * k),
        q = x * x + y * y;
      if (q > 1.08) continue;
      const z = Math.sqrt(Math.max(0, 1 - q)),
        X = x * cs - y * sn,
        Y = x * sn + y * cs;
      const line = groove([X, Y, z], soft);
      const a = Math.max(0, Math.min(1, (1 - Math.sqrt(q)) * R * k + 0.5)),
        o = (j * n + i) * 4;
      d[o] = 242 - 34 * line;
      d[o + 1] = 112 - 34 * line;
      d[o + 2] = 95 - 24 * line;
      d[o + 3] = 255 * a;
    }
  g.putImageData(img, 0, 0);
  c.drawImage(ballSheet, -n / 2 / k, -n / 2 / k, n / k, n / k);
}

/** 把关节标在画好的猫上，调姿势时用。 */
function drawJoints(c: Ctx, p: ReturnType<typeof open>) {
  c.globalAlpha = 1;
  const show = (q: (Knot | Paw)[], color: string) => {
    c.strokeStyle = c.fillStyle = color;
    c.lineWidth = 3;
    c.beginPath();
    for (const [x, y] of q) c.lineTo(x, y);
    c.stroke();
    for (const [x, y] of q) {
      c.beginPath();
      c.arc(x, y, 5, 0, TAU);
      c.fillStyle = color;
      c.fill();
      c.strokeStyle = '#fff';
      c.lineWidth = 1.5;
      c.stroke();
    }
  };
  show(p.spine, '#2f9bff');
  show(p.tail, '#1fbf5a');
  for (const n of LEGS)
    show(
      [...p.legs[n].bones.slice(0, 3), p.legs[n].paw],
      n.startsWith('near') ? '#ff4a3d' : '#ffad4d',
    );
}
/** 把一帧画到 c 上。W 是画布边长；joints 为 true 时把关节标出来。 */
export function render(
  c: Ctx,
  W: number,
  frame: Picture,
  { joints = false } = {},
) {
  const seams = smoother();
  const k = W / SPAN,
    PIVOT = pivot(frame.turn),
    p = open(frame.parts),
    th = frame.turn * Math.PI,
    cs = Math.cos(th),
    lean = frame.lean;
  // 掉头：绕着球转半圈，身体像纸片一样翻过去
  const mid = -165,
    wide = Math.sign(cs || 1) * Math.max(0.3, Math.abs(cs) ** 0.55),
    cat = (g: Ctx) => {
      g.setTransform(k, 0, 0, k, PIVOT[0] * W, PIVOT[1] * W);
      g.translate(mid * cs, 0);
      g.scale(wide, 1);
      g.translate(-mid, 0);
      g.rotate(lean);
    };
  const plain = (g: Ctx) =>
    g.setTransform(k, 0, 0, k, PIVOT[0] * W, PIVOT[1] * W);
  const face01 = Math.min(1, Math.abs(cs) * 1.15);
  // 掉头时头不压扁：它自己从侧脸转到正脸再转过去
  const skull = (g: Ctx) => {
    cat(g);
    const c0 = Math.cos(lean),
      s0 = Math.sin(lean),
      hx = mid * cs + wide * (p.head.x * c0 - p.head.y * s0 - mid),
      hy = p.head.x * s0 + p.head.y * c0;
    g.setTransform(
      k * Math.sign(wide),
      0,
      0,
      k,
      PIVOT[0] * W + hx * k,
      PIVOT[1] * W + hy * k,
    );
    g.translate(-p.head.x, -p.head.y);
  };
  const head = {
    ...p.head,
    yaw: p.head.yaw * face01,
    roll: p.head.roll + ((lean * 180) / Math.PI) * 0.72 * face01,
    shut: p.shut,
  };
  head.roll = p.head.roll * face01 - ((lean * 180) / Math.PI) * 0.6;
  const bones = Object.fromEntries(
    LEGS.map((n) => [n, p.legs[n].bones]),
  ) as Record<LegName, Knot[]>;
  const fill = (name: string, color: string, paint: (g: Ctx) => void) => {
    const o = layer(name, W);
    cat(o.g);
    o.g.fillStyle = color;
    paint(o.g);
    return o;
  };
  const tint = (name: string, src: Layer, color: string) => {
    const o = layer(name, W);
    o.g.drawImage(src, 0, 0);
    o.g.globalCompositeOperation = 'source-in';
    o.g.fillStyle = color;
    o.g.fillRect(0, 0, W, W);
    return o;
  };
  const art = layer('art', W),
    a = art.g,
    sign = Math.sign(wide);

  const shade = (src: Layer, s = 1) => {
    const o = tint('shade', src, '#1a0f12');
    a.save();
    a.globalCompositeOperation = 'source-atop';
    a.globalAlpha = 0.16 * s;
    a.filter = `blur(${2 * k}px)`;
    a.drawImage(o, 0.8 * k, 1.8 * k);
    a.restore();
  };
  // 纸缝：上面那张纸错开一点，露出一弯奶白，两头自然收尖
  const gap = (src: Layer, [dx, dy, hide]: Gap, root?: Point) => {
    if (Math.hypot(dx, dy) < 0.4) return;
    const o = layer('gap', W),
      g = o.g;
    for (let i = 1; i <= 5; i++)
      g.drawImage(src, (dx * sign * k * i) / 5, (dy * k * i) / 5);
    g.globalCompositeOperation = 'destination-out';
    g.drawImage(src, 0, 0);
    if (hide > 1 && root) {
      cat(g);
      const r = g.createRadialGradient(...root, 0, ...root, hide);
      r.addColorStop(0, '#000');
      r.addColorStop(0.8, '#000');
      r.addColorStop(1, '#0000');
      g.fillStyle = r;
      g.fillRect(-2000, -2000, 4000, 4000);
      g.setTransform(1, 0, 0, 1, 0, 0);
    }
    a.save();
    a.globalCompositeOperation = 'source-atop';
    a.drawImage(tint('gapink', o, CREAM), 0, 0);
    a.restore();
  };
  const paw = (name: LegName) => {
    const [x, y, l, w, tilt] = p.legs[name].paw;
    const shape = (g: Ctx) => {
      g.beginPath();
      g.ellipse(x, y, l, w, tilt, 0, TAU);
      g.fill();
    };
    const o = fill('paw', '#b9a390', shape);
    shade(o, 2.2);
    const top = fill('pawtop', CREAM, shape);
    o.g.setTransform(1, 0, 0, 1, 0, 0);
    o.g.globalCompositeOperation = 'source-atop';
    o.g.drawImage(top, -1.4 * k * sign, -1.6 * k);
    a.drawImage(o, 0, 0);
  };

  // 一整张皮：躯干、尾巴和四条腿先叠在一起，再把接缝抹圆
  const raw = fill('raw', INK, (g) => {
    limb(g, p.spine);
    limb(g, p.tail);
    for (const n of LEGS) limb(g, bones[n]);
  });
  seams.setAttribute('stdDeviation', (3.6 * k).toFixed(2));
  a.filter = 'url(#paper-smooth)';
  a.drawImage(raw, 0, 0);
  a.filter = 'none';
  const bib = fill('bib', CREAM, (g) => {
    const s = [0.3, 0.3, 0.7, 0.7, 0.3, 0.7, 0.7, 0.7];
    curvePath(
      g,
      p.bib.map(([x, y], i) => [x, y, s[i]]),
      true,
    );
    g.fill();
  });
  a.drawImage(bib, 0, 0);

  const front = frame.front;
  if (!front.includes('farhind')) paw('farhind');
  if (!front.includes('farfore')) paw('farfore');
  const near = (n: 'nearhind' | 'nearfore') => {
    const o = fill('limb', INK, (g) => limb(g, bones[n]));
    gap(o, p.gaps[n], [bones[n][0][0], bones[n][0][1]]);
    a.drawImage(o, 0, 0);
    if (!front.includes(n)) paw(n);
  };
  near('nearhind');
  if (Math.hypot(...p.gaps.thigh) > 0.4) {
    const o = fill('limb', INK, (g) => {
      g.beginPath();
      g.arc(...bones.nearhind[0], 0, TAU);
      g.fill();
    });
    gap(o, p.gaps.thigh);
    a.drawImage(o, 0, 0);
  }
  if (Math.hypot(...p.gaps.tail) > 0.4) {
    const o = fill('limb', INK, (g) => limb(g, p.tail));
    gap(o, p.gaps.tail);
    a.drawImage(o, 0, 0);
  }
  near('nearfore');

  // 球不跟着身体翻
  const ball = layer('ball', W);
  plain(ball.g);
  ball.g.scale(cs < 0 ? -1 : 1, 1);
  drawBall(ball.g, frame.spin, k);
  shade(ball);
  a.drawImage(ball, 0, 0);
  if (frame.state !== 'sleep') for (const n of front) paw(n);

  const face = layer('face', W),
    top = fill('head', INK, () => {});
  skull(top.g);
  skull(face.g);
  const hairs = drawHead(top.g, face.g, head, frame.ear, frame.blink, [
    frame.look[0] * face01,
    frame.look[1],
  ]);
  gap(top, p.gaps.head);
  const light = fill('light', CREAM, (g) => {
    skull(g);
    for (const h of hairs) whisker(g, h, CREAM, 1);
  });
  light.g.setTransform(1, 0, 0, 1, 0, 0);
  light.g.globalCompositeOperation = 'destination-in';
  light.g.drawImage(top, 0, 0);
  top.g.setTransform(1, 0, 0, 1, 0, 0);
  top.g.globalCompositeOperation = 'source-atop';
  top.g.drawImage(face, 0, 0);
  top.g.drawImage(light, 0, 0);
  shade(top, 1.2);
  a.drawImage(top, 0, 0);
  if (frame.state === 'sleep') for (const n of front) paw(n);
  const dark = fill('dark', INK, (g) => {
    skull(g);
    for (const h of hairs) whisker(g, h, INK, 1.1);
  });
  dark.g.setTransform(1, 0, 0, 1, 0, 0);
  dark.g.globalCompositeOperation = 'destination-out';
  dark.g.drawImage(art, 0, 0);

  // 白边
  const halo = layer('halo', W),
    white = tint('white', art, '#fff'),
    thin = tint('thin', dark, '#fff');
  const spread = (img: Layer, r: number, n: number) => {
    for (let i = 0; i < n; i++)
      halo.g.drawImage(
        img,
        Math.cos((i / n) * TAU) * r * k,
        Math.sin((i / n) * TAU) * r * k,
      );
  };
  // 分两步往外扩，盖章次数少一半，边还是圆的
  spread(white, 7, 14);
  {
    const step = tint('step', halo, '#fff');
    spread(step, 4.5, 12);
  }
  spread(thin, 4.6, 10);
  c.save();
  c.setTransform(1, 0, 0, 1, 0, 0);
  c.clearRect(0, 0, W, W);
  c.filter = `blur(${3 * k}px)`;
  c.globalAlpha = 0.3;
  c.drawImage(tint('shade', halo, '#3a2c26'), 1.5 * k, 4 * k);
  c.filter = 'none';
  c.globalAlpha = 1;
  c.drawImage(halo, 0, 0);
  c.drawImage(art, 0, 0);
  c.drawImage(dark, 0, 0);
  if (joints) {
    cat(c);
    drawJoints(c, p);
  }
  c.restore();
}
