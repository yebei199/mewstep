// SPDX-License-Identifier: GPL-3.0-or-later
const { PI } = Math;
export function drawing(c: CanvasRenderingContext2D) {
  function fill(path: Path2D, color: string | CanvasGradient) {
    c.fillStyle = color;
    c.fill(path);
  }
  function oval(
    x: number,
    y: number,
    rx: number,
    ry: number,
    color: string | CanvasGradient,
    angle = 0,
  ) {
    const p = new Path2D();
    p.ellipse(x, y, rx, ry, angle, 0, 2 * PI);
    fill(p, color);
  }
  function line(p: Path2D, width: number, color: string) {
    c.lineWidth = width;
    c.lineJoin = c.lineCap = 'round';
    c.strokeStyle = color;
    c.stroke(p);
  }
  return { fill, oval, line };
}
