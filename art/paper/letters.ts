// SPDX-License-Identifier: GPL-3.0-or-later
// A line of text for the release preview, drawn without any font.
/** Five columns and seven rows of one letter. */
const GLYPHS: Record<string, string> = {
  ' ': '',
  e: '           ### #   #######     ### ',
  h: '#    #    # ## ##  ##   ##   ##   #',
  i: '  #        ##    #    #    #   ### ',
  k: '#    #    #  # # #  ##   # #  #  # ',
  l: ' ##    #    #    #    #    #   ### ',
  n: '          # ## ##  ##   ##   ##   #',
  o: '           ### #   ##   ##   # ### ',
  t: ' #    #   ###   #    #    #     ## ',
};
const DOT = 2;
export const LETTER = 6 * DOT,
  LINE = 7 * DOT;

/** Call `dot` for every pixel of a text whose upper left corner is at x, y. */
export function write(
  text: string,
  x: number,
  y: number,
  dot: (x: number, y: number) => void,
) {
  [...text].forEach((letter, n) => {
    [...GLYPHS[letter]].forEach((ink, i) => {
      if (ink === ' ') return;
      for (let d = 0; d < DOT * DOT; d++)
        dot(
          x + n * LETTER + (i % 5) * DOT + (d % DOT),
          y + Math.floor(i / 5) * DOT + Math.floor(d / DOT),
        );
    });
  });
}
