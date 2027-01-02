// SPDX-License-Identifier: GPL-3.0-or-later
// Runs in the browser: draws single frames, trims them and hands them to the packer.
import { drawGaps } from './ball.ts';
import { finish, theme } from './clips.ts';
import { anchor, render, SPAN } from './draw.ts';
import { AXES, drawDouble, drawNeedle, REACH } from './needle.ts';
import type { Point } from './skeleton.ts';

interface Order {
  /**
   * Frames to draw. Numbers past the last pose of the kitten stand for the needle: first the swings
   * of the scarf, then the double needle along each of `AXES`, and at last the gaps of the ball.
   */
  wanted: number[];
  /** Pixels per drawing unit of the kitten. */
  scale: number;
  /** Pixels per drawing unit of the needle. */
  density: number;
  /** How far the scarf swings in each picture of the needle. */
  swings: number[];
  /** The radius of the ball in the picture of its gaps, in pixels. */
  ball: number;
}
/** A PNG in base64, and where its pointer or pivot is from its upper left corner. */
type Cut = [png: string, x: number, y: number];

const { frames } = theme();

function brush(canvas: OffscreenCanvas) {
  const c = canvas.getContext('2d', { willReadFrequently: true });
  if (!c) throw new Error('no 2D canvas');
  return c;
}
/** Draw one frame and tell where its fixed point is, as a share of the canvas. */
function paint(
  c: OffscreenCanvasRenderingContext2D,
  W: number,
  i: number,
  { density, swings, ball }: Order,
): Point {
  if (i < frames.length) {
    const f = finish(frames[i]);
    render(c, W, f);
    return anchor(f);
  }
  if (REACH * density > W / 2) throw new Error('the needle does not fit');
  c.clearRect(0, 0, W, W);
  const swung = i - frames.length;
  if (swung === swings.length + AXES.length) {
    drawGaps(c, ball);
    return [ball / W, ball / W];
  }
  c.save();
  c.translate(W / 2, W / 2);
  if (swung < swings.length) drawNeedle(c, density, swings[swung]);
  else drawDouble(c, density, AXES[swung - swings.length]);
  c.restore();
  return [0.5, 0.5];
}
/** The smallest box around everything visible, or null when it is blank or touches an edge. */
function bounds({ data }: ImageData, W: number) {
  let x0 = W,
    y0 = W,
    x1 = -1,
    y1 = -1;
  for (let i = 3; i < data.length; i += 4) {
    if (data[i] <= 3) continue;
    const x = ((i - 3) / 4) % W,
      y = Math.floor((i - 3) / 4 / W);
    x0 = Math.min(x0, x);
    x1 = Math.max(x1, x);
    y0 = Math.min(y0, y);
    y1 = y;
  }
  const whole = x1 >= 0 && x0 > 0 && y0 > 0 && x1 < W - 1 && y1 < W - 1;
  return whole ? { x0, y0, width: x1 - x0 + 1, height: y1 - y0 + 1 } : null;
}
async function base64(canvas: OffscreenCanvas) {
  const blob = await canvas.convertToBlob();
  const png = new Uint8Array(await blob.arrayBuffer());
  let text = '';
  for (let j = 0; j < png.length; j += 8192)
    text += String.fromCharCode(...png.subarray(j, j + 8192));
  return btoa(text);
}

export async function draw(order: Order): Promise<Cut[]> {
  const W = Math.round(SPAN * order.scale);
  const full = new OffscreenCanvas(W, W),
    c = brush(full),
    out: Cut[] = [];
  for (const i of order.wanted) {
    const [px, py] = paint(c, W, i, order);
    const box = bounds(c.getImageData(0, 0, W, W), W);
    if (!box) throw new Error(`frame ${i} is blank or clipped`);
    const cut = new OffscreenCanvas(box.width, box.height);
    brush(cut).drawImage(full, -box.x0, -box.y0);
    out.push([
      await base64(cut),
      +(px * W - box.x0).toFixed(2),
      +(py * W - box.y0).toFixed(2),
    ]);
  }
  return out;
}
