// SPDX-License-Identifier: GPL-3.0-or-later
// Draw every frame, trim it and write theme/kitten.json with theme/kitten.frames.
// Needs pngquant on the PATH.
// Usage: CHROME=/path/to/browser node art/paper/pack.mjs node_modules/playwright-core
import { spawn } from "node:child_process";
import { writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { FPS, theme } from "./clips.js";
import { knot, STEPS, SWING } from "./needle.js";

const SIZE = 64; // default on-screen size, the height of the sitting kitten with its border
const TALL = 330; // the same height in drawing units
const DENSITY = 2; // stored pixels per screen pixel at the default size
const WORKERS = 6;
const COLORS = 32; // flat artwork: more colors only make the file bigger

const reduce = (png) => new Promise((done, fail) => {
  const tool = spawn("pngquant", ["--speed", "1", "--nofs", "--strip", String(COLORS), "-"], { stdio: ["pipe", "pipe", "inherit"] }), out = [];
  tool.on("error", fail);
  tool.stdout.on("data", (d) => out.push(d));
  tool.on("close", (code) => (code ? fail(new Error(`pngquant exited with ${code}`)) : done(Buffer.concat(out))));
  tool.stdin.end(png);
});

const { chromium } = await import(pathToFileURL(resolve(process.argv[2], "index.mjs")));
const { frames, states } = theme();
const chrome = await chromium.launch({ executablePath: process.env.CHROME, args: ["--disable-background-networking", ...(process.env.CHROME_ARGS ?? "").split(" ").filter(Boolean)] });
// The needle comes last, with its scarf on the way from the left to the right.
const NEEDLE = frames.length, packed = new Array(NEEDLE + STEPS);
const swings = Array.from({ length: STEPS }, (_, i) => SWING * ((2 * i) / (STEPS - 1) - 1));
try {
  await Promise.all(Array.from({ length: WORKERS }, async (_, worker) => {
    const tab = await chrome.newPage();
    tab.on("pageerror", (err) => { throw err; });
    await tab.route("**/*", (route) => {
      const name = new URL(route.request().url()).pathname.slice(1);
      return name ? route.fulfill({ path: join(import.meta.dirname, name) }) : route.fulfill({ body: "<!doctype html><body>", contentType: "text/html" });
    });
    await tab.goto("http://sprite.local/");
    for (let from = worker; from < packed.length; from += WORKERS * 32) {
      const mine = []; for (let i = from; i < Math.min(packed.length, from + WORKERS * 32); i += WORKERS) mine.push(i);
      const done = await tab.evaluate(async ({ mine, scale, density, swings }) => {
        const { render, SPAN, pivot } = await import("./draw.js"), { theme, finish } = await import("./clips.js"), { drawNeedle, REACH } = await import("./needle.js");
        const { frames } = (window.sheet ??= theme()), W = Math.round(SPAN * scale), k = W / SPAN;
        const full = (window.full ??= new OffscreenCanvas(W, W)), c = full.getContext("2d", { willReadFrequently: true }), out = [];
        for (const i of mine) {
          const f = frames[i] && finish(frames[i]), [px, py] = f ? pivot(f.turn) : [0.5, 0.5];
          if (f) render(c, W, f);
          else { if (REACH * density > W / 2) throw new Error("the needle does not fit"); c.clearRect(0, 0, W, W); c.save(); c.translate(W / 2, W / 2); drawNeedle(c, density, swings[i - frames.length]); c.restore(); }
          const { data } = c.getImageData(0, 0, W, W);
          let x0 = W, y0 = W, x1 = -1, y1 = -1;
          for (let y = 0; y < W; y++) for (let x = 0; x < W; x++) if (data[(y * W + x) * 4 + 3] > 3) { if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; y1 = y; }
          if (x1 < 0 || !x0 || !y0 || x1 === W - 1 || y1 === W - 1) throw new Error(`frame ${i} is blank or clipped`);
          const cut = new OffscreenCanvas(x1 - x0 + 1, y1 - y0 + 1); cut.getContext("2d").drawImage(full, -x0, -y0);
          const png = new Uint8Array(await (await cut.convertToBlob()).arrayBuffer());
          let text = ""; for (let j = 0; j < png.length; j += 8192) text += String.fromCharCode(...png.subarray(j, j + 8192));
          out.push([btoa(text), +(px * W - x0).toFixed(2), +(py * W - y0).toFixed(2)]);
        }
        return out;
      }, { mine, scale: (SIZE * DENSITY) / TALL, density: DENSITY, swings });
      for (const [j, [text, x, y]] of done.entries()) {
        // A palette of its own for every picture would make the resting needle flicker.
        const png = Buffer.from(text, "base64"); packed[mine[j]] = [mine[j] < NEEDLE ? await reduce(png) : png, x, y];
      }
    }
  }));
} finally { await chrome.close(); }

const dir = resolve(import.meta.dirname, "../../theme"), index = [];
let at = 0;
for (const [png, x, y] of packed) { index.push([at, x, y]); at += png.length; }
writeFileSync(join(dir, "kitten.frames"), Buffer.concat(packed.map((p) => p[0])));
const row = (v) => JSON.stringify(v);
writeFileSync(join(dir, "kitten.json"), `{
  "version": 2,
  "fps": ${FPS},
  "size": ${SIZE},
  "density": ${DENSITY},
  "start": "sit",
  "needle": ${row({ first: NEEDLE, swing: SWING, knots: swings.map((s) => knot(s).map((v) => +v.toFixed(2))) })},
  "states": {
${Object.entries(states).map(([k, s]) => `    ${row(k)}: ${row(s)}`).join(",\n")}
  },
  "frames": [
${Array.from({ length: Math.ceil(index.length / 8) }, (_, i) => "    " + index.slice(i * 8, i * 8 + 8).map(row).join(",")).join(",\n")}
  ]
}
`);
console.log(`${packed.length} frames, ${(at / 1e6).toFixed(1)} MB`);
