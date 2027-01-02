// 关键姿势。坐标以毛线球中心为原点，x 向前、y 向下，单位是定稿图的像素。
// 第三个数是粗细。腿：根、膝或肘、踝或腕、掌根，最后是脚掌 [x, y, 半长, 半宽, 倾斜度]。
import { RUN } from './run-keys.ts';
import type {
  Gap,
  GapName,
  Knot,
  Leg,
  LegName,
  Parts,
  Paw,
  Picture,
  Point,
  Pose,
  Sketch,
  StrideSketch,
} from './skeleton.ts';
import { GAPS, LEGS, TAIL } from './skeleton.ts';

export type PoseName =
  | 'brake'
  | 'sit'
  | 'pat'
  | 'hug'
  | 'back'
  | 'sleep'
  | 'push'
  | 'wait'
  | 'play'
  | 'kick'
  | 'nap';
/** The bib of a kitten that lies on it, a dot behind the head. */
const UNSEEN: Point[] = [
  [-8, -18],
  [6, -18],
  [8, -13],
  [6, -7],
  [0, -3],
  [-4, -3],
  [-8, -7],
  [-10, -13],
];
/** A crouching kitten with a paw on the ball and the other under its chest. */
const CROUCH: Pick<Sketch, 'farfore' | 'bib' | 'gaps' | 'front' | 'under'> = {
  farfore: [
    [0, -6, 26],
    [14, 8, 18],
    [20, 10, 11],
    [22, 10, 10],
    [24, 8, 12, 9, 0],
  ],
  bib: UNSEEN,
  gaps: { nearhind: [3.8, -2.6, 0], head: [-4, -1.8, 0] },
  front: ['nearfore'],
  under: ['farhind'],
};
/** What the program moves along a line of text. Every pose there is traced around it. */
const PLACE: Point = [80, 0];
const SHEET: Record<PoseName, Sketch> = {
  brake: {
    ball: [578, 366],
    head: { at: [428, 244], size: 0.985, yaw: 22, roll: -5, pitch: -5 },
    spine: [
      [262, 340, 36],
      [298, 322, 44],
      [345, 304, 44],
      [388, 292, 38],
      [412, 276, 28],
    ],
    tail: [
      [250, 344, 16],
      [218, 332, 12],
      [196, 308, 12.5],
      [184, 278, 13.5],
      [180, 248, 14],
      [190, 222, 13.5],
      [210, 208, 12],
    ],
    nearhind: [
      [272, 340, 38],
      [303, 344, 28],
      [292, 370, 18],
      [306, 381, 14],
      [318, 382, 20, 15, 0],
    ],
    farhind: [
      [288, 338, 28],
      [322, 350, 19],
      [320, 370, 14],
      [334, 378, 13],
      [346, 379, 18, 14, 0],
    ],
    nearfore: [
      [380, 305, 32],
      [414, 336, 20],
      [438, 362, 15],
      [450, 373, 14],
      [462, 380, 20, 14, 0],
    ],
    farfore: [
      [402, 300, 18],
      [440, 330, 14.5],
      [468, 356, 13],
      [482, 369, 13],
      [494, 377, 18, 13.5, 0],
    ],
    bib: [
      [394, 285],
      [446, 288],
      [446, 302],
      [438, 318],
      [428, 332],
      [420, 336],
      [410, 320],
      [398, 303],
    ],
    gaps: { nearhind: [3.8, -2.6, 0], nearfore: [3, -3, 56] },
  },
  sit: {
    ball: [1355, 386],
    head: { at: [1280, 222], size: 1, yaw: 24.5, roll: 0, pitch: 0 },
    spine: [
      [1198, 374, 40],
      [1204, 350, 45],
      [1224, 318, 45],
      [1250, 290, 38],
      [1274, 278, 30],
    ],
    tail: [
      [1204, 394, 15],
      [1166, 399, 12.5],
      [1138, 404, 12.5],
      [1112, 400, 13.5],
      [1096, 387, 14],
      [1095, 370, 13.5],
    ],
    nearhind: [
      [1202, 370, 40],
      [1210, 371, 39],
      [1222, 388, 26],
      [1234, 400, 14],
      [1242, 401, 18.5, 13.5, 0],
    ],
    farhind: [
      [1208, 372, 30],
      [1216, 374, 28],
      [1226, 390, 18],
      [1236, 402, 11],
      [1244, 402, 14, 11, 0],
    ],
    nearfore: [
      [1244, 310, 26],
      [1256, 340, 19],
      [1263, 365, 15],
      [1266, 388, 15],
      [1275, 398, 18.5, 14.5, 0],
    ],
    farfore: [
      [1294, 292, 16],
      [1292, 330, 14],
      [1291, 360, 13],
      [1294, 388, 13],
      [1304, 396.5, 17, 14, 0],
    ],
    bib: [
      [1258, 284],
      [1307, 284],
      [1304.4, 302],
      [1294.8, 322],
      [1281.8, 342],
      [1281.6, 379],
      [1276.4, 350],
      [1270.8, 318],
    ],
    gaps: { nearhind: [4, -2.8, 0], nearfore: [3.8, 0, 50] },
  },
  pat: {
    ball: [1355, 386],
    head: { at: [1294, 230], size: 1, yaw: 20, roll: -7, pitch: -8 },
    spine: [
      [1200, 374, 40],
      [1208, 349, 45],
      [1232, 317, 45],
      [1262, 291, 38],
      [1284, 282, 30],
    ],
    tail: [
      [1204, 394, 15],
      [1166, 399, 12.5],
      [1138, 402, 12.5],
      [1112, 394, 13.5],
      [1096, 376, 14],
      [1095, 352, 13.5],
    ],
    nearhind: [
      [1204, 370, 40],
      [1212, 371, 39],
      [1224, 388, 26],
      [1236, 400, 14],
      [1244, 401, 18.5, 13.5, 0],
    ],
    farhind: [
      [1210, 372, 30],
      [1218, 374, 28],
      [1228, 390, 18],
      [1238, 402, 11],
      [1246, 402, 14, 11, 0],
    ],
    nearfore: [
      [1262, 314, 27],
      [1291, 337, 19],
      [1318, 344, 15.5],
      [1333, 344, 14.5],
      [1343, 344, 18, 15.5, 0],
    ],
    farfore: [
      [1298, 296, 17],
      [1296, 332, 14],
      [1294, 362, 13],
      [1296, 388, 13],
      [1305, 396.5, 17, 14, 0],
    ],
    bib: [
      [1270, 288],
      [1318, 290],
      [1316, 306],
      [1308, 330],
      [1294, 356],
      [1288, 366],
      [1284, 346],
      [1278, 318],
    ],
    gaps: { nearhind: [4, -2.8, 0], nearfore: [0.6, 3.6, 40] },
    front: ['nearfore'],
  },
  hug: {
    ball: [339, 784],
    head: { at: [304, 667], size: 1.02, yaw: 24.5, roll: 10, pitch: 0 },
    spine: [
      [240, 841, 37],
      [243.6, 818.6, 41],
      [259.5, 790, 40],
      [278.6, 758, 34],
      [294.5, 736, 28],
    ],
    tail: [
      [236, 862, 15],
      [212, 867, 12.5],
      [189.5, 866, 12.5],
      [169, 852, 13.5],
      [160, 825, 13.5],
      [167, 796, 13],
      [173, 768, 12.5],
      [165.7, 747, 12],
      [147, 739, 11.5],
    ],
    nearhind: [
      [243.6, 841, 37],
      [259.5, 841, 37],
      [277, 857, 21],
      [288, 866, 14],
      [299, 863, 21, 16.5, 0],
    ],
    farhind: [
      [313, 851, 20],
      [340, 846, 17],
      [352, 842, 16],
      [352, 858, 15],
      [360, 861.6, 20.5, 15, 0],
    ],
    nearfore: [
      [269, 764.5, 26],
      [272.25, 774.75, 22],
      [275.5, 785, 18],
      [291, 787, 14],
      [301, 779, 18, 18, 0],
    ],
    farfore: [
      [332, 764, 14],
      [340, 768, 13.5],
      [348, 772, 13],
      [364, 780, 12],
      [380, 784, 17, 19, 0],
    ],
    bib: [
      [284, 733],
      [345, 728],
      [358, 750],
      [345, 830],
      [320, 857.4],
      [300, 845.7],
      [281, 809],
      [291, 775],
    ],
    gaps: { nearfore: [0, 4, 0] },
    front: ['nearfore', 'farfore'],
  },
  back: {
    ball: [735, 672],
    head: { at: [882, 768], size: 0.97, yaw: -24.5, roll: -30, pitch: 22 },
    spine: [
      [679, 832, 35],
      [726.4, 840, 37],
      [778.4, 835, 38],
      [830, 817, 36],
      [862, 796, 30],
    ],
    tail: [
      [690, 856, 15],
      [665, 859, 11.5],
      [627, 847.7, 11.5],
      [594, 828, 12.5],
      [565.7, 816, 13.5],
      [542, 816, 14],
      [521, 826, 14],
    ],
    nearhind: [
      [685, 815, 45],
      [688.6, 775, 21],
      [692, 746, 18],
      [701, 727, 16],
      [707.5, 722.4, 17.5, 16, 0],
    ],
    farhind: [
      [655, 805, 17],
      [646, 788, 17],
      [644, 760, 16.5],
      [653, 727, 15.5],
      [656.4, 714, 17.5, 17.5, 0],
    ],
    nearfore: [
      [803, 812, 28],
      [794, 788, 26],
      [780, 757, 20],
      [768, 727, 16.5],
      [766, 714, 17, 16, 0],
    ],
    farfore: [
      [816, 795, 16],
      [815, 760, 14],
      [805, 730, 13],
      [798, 712, 13],
      [795, 699, 15, 15, 0],
    ],
    bib: [
      [724, 776.8],
      [747.7, 771],
      [816, 776.8],
      [855, 812],
      [823.8, 818.8],
      [792.6, 802.8],
      [766.6, 803.7],
      [728, 825.5],
    ],
    gaps: { thigh: [0.4, -4, 0] },
    front: ['nearfore', 'nearhind'],
  },
  sleep: {
    ball: [1438, 820],
    head: { at: [1337, 752], size: 1, yaw: 15, roll: 0, pitch: -9 },
    spine: [
      [1168.7, 811, 60],
      [1183, 777, 65],
      [1211, 761, 62],
      [1246.7, 767.7, 52],
      [1278.6, 785, 40],
    ],
    tail: [
      [1130, 802, 24],
      [1151, 840, 22.5],
      [1186, 853.5, 19.5],
      [1222, 854, 20],
      [1261, 847, 23],
      [1294, 843, 24],
    ],
    nearhind: [
      [1200.6, 800, 47],
      [1206, 812, 36],
      [1212, 830, 24],
      [1222, 846, 12],
      [1232, 850, 14, 11, 0],
    ],
    farhind: [
      [1200.6, 800, 40],
      [1206, 812, 30],
      [1212, 830, 22],
      [1218, 846, 12],
      [1224, 850, 14, 11, 0],
    ],
    nearfore: [
      [1268, 800, 26],
      [1290, 820, 18],
      [1312, 830, 14],
      [1324, 832, 13],
      [1337, 832.6, 21.5, 17, 0],
    ],
    farfore: [
      [1300, 795, 18],
      [1330, 815, 14],
      [1352, 828, 12],
      [1364, 832, 11],
      [1378.6, 833, 18, 13.5, 0],
    ],
    bib: [
      [1330, 775],
      [1344, 775],
      [1346, 780],
      [1344, 786],
      [1338, 790],
      [1334, 790],
      [1330, 786],
      [1328, 780],
    ],
    gaps: { thigh: [4.2, -2.8, 0], tail: [0.6, -4.2, 0], head: [-4, -1.8, 0] },
    chin: ['farfore', 'nearfore'],
    shut: 1,
  },
  // On the edge of a line, which is 27 below. There the program moves the place at 80, 0, and the ball is where `yarn` is.
  // Flat behind the ball, the tail stretched out. crawl.ts moves the legs.
  push: {
    ball: PLACE,
    yarn: [137, -6],
    head: { at: [8, -55], size: 1, yaw: 22, roll: 1, pitch: -2 },
    spine: [
      [-252, -12, 37],
      [-204, -14, 40],
      [-150, -10, 36],
      [-96, -13, 39],
      [-30, -12, 36],
    ],
    tail: [
      [-272, -6, 17],
      [-312, 3, 14],
      [-354, 7, 13],
      [-396, 6, 13],
      [-434, 2, 13.5],
      [-464, -10, 13],
    ],
    nearhind: [
      [-232, -16, 37],
      [-200, -4, 27],
      [-236, 12, 15],
      [-229, 15, 13],
      [-221, 15.5, 19, 12, 0],
    ],
    farhind: [
      [-222, -16, 32],
      [-190, -4, 22],
      [-226, 12, 14],
      [-219, 15, 12],
      [-211, 16, 18, 11.5, 0],
    ],
    nearfore: [
      [-32, -16, 33],
      [-40, 7, 20],
      [-2, 10, 13.5],
      [7, 14, 12.5],
      [15, 15, 19, 12.5, 0],
    ],
    farfore: [
      [-20, -14, 28],
      [-10, 7, 18],
      [28, 10, 13],
      [37, 14, 12],
      [45, 15.5, 18, 12, 0],
    ],
    bib: UNSEEN,
    gaps: { nearhind: [4.2, 0, 47], head: [-4, -1.8, 0] },
    front: ['nearfore'],
    under: ['farhind'],
  },
  // Crouching with a paw on the ball.
  wait: {
    ball: PLACE,
    yarn: [137, -6],
    head: { at: [4, -62], size: 1, yaw: 22, roll: -3, pitch: -6 },
    spine: [
      [-160, -24, 50],
      [-136, -38, 58],
      [-94, -36, 56],
      [-48, -28, 50],
      [-14, -12, 37],
    ],
    tail: [
      [-166, 14, 15],
      [-204, 15.5, 12.5],
      [-230, 15, 12.5],
      [-250, 4, 13],
      [-256, -16, 13.5],
      [-246, -34, 13],
    ],
    nearhind: [
      [-152, -22, 47],
      [-136, -16, 40],
      [-130, 2, 24],
      [-122, 12, 14],
      [-112, 14, 19, 13, 0],
    ],
    farhind: [
      [-140, -20, 34],
      [-122, -14, 28],
      [-112, 4, 17],
      [-100, 13, 11],
      [-88, 14.5, 15, 11.5, 0],
    ],
    nearfore: [
      [-16, -8, 32],
      [24, 4, 20],
      [62, 8, 15],
      [80, 6, 14.5],
      [98, 1, 18.5, 14.5, -12],
    ],
    ...CROUCH,
  },
  // The rump up and a paw on top of the ball.
  play: {
    ball: PLACE,
    yarn: [137, -6],
    head: { at: [-6, -68], size: 1, yaw: 24, roll: -5, pitch: -6 },
    spine: [
      [-160, -52, 48],
      [-136, -64, 50],
      [-96, -50, 50],
      [-52, -30, 46],
      [-14, -12, 37],
    ],
    tail: [
      [-184, -66, 16],
      [-208, -84, 13],
      [-220, -108, 13],
      [-212, -134, 13.5],
      [-190, -146, 14],
      [-170, -138, 13],
    ],
    nearhind: [
      [-156, -48, 47],
      [-134, -24, 31],
      [-144, 4, 17],
      [-130, 13, 14],
      [-118, 14, 19, 13, 0],
    ],
    farhind: [
      [-134, -44, 34],
      [-108, -16, 22],
      [-114, 6, 15],
      [-102, 13, 13],
      [-88, 14, 17, 12.5, 0],
    ],
    nearfore: [
      [-16, -10, 32],
      [42, 3, 20],
      [80, 0, 16],
      [92, -10, 15],
      [104, -24, 18, 15, -50],
    ],
    ...CROUCH,
  },
  // On its back with the ball on its belly.
  kick: {
    ball: PLACE,
    yarn: [-48, -40],
    head: { at: [64, -47], size: 0.98, yaw: -23, roll: -37, pitch: 12 },
    spine: [
      [-126, -12, 38],
      [-82, -8, 36],
      [-38, -8, 36],
      [6, -14, 38],
      [38, -24, 32],
    ],
    tail: [
      [-130, 8, 16],
      [-162, 14, 13],
      [-192, 12, 13],
      [-212, -4, 13.5],
      [-212, -28, 14],
      [-196, -44, 13.5],
    ],
    nearhind: [
      [-122, -18, 42],
      [-114, -48, 24],
      [-102, -62, 18],
      [-92, -56, 16],
      [-82, -48, 17.5, 15.5, 60],
    ],
    farhind: [
      [-134, -31, 25],
      [-140, -62, 19],
      [-125, -85, 16],
      [-113, -89, 15],
      [-102, -90, 17, 15, -10],
    ],
    nearfore: [
      [6, -18, 30],
      [-2, -30, 24],
      [-12, -28, 19],
      [-20, -26, 16],
      [-28, -24, 17, 15, 20],
    ],
    farfore: [
      [14, -40, 18],
      [4, -62, 15],
      [-12, -72, 14],
      [-22, -72, 13],
      [-32, -70, 15.5, 14, -20],
    ],
    bib: [
      [-62, -42],
      [-54, -44],
      [-38, -44],
      [-30, -40],
      [-34, -30],
      [-44, -28],
      [-54, -28],
      [-62, -32],
    ],
    gaps: { thigh: [0, -4, 0], head: [-3, 1, 0] },
    front: ['nearfore', 'farfore', 'nearhind', 'farhind'],
  },
  // A loaf with its chin on the ball. The tail hides the near hind foot.
  nap: {
    ball: PLACE,
    yarn: [62, -6],
    head: { at: [6, -76], size: 1, yaw: 20, roll: -9, pitch: -4 },
    spine: [
      [-192, -23, 50],
      [-154, -40, 66],
      [-102, -43, 66],
      [-50, -36, 54],
      [-14, -22, 42],
    ],
    tail: [
      [-238, 7, 17],
      [-214, 11.5, 15],
      [-176, 14, 13.5],
      [-136, 14, 13],
      [-106, 6, 12.5],
      [-96, -14, 12],
      [-110, -32, 11.5],
      [-130, -30, 11],
    ],
    nearhind: [
      [-172, -14, 41],
      [-168, -12, 38],
      [-172, -2, 26],
      [-178, 10, 13],
      [-170, 14.5, 18, 11, 0],
    ],
    farhind: [
      [-150, -10, 30],
      [-146, -4, 26],
      [-140, 4, 18],
      [-136, 10, 11],
      [-128, 11, 14, 11, 0],
    ],
    nearfore: [
      [-22, -10, 32],
      [-2, 2, 21],
      [14, 6, 16],
      [22, 4, 14],
      [36, 2, 18, 14, -12],
    ],
    farfore: [
      [10, -6, 26],
      [30, 6, 18],
      [44, 12, 13],
      [60, 14.5, 12],
      [90, 8, 15, 14, -50],
    ],
    bib: UNSEEN,
    gaps: { head: [-4, -1.8, 0] },
    front: ['nearfore', 'farfore'],
    under: ['farhind'],
    wrap: 4,
    shut: 1,
  },
};

