// SPDX-License-Identifier: GPL-3.0-or-later
// Keep the clicked point independent of the kitten. Distances are fractions
// of a sprite tile, while the pose clock is in baked 120 Hz samples.
const { abs, min, max, exp, sign, hypot, cos, PI } = Math;
const landingX = 0.26,
  landingY = 0.27;
const clamp = (x, a, b) => min(b, max(a, x));
const ease = (x) => {
  const a = clamp(x, 0, 1);
  return a * a * (3 - 2 * a);
};
const follow = (x, goal, k, dt) => x + (goal - x) * (1 - exp(-k * dt));
const pulse = (t, start, inTime, hold, outTime) =>
  ease((t - start) / inTime) * (1 - ease((t - start - inTime - hold) / outTime));

export class Acting {
  mode = 'idle';
  frame = 0;
  side = 1;
  quiet = 0;
  tap = false;
  rising = false;
  look = 0;
  mood = 0.55;
  constructor(spec, x, y, width) {
    this.spec = spec;
    this.angle = spec.angles / 2;
    this.x = x;
    this.y = y;
    this.anchorX = x;
    this.anchorY = y;
    this.width = width;
    this.cx = x - width * landingX;
    this.cy = y - width * landingY;
  }
  point(x, y) {
    if (hypot(x - this.x, y - this.y) > 0.15) this.quiet = 0;
    this.x = x;
    this.y = y;
  }
  press() {
    this.tap = true;
    this.quiet = 0;
  }
  enter(mode, frame = 0) {
    this.mode = mode;
    this.frame = frame;
  }
  step(dt, width) {
    const { angles, frames, fps, pivot, entries } = this.spec;
    const advance = dt * fps;
    if (width !== this.width) {
      this.cx = this.anchorX + ((this.cx - this.anchorX) * width) / this.width;
      this.cy = this.anchorY + ((this.cy - this.anchorY) * width) / this.width;
      this.width = width;
    }
    const gap = hypot(this.x - this.anchorX, this.y - this.anchorY) / width;
    const chase = gap > 0.22;
    const dx = (this.x - this.cx) / width;
    const dy = (this.y - this.cy) / width;
    const requested = abs(dx) > 0.09 ? sign(dx) : this.side;
    const wake = this.quiet < 0.24 || this.tap || chase;
    this.quiet += dt;
    if (this.mode === 'sleep') {
      if (wake) this.enter('lie', frames.lie - 1);
      else this.frame = (this.frame + advance * 0.29) % frames.sleep;
    } else if (this.mode === 'lie') {
      // Complete the rise even if the wake-up came from a single tiny motion.
      if (wake) this.rising = true;
      this.frame += advance * (this.rising ? -3.6 : 1);
      if (this.frame <= 0) {
        this.rising = false;
        this.enter('idle');
      } else if (this.frame >= frames.lie - 1) this.enter('sleep');
    } else if (this.mode === 'idle') {
      if (chase) this.enter('sit', frames.sit - 1);
      else if (this.tap) {
        this.tap = false;
        this.enter('tap');
      } else if (this.quiet > 3.15) this.enter('lie');
      else this.frame = (this.frame + advance * 0.62) % frames.idle;
    } else if (this.mode === 'tap') {
      this.frame += advance * (chase ? 2.1 : 1);
      if (this.frame >= frames.tap) this.enter('idle');
    } else if (this.mode === 'sit') {
      this.frame += advance * (chase ? -3.2 : 1.45);
      if (this.frame <= 0) this.enter('run');
      else if (this.frame >= frames.sit - 1) this.enter('idle');
    } else if (this.mode === 'pivot') {
      this.frame += advance;
      this.angle = this.side * angles * cos(PI * min(1, this.frame / (pivot - 1)));
      if (this.frame >= pivot) {
        this.side *= -1;
        this.angle = this.side * angles;
        this.enter('run', (this.entry + this.frame) % frames.run);
      }
    } else {
      const reversing = requested !== this.side;
      const remaining = hypot(dx - landingX * this.side, dy - landingY);
      const braking =
        !reversing && remaining < 0.37 && (this.quiet > 0.07 || remaining < 0.18);
      const aim = this.side * angles * (braking ? 0.5 : 1);
      this.angle += clamp(aim - this.angle, -dt * angles * 6, dt * angles * 6);
      // Move towards a separate landing point. Turning never adds a screen offset.
      const lead = braking ? landingX : 0.35;
      const tx = this.x - this.side * width * lead,
        ty = this.y - landingY * width;
      const distance = hypot(tx - this.cx, ty - this.cy);
      if (!reversing) {
        const stride = min(
          distance,
          dt * width * (1.32 + min(14, (7 * distance) / width)),
        );
        if (distance > 0) {
          this.cx += ((tx - this.cx) * stride) / distance;
          this.cy += ((ty - this.cy) * stride) / distance;
        }
      }
      const pace = reversing
        ? 1
        : braking
          ? 1.15
          : clamp((distance / width) * 3, 0.58, 1.32);
      const strideStep = advance * pace;
      this.frame += strideStep;
      const interval = frames.run / entries;
      if (
        reversing &&
        abs(this.angle) === angles &&
        this.frame % interval < strideStep
      ) {
        this.entry = (Math.floor(this.frame / interval) * interval) % frames.run;
        this.enter('pivot', this.frame % interval);
      } else if (this.frame >= frames.run) {
        this.frame %= frames.run;
        if (braking && abs(this.angle - aim) < 0.5 && distance < 0.08 * width) {
          this.anchorX = this.x;
          this.anchorY = this.y;
          this.enter('sit');
        }
      }
    }
    const watch = clamp(((this.x - this.anchorX) / width) * 1.65, -0.28, 0.28);
    this.look = follow(this.look, watch, 18, dt);
    this.mood = follow(
      this.mood,
      0.56 + 0.42 * pulse(this.quiet, 0, 0.08, 0.3, 0.65),
      9,
      dt,
    );
    const rest = this.mode === 'idle';
    const blink = rest
      ? max(
          pulse(this.quiet, 1.22, 0.08, 0.038, 0.16),
          pulse(this.quiet, 2.37, 0.11, 0.21, 0.15),
        )
      : 0;
    const attention = {
      look: this.look,
      interest: this.mood,
      blink,
      tilt: rest ? this.side * 0.126 * pulse(this.quiet, 0.24, 0.36, 0.3, 0.44) : 0,
      flick: rest ? pulse(this.quiet, 0.7, 0.07, 0.02, 0.13) : 0,
      eyeX: clamp((dx - this.side * 0.17) * 4.6, -1, 1),
      eyeY: clamp(dy * 2.4, -0.7, 0.78),
    };
    const view =
      this.mode === 'pivot'
        ? this.side + '_' + this.entry
        : this.mode === 'run'
          ? Math.round(this.angle)
          : (this.side * angles) / 2;
    return { key: this.mode + view, id: Math.floor(this.frame), attention };
  }
}
