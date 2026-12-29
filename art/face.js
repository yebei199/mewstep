// SPDX-License-Identifier: GPL-3.0-or-later
const { PI } = Math;
export function drawing(c) {
  function fill(path, color) {
    c.fillStyle = color;
    c.fill(path);
  }
  function oval(x, y, rx, ry, color, angle = 0) {
    const p = new Path2D();
    p.ellipse(x, y, rx, ry, angle, 0, 2 * PI);
    fill(p, color);
  }
  function line(p, width, color) {
    c.lineWidth = width;
    c.lineJoin = c.lineCap = 'round';
    c.strokeStyle = color;
    c.stroke(p);
  }
  return { fill, oval, line };
}
