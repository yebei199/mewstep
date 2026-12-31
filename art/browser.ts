// SPDX-License-Identifier: GPL-3.0-or-later
// What every tool that draws in a browser needs.
import { execFileSync } from 'node:child_process';
import { join, resolve } from 'node:path';
import { chromium } from 'playwright-core';

/** Check the artwork code, compile it for the browser and return the directory with the result. */
export function compile(): string {
  const root = resolve(import.meta.dirname, '..'),
    out = join(root, 'target/art');
  execFileSync(
    join(root, 'node_modules/.bin/tsc'),
    ['-p', root, '--noEmit', 'false', '--outDir', out],
    { stdio: 'inherit' },
  );
  return out;
}
/** Start the browser named by CHROME, or the one playwright-core finds. */
export function launch(args: string[] = []) {
  const path = process.env.CHROME;
  return chromium.launch({
    ...(path && { executablePath: path }),
    args: ['--disable-background-networking', ...args],
  });
}
