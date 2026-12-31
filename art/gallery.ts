// SPDX-License-Identifier: GPL-3.0-or-later
// The page that shows the head at every size, opened as portrait.html.

import type { Skull } from './expression.ts';
import { express } from './expression.ts';
import { context, find } from './page.ts';
import { portrait } from './portrait.ts';

const tracks = (await (await fetch('tracks.json')).json()) as Record<
  string,
  Skull[]
>;
const image = new Image();
image.src = 'large/body/idle10.webp';
await image.decode();
const range = find('input', HTMLInputElement);
const sizes = [36, 64, 112, 224];
const tiles = sizes.map((width) => {
  const figure = document.createElement('figure');
  const canvas = document.createElement('canvas'),
    caption = document.createElement('figcaption');
  canvas.style.width = width + 'px';
  caption.textContent = width + ' px';
  figure.append(canvas, caption);
  find('.sizes', HTMLElement).append(figure);
  return canvas;
});
function prepare(canvas: HTMLCanvasElement, width: number, height: number) {
  const px = Math.max(1, Math.round(width * devicePixelRatio));
  canvas.width = px;
  canvas.height = Math.round(height * devicePixelRatio);
  const c = context(canvas);
  c.scale(px / width, px / width);
  return c;
}
function show(blink = 0) {
  const look = Number(range.value) / 100,
    dark = document.body.classList.contains('dark');
  document
    .querySelectorAll<HTMLCanvasElement>('section canvas')
    .forEach((canvas, i) => {
      const w = canvas.clientWidth;
      const c = prepare(canvas, w, w * 0.84);
      c.translate(w / 2, w * 0.48);
      c.scale(w / 57, w / 57);
      const gaze =
        i === 0
          ? look * 1.1
          : i === 1
            ? 0.62 + 0.45 * look
            : -0.28 + 0.4 * look;
      portrait(c, [0, 0], {
        dark,
        gaze,
        tilt: [0, 0.12, -0.08][i],
        eyeX: 0.65 * Math.sin(gaze),
        eyeY: 0.25,
        interest: [0.52, 0.92, 0][i],
        sleep: i === 2 ? 1 : 0,
        blink: i === 2 ? 1 : blink,
      });
    });
  tiles.forEach((canvas, i) => {
    const w = sizes[i],
      c = prepare(canvas, w, w);
    c.scale(w / 116, w / 116);
    c.drawImage(image, 0, 0, 224, 224, 0, 0, 116, 116);
    express(c, tracks.idle10[0], 'idle', 0, {
      dark,
      blink,
      look: 0.33 * look,
      eyeX: look,
      eyeY: 0.3,
    });
  });
}
let animating = false;
find('#blink', HTMLButtonElement).onclick = () => {
  if (animating) return;
  animating = true;
  const start = performance.now();
  function tick(t: number) {
    const u = Math.min(1, (t - start) / 460);
    show(Math.sin(Math.PI * u) ** 2);
    if (u < 1) requestAnimationFrame(tick);
    else animating = false;
  }
  requestAnimationFrame(tick);
};
find('#dark', HTMLButtonElement).onclick = () => {
  document.body.classList.toggle('dark');
  show();
};
range.oninput = window.onresize = () => show();
show();
