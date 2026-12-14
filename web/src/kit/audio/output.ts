// DK2.3: the desk host's output stage, run on the mix in the worklet each block: a level,
// then (when on) a peak limiter that keeps every sample at or under -1 dBFS. The limiter's
// gain alone gives that: on a peak above the threshold it drops at once to threshold/peak
// (no look-ahead, so no latency) and recovers over `releaseMs` only towards a gain that
// keeps the sample under the threshold. A soft clip from 0.9 sits behind it; finite input
// never reaches it, so it only guards against rounding. Below the threshold the mix passes
// unchanged (no make-up gain). A non-finite sample (an engine gone wrong) is silenced,
// so it cannot leave NaN in the mix or the gain. No allocation per block.

/** -1 dBFS. */
export const LIMIT_THRESHOLD = 10 ** (-1 / 20);

/** Soft clip: unity up to 0.9, then a tanh knee towards 1.0 (never above). */
export function softClip(v: number): number {
  const a = Math.abs(v);
  if (a <= 0.9) return v;
  const y = 0.9 + 0.1 * Math.tanh((a - 0.9) / 0.1);
  return v < 0 ? -Math.min(y, 1) : Math.min(y, 1);
}

export class OutputStage {
  /** Linear gain on the mix, before the limiter. */
  level = 1;
  limit = false;
  private gain = 1;
  private readonly release: number;

  constructor(
    sampleRate: number,
    private readonly threshold = LIMIT_THRESHOLD,
    releaseMs = 80,
  ) {
    this.release = 1 - Math.exp(-1 / ((sampleRate * releaseMs) / 1000));
  }

  /** The limiter's gain now (1: no reduction). */
  get reduction(): number {
    return this.gain;
  }

  /** Apply the level and the limiter to `frames` of the mix, in place. `r` may be `l`
   * (a mono output). */
  process(l: Float32Array, r: Float32Array, frames: number): void {
    const lv = this.level;
    const mono = l === r;
    if (!this.limit) {
      for (let f = 0; f < frames; f++) {
        const a = l[f] * lv;
        l[f] = Number.isFinite(a) ? a : 0;
        if (!mono) {
          const b = r[f] * lv;
          r[f] = Number.isFinite(b) ? b : 0;
        }
      }
      return;
    }
    const t = this.threshold;
    const rel = this.release;
    let g = this.gain;
    for (let f = 0; f < frames; f++) {
      let a = l[f] * lv;
      let b = mono ? a : r[f] * lv;
      if (!Number.isFinite(a)) a = 0;
      if (!Number.isFinite(b)) b = 0;
      const p = Math.max(Math.abs(a), Math.abs(b));
      const want = p > t ? t / p : 1;
      g = want < g ? want : g + (want - g) * rel;
      l[f] = softClip(a * g);
      if (!mono) r[f] = softClip(b * g);
    }
    this.gain = g;
  }
}