const mix = (a: number, b: number, k: number) => a + (b - a) * k;
export const spline = (
  a: number,
  b: number,
  c: number,
  d: number,
  t: number,
) => {
  const t2 = t * t,
    t3 = t2 * t;
  return (
    b * (2 * t3 - 3 * t2 + 1) +
    (c - a) * 0.5 * (t3 - 2 * t2 + t) +
    c * (3 * t2 - 2 * t3) +
    (d - b) * 0.5 * (t3 - t2)
  );
};
function along(knots: Knot[], n: number): [Knot[], number] {
  // 沿曲线取 n+1 个点，每节一样长
  const fine: Knot[] = [];
  for (let i = 0; i + 1 < knots.length; i++) {
    const b = knots[i],
      c = knots[i + 1],
      a = knots[i - 1] ?? b.map((v, k) => 2 * v - c[k]),
      d = knots[i + 2] ?? c.map((v, k) => 2 * v - b[k]);
    for (let s = i ? 1 : 0; s <= 16; s++)
      fine.push(
        b.map((_, k) => spline(a[k], b[k], c[k], d[k], s / 16)) as Knot,
      );
  }
  const run = [0];
  for (let i = 1; i < fine.length; i++)
    run.push(
      run[i - 1] +
        Math.hypot(fine[i][0] - fine[i - 1][0], fine[i][1] - fine[i - 1][1]),
    );
  const out: Knot[] = [],
    total = run[run.length - 1];
  for (let j = 0, i = 0; j <= n; j++) {
    const want = (total * j) / n;
    while (i < run.length - 2 && run[i + 1] < want) i++;
    const k = Math.min(1, (want - run[i]) / (run[i + 1] - run[i] || 1));
    out.push(fine[i].map((v, q) => mix(v, fine[i + 1][q], k)) as Knot);
  }
  return [out, total / n];
}

