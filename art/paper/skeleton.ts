// The joints that poses, movement and drawing share.
export const LEGS = ['nearhind', 'farhind', 'nearfore', 'farfore'] as const;
export type LegName = (typeof LEGS)[number];
/** Where one sheet of paper lies on another and leaves a cream gap. */
export const GAPS = ['nearhind', 'nearfore', 'thigh', 'tail', 'head'] as const;
export type GapName = (typeof GAPS)[number];
/** Links in the tail. */
export const TAIL = 12;

export type Point = [x: number, y: number];
export type Knot = [x: number, y: number, radius: number];
export type Paw = [
  x: number,
  y: number,
  length: number,
  width: number,
  tilt: number,
];
/** Hip or shoulder, knee or elbow, ankle or wrist, heel, paw. */
export type Leg = [root: Knot, middle: Knot, ankle: Knot, heel: Knot, paw: Paw];
/** How far the upper sheet is shifted, and how far from its root the gap stays hidden. */
export type Gap = [dx: number, dy: number, hide: number];

/** What every traced drawing records. */
interface Outline extends Record<LegName, Leg> {
  spine: Knot[];
  tail: Knot[];
  bib: Point[];
  gaps: Partial<Record<GapName, Gap>>;
}
/** A pose as traced, in pixels of its sheet. */
export interface Sketch extends Outline {
  ball: Point;
  head: { at: Point; size: number; yaw: number; roll: number; pitch: number };
  front?: LegName[];
  chin?: LegName[];
  under?: LegName[];
  wrap?: number;
  shut?: number;
}
/** A key pose of the gallop, traced around the head. */
export interface StrideSketch extends Outline {
  at: Point;
  ground: number;
}

/** A pose as plain numbers, grouped by how soon they arrive in a bridge. */
export type Parts = Record<
  | 'head'
  | 'spine'
  | 'tail'
  | 'tailfat'
  | 'wrap'
  | 'bib'
  | 'gaps'
  | 'mood'
  | LegName,
  number[]
>;
export interface Pose {
  parts: Parts;
  /** Paws that lie on the ball. */
  front: LegName[];
  /** Paws that the head rests on. */
  chin: LegName[];
  /** Paws that go behind the body when it lies on them. */
  under: LegName[];
}
/** Who is in the picture. */
export type Cast = 'both' | 'kitten' | 'ball';
/** One picture, ready for the painter. */
export interface Picture extends Pose {
  cast: Cast;
  /** The tail of a kitten without its ball lies on the ground here and does not sink below it. */
  floor: number;
  /** From 0, facing right, to 1, facing left. */
  turn: number;
  lean: number;
  ear: [near: number, far: number];
  blink: number;
  spin: number;
  /** The loose end of the yarn, from 1, curled ahead of the ball, to -1, trailing behind. */
  loose: number;
  look: Point;
}
export type Ctx = CanvasRenderingContext2D | OffscreenCanvasRenderingContext2D;
