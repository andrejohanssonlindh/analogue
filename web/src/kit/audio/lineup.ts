// DK12.4 (D-189): LINE UP. The host delays chosen engines' outputs (the desk's own
// instruments) by a whole number of frames, so outside gear heard back through the desk's
// input lands with them. One stereo delay line per engine, made off the audio path; the
// block runs in place on the engine's output buffer (left at 0, right at `half`). A new
// delay while it runs crossfades from the old one over `fade` frames (DK12.12: no jump, no
// gap). No allocation in `run`.

export class LineDelay {
  private readonly l: Float32Array;
  private readonly r: Float32Array;
  private readonly size: number;
  private pos = 0;
  /** The delay, 0..max frames (set it with `setDelay`). */
  frames = 0;
  /** The delay before the last change, and the frames of the crossfade left. */
  private from = 0;
  private left = 0;

  constructor(
    readonly max: number,
    readonly fade = 0,
  ) {
    // One more than the longest delay: a frame written is read `frames` later.
    this.size = max + 1;
    this.l = new Float32Array(this.size);
    this.r = new Float32Array(this.size);
  }

  /** Silence (the delay was off: nothing old comes out when it is on again). */
  clear(): void {
    this.l.fill(0);
    this.r.fill(0);
    this.pos = 0;
    this.left = 0;
  }

  /** A new delay: from the old one by a crossfade of `fade` frames (at once if none). */
  setDelay(frames: number): void {
    const d = Math.max(0, Math.min(this.max, Math.round(frames)));
    if (d === this.frames) return;
    // From where the output is now: mid-fade, the delay it was fading to.
    this.from = this.frames;
    this.left = this.fade;
    this.frames = d;
  }

  /** Delay `n` frames of `buf` in place: left at 0, right at `half`. */
  run(buf: Float32Array, half: number, n: number): void {
    const size = this.size;
    const d = this.frames;
    let w = this.pos;
    for (let f = 0; f < n; f++) {
      let rd = w - d;
      if (rd < 0) rd += size;
      this.l[w] = buf[f];
      this.r[w] = buf[half + f];
      if (this.left > 0) {
        let ro = w - this.from;
        if (ro < 0) ro += size;
        const g = 1 - this.left / this.fade;
        buf[f] = this.l[ro] + (this.l[rd] - this.l[ro]) * g;
        buf[half + f] = this.r[ro] + (this.r[rd] - this.r[ro]) * g;
        this.left--;
      } else {
        buf[f] = this.l[rd];
        buf[half + f] = this.r[rd];
      }
      if (++w === size) w = 0;
    }
    this.pos = w;
  }
}