/** 把一个姿势摊平成一组组数字，每组各有各的跟随速度。尾巴记角度，不记位置，过渡时才会甩而不是缩。 */
function flatten(p: Sketch): Pose {
  const [bx, by] = p.ball,
    X = (v: number) => v - bx,
    Y = (v: number) => v - by;
  const [nodes, step] = along(p.tail, TAIL),
    bend: number[] = [];
  let last = Math.PI;
  for (let i = 0; i < TAIL; i++) {
    let a = Math.atan2(
      nodes[i + 1][1] - nodes[i][1],
      nodes[i + 1][0] - nodes[i][0],
    );
    while (a - last > Math.PI) a -= 2 * Math.PI;
    while (a - last < -Math.PI) a += 2 * Math.PI;
    bend.push(a);
    last = a;
  }
  const parts = {
    head: [
      X(p.head.at[0]),
      Y(p.head.at[1]),
      p.head.size,
      p.head.yaw,
      p.head.roll,
      p.head.pitch,
    ],
    spine: p.spine.flatMap(([x, y, r]) => [X(x), Y(y), r]),
    tail: [X(nodes[0][0]), Y(nodes[0][1]), step, ...bend],
    tailfat: nodes.map((q) => q[2]),
    wrap: [p.wrap ?? 0],
    bib: p.bib.flatMap(([x, y]) => [X(x), Y(y)]),
    gaps: GAPS.flatMap((k) => p.gaps[k] ?? [0, 0, 0]),
    mood: [p.shut ?? 0],
    yarn: p.yarn ? [X(p.yarn[0]), Y(p.yarn[1])] : [0, 0],
  } as Parts;
  for (const k of LEGS) {
    const l = p[k];
    parts[k] = [
      ...l.slice(0, 4).flatMap(([x, y, q]) => [X(x), Y(y), q]),
      X(l[4][0]),
      Y(l[4][1]),
      l[4][2],
      l[4][3],
      (l[4][4] * Math.PI) / 180,
    ];
  }
  return {
    parts,
    front: p.front ?? [],
    chin: p.chin ?? [],
    under: p.under ?? [],
  };
}
export const POSES = Object.fromEntries(
  Object.entries(SHEET).map(([k, p]) => [k, flatten(p)]),
) as Record<PoseName, Pose>;

