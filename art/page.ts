// SPDX-License-Identifier: GPL-3.0-or-later
/** The element of a page that a selector names. Its absence is a mistake in the page. */
export function find<T extends Element>(
  selector: string,
  kind: new () => T,
): T {
  const found = document.querySelector(selector);
  if (!(found instanceof kind)) throw Error('Missing ' + selector);
  return found;
}
export function context(canvas: HTMLCanvasElement) {
  const c = canvas.getContext('2d');
  if (!c) throw Error('No 2D canvas');
  return c;
}
