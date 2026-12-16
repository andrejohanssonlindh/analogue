// DK12.5 (D-189): MEASURE. How long outside gear takes from a MIDI note to its sound being
// heard through the desk: send a note at a chosen time, find its onset in the host's input
// (to the frame), and take the time that frame is heard less the time the note went out.
// Five takes; the median, and the spread (the largest less the smallest).

import type { StampSource } from "../seq/devices-send";

export interface MeasureEnv {
  ctx: StampSource;
  /** The first absolute frame in from..until at which the input passes `threshold`, or −1. */
  onset(threshold: number, from: number, until: number): Promise<number>;
  /** Send on the gear's port at page time `at` (ms). */
  send(data: number[], at: number): void;
  now(): number;
  wait(ms: number): Promise<void>;
}

export interface MeasureOptions {
  /** MIDI channel 1..16 and the note to play. */
  channel: number;
  note?: number;
  takes?: number;
  /** The input level that counts as the sound (linear). */
  threshold?: number;
  /** How long to listen for each take, ms. */
  timeout?: number;
}

export type Measured = { ms: number; spread: number; takes: number[] } | { error: "no-onset" | "not-quiet" };

/** The frame heard at page time `t` (ms). */
function frameAt(t: number, ctx: StampSource): number {
  const ts = ctx.getOutputTimestamp();
  return Math.round(((ts.contextTime ?? 0) + (t - (ts.performanceTime ?? 0)) / 1000) * ctx.sampleRate);
}

export async function measureHeard(env: MeasureEnv, o: MeasureOptions): Promise<Measured> {
  const ch = (Math.max(1, Math.min(16, o.channel)) - 1) & 15;
  const note = o.note ?? 60;
  const n = o.takes ?? 5;
  const thr = o.threshold ?? 0.05;
  const timeout = o.timeout ?? 500;
  const rate = env.ctx.sampleRate;
  const takes: number[] = [];
  for (let i = 0; i < n; i++) {
    // The input quiet first (the last take's sound died away; the gear not playing).
    let quiet = false;
    for (let k = 0; k < 12 && !quiet; k++) {
      const from = frameAt(env.now(), env.ctx);
      // From the frame heard now: the window reaches past what is being rendered.
      quiet = (await env.onset(thr, from, from + Math.round(0.3 * rate))) < 0;
      if (!quiet) await env.wait(150);
    }
    if (!quiet) return { error: "not-quiet" };
    // A little ahead, so the browser sends it on time.
    const t = env.now() + 40;
    const from = frameAt(t, env.ctx);
    const heard = env.onset(thr, from, from + Math.round((timeout * rate) / 1000));
    env.send([0x90 | ch, note, 127], t);
    env.send([0x80 | ch, note, 0], t + 80);
    const f = await heard;
    if (f < 0) return { error: "no-onset" };
    // In frames from the note's own frame: one reading of the output clock (taken as the
    // note is sent), not a second one when the onset comes back, which may have drifted.
    takes.push(((f - from) / rate) * 1000);
    await env.wait(100);
  }
  const s = [...takes].sort((a, b) => a - b);
  const mid = s.length % 2 ? s[(s.length - 1) / 2] : (s[s.length / 2 - 1] + s[s.length / 2]) / 2;
  return { ms: mid, spread: s[s.length - 1] - s[0], takes };
}