// 分解图里的猫比定稿小一圈，按头宽放大到一样；头固定在球后面，脚踩同一条地面线
const GROW = 1.2,
  AHEAD = 162,
  FLOOR = 28,
  LONG = { hind: [31, 36], fore: [30, 28] };
function stride(p: StrideSketch): Pose {
  const X = (x: number) => (x - p.at[0]) * GROW - AHEAD,
    Y = (y: number) => (y - p.at[1]) * GROW + FLOOR - p.ground * GROW,
    dot = ([x, y, r]: Knot): Knot => [X(x), Y(y), r * GROW];
  const q = {
    ball: [0, 0],
    head: {
      at: [X(p.at[0]), Y(p.at[1])],
      size: 0.96,
      yaw: 24.5,
      roll: 6,
      pitch: 0,
    },
    spine: p.spine.map(dot),
    tail: p.tail.map(dot),
    bib: p.bib.map(([x, y]) => [X(x), Y(y)]),
    gaps: p.gaps,
  } as Sketch;
  for (const k of LEGS) {
    const [root, middle, ankle, heel, w] = p[k],
      paw: Paw = [X(w[0]), Y(w[1]), w[2] * GROW, w[3] * GROW, w[4]],
      [shin, foot] = LONG[k.endsWith('hind') ? 'hind' : 'fore'];
    q[k] = [dot(root), dot(middle), dot(ankle), dot(heel), paw];
    fix(q[k], shin, foot, 0.75);
  }
  return flatten(q);
}
/** 从脚掌往上，把脚和小腿拉回固定长度；多出来的差由埋在身体里的大腿吸收。 */
function fix(l: Leg, shin: number, foot: number, k: number) {
  const pull = (from: Knot | Paw, to: Knot, want: number) => {
    const dx = to[0] - from[0],
      dy = to[1] - from[1],
      d = Math.hypot(dx, dy) || 1,
      n = d + (want - d) * k;
    const x = from[0] + (dx / d) * n,
      y = from[1] + (dy / d) * n,
      m = [x - to[0], y - to[1]];
    to[0] = x;
    to[1] = y;
    return m;
  };
  const m = pull(l[4], l[2], foot);
  l[1][0] += m[0];
  l[1][1] += m[1];
  pull(l[2], l[1], shin);
}
export const STRIDE = RUN.map(stride);

