// DK12.4 (D-189): LINE UP. The host delays chosen engines' outputs (the desk's own
// instruments) by a whole number of frames, so outside gear heard back through the desk's
// input lands with them. One stereo delay line per engine, made off the audio path; the
// block runs in place on the engine's output buffer (left at 0, right at `half`). No
// allocation in `run`.

export class LineDelay {
  private readonly l: Float32Array;
  private readonly r: Float32Array;
  private readonly size: number;
  private pos = 0;
  /** The delay, 0..max frames. */
  frames = 0;

  constructor(readonly max: number) {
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
      buf[f] = this.l[rd];
      buf[half + f] = this.r[rd];
      if (++w === size) w = 0;
    }
    this.pos = w;
  }
}
