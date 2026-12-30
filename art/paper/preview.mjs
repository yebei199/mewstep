// SPDX-License-Identifier: GPL-3.0-or-later
// Play the packed theme into docs/preview.webp. Needs ImageMagick 7 and ffmpeg on the PATH.
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const root = join(import.meta.dirname, "../.."), theme = JSON.parse(readFileSync(join(root, "theme/kitten.json")));
const pack = readFileSync(join(root, "theme/kitten.frames")), dir = mkdtempSync(join(tmpdir(), "mewstep-"));
const STEP = 3; // ticks per picture: 20 per second
const WIDTH = 680, HEIGHT = 310, BALL = [340, 165];
// State, copy and how many ticks of a loop to show.
const SCRIPT = [["sit", 0, 50], ["sit-run", 1], ["run", 0, 63], ["turn", 5], ["run", 0, 54], ["brake", 0], ["settle", 0], ["sit", 0, 30], ["sit-hug", 0], ["hug", 0, 96], ["hug-back", 0], ["back", 0, 120], ["back-sit", 1], ["sit", 0, 20], ["sit-pat", 0], ["pat", 0], ["unpat", 0], ["sit", 0, 60], ["sit-sleep", 0], ["sleep", 0, 150]];

const shown = [];
let mirror = false, at = 0;
for (const [name, copy, ticks] of SCRIPT) {
  const s = theme.states[name], hold = s.hold ?? 1, loops = s.then.go === name;
  const length = loops ? ticks : s.count * hold;
  for (let t = 0; t < length; t++) shown.push([s.first + copy * s.count + ((loops ? at : 0) + Math.floor(t / hold)) % s.count, mirror]);
  if (s.flip) mirror = !mirror;
  if (!loops) at = (s.then.at ?? 0) + (s.then.step ?? 0) * copy;
}
try {
  const args = ["-delay", String((STEP * 100) / theme.fps), "-loop", "0", "-dispose", "previous"];
  const made = new Set();
  shown.filter((_, i) => i % STEP === 0).forEach(([i, flip]) => {
    const file = join(dir, `${i}${flip ? "m" : ""}.png`);
    if (!made.has(file)) {
      made.add(file);
      const [start, x, y] = theme.frames[i], raw = join(dir, "raw.png");
      writeFileSync(raw, pack.subarray(start, theme.frames[i + 1]?.[0]));
      const w = pack.readUInt32BE(start + 16), left = Math.round(BALL[0] - (flip ? w - x : x)), top = Math.round(BALL[1] - y);
      execFileSync("magick", ["-size", `${WIDTH}x${HEIGHT}`, "xc:#d8d2c8", "(", raw, ...(flip ? ["-flop"] : []), ")", "-geometry", `${left < 0 ? "" : "+"}${left}${top < 0 ? "" : "+"}${top}`, "-composite", file]);
    }
    args.push(file);
  });
  const film = join(dir, "film.gif");
  execFileSync("magick", [...args, "+dither", "-colors", "48", film]);
  // Small enough to keep in git.
  execFileSync("ffmpeg", ["-loglevel", "error", "-y", "-i", film, "-vf", "fps=12,scale=480:-2:flags=lanczos", "-c:v", "libwebp_anim", "-q:v", "20", "-compression_level", "6", "-loop", "0", join(root, "docs/preview.webp")]);
} finally { rmSync(dir, { recursive: true }); }
console.log(`${Math.ceil(shown.length / STEP)} pictures`);