/** The outline of the kitten and its ball on a line, with the white border, seen from the place that the program moves. */
export const LYING = {
  /** The left end of the crouching kitten, without the tail. */
  tail: -351,
  ears: -182,
  edge: 41,
  /** The left end of the ball, and how far it or its loose end reaches to the right. */
  ball: 13,
  front: 126,
};

/** 解包成好读的名字，给绘图用。 */
export function open({ parts, floor }: Pick<Picture, 'parts' | 'floor'>) {
  const pick = (a: number[], n: number) =>
    Array.from({ length: a.length / n }, (_, i) => a.slice(i * n, i * n + n));
  const [x, y, size, yaw, roll, pitch] = parts.head,
    tail: Knot[] = [[parts.tail[0], parts.tail[1], parts.tailfat[0]]];
  for (let i = 0; i < TAIL; i++) {
    const [px, py] = tail[i],
      a = parts.tail[3 + i];
    // A tail that swings round on the ground only looks shorter on its way.
    const r = parts.tailfat[i + 1],
      y = py + Math.sin(a) * parts.tail[2];
    tail.push([
      px + Math.cos(a) * parts.tail[2],
      Math.min(y, Math.max(py, floor - r)),
      r,
    ]);
  }
  const legs = Object.fromEntries(
    LEGS.map((k) => {
      const l = parts[k];
      return [k, { bones: pick(l.slice(0, 12), 3), paw: l.slice(12, 17) }];
    }),
  ) as Record<LegName, { bones: Knot[]; paw: Paw }>;
  return {
    head: { x, y, size, yaw, roll, pitch },
    spine: pick(parts.spine, 3) as Knot[],
    tail,
    wrap: parts.wrap[0],
    legs,
    bib: pick(parts.bib, 2) as Point[],
    gaps: Object.fromEntries(
      GAPS.map((k, i) => [k, parts.gaps.slice(i * 3, i * 3 + 3)]),
    ) as Record<GapName, Gap>,
    shut: parts.mood[0],
    yarn: parts.yarn as Point,
  };
}
