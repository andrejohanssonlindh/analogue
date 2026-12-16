// DK12.1 (D-189): MIDI out from the desk host to outside devices. A sequencer aimed at a
// device's aim id gives MIDI messages stamped with the exact frame of each step, on the
// aim's channel; locks and LFOs become CCs, an LFO's only on a change of the 7-bit value and
// at most one per 5 ms; the base (the page's knob) comes back after a lock and at STOP;
// a knob moved under a lock is held back and becomes the base. The page sends each message
// with the time its frame is heard (Web MIDI timestamps).
import { expect, test, type Page } from "@playwright/test";
import { bytesOf, DeviceSender, heardAt, type MidiPort } from "../src/kit/seq/devices-send";
import { measureHeard, type MeasureEnv } from "../src/kit/audio/measure";

interface Spec {
  what: "notes" | "lock" | "lfo" | "clock" | "programs";
  bpm?: number;
  continueAt?: number;
  turn?: { at: number; value: number };
  stopAt?: number;
  seconds: number;
}
const render = (page: Page, spec: Spec) =>
  page.evaluate((s) => (window as unknown as { deviceRender(s: Spec): Promise<number[][]> }).deviceRender(s), spec);

// 120 BPM at 48 kHz: a sixteenth is 6000 frames.
const STEP = 6000;
const ccs = (r: number[][]) => r.filter((m) => (m[2] & 0xf0) === 0xb0);

test.describe("in the host", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto("./dev/host.html");
    await expect(page.locator("#ready")).toHaveText("ready");
  });

  test("a track's notes go out on its device and channel, on their steps' frames", async ({ page }) => {
    const r = await render(page, { what: "notes", seconds: 0.9 });
    expect(r).toEqual([
      [2 * STEP, 0, 0x92, 48, 100],
      [4 * STEP, 0, 0x82, 48, 0],
      [5 * STEP, 0, 0x92, 50, 127],
      [6 * STEP, 0, 0x82, 50, 0],
    ]);
  });

  test("a lock goes out as a CC and the knob's value comes back at the next trig", async ({ page }) => {
    const r = await render(page, { what: "lock", seconds: 0.5 });
    // The knob's value first (set before the start), then the lock, then the base.
    expect(ccs(r)).toEqual([
      [0, 1, 0xb0, 74, 20],
      [STEP, 1, 0xb0, 74, 100],
      [3 * STEP, 1, 0xb0, 74, 20],
    ]);
  });

  test("a knob moved under a lock is held back, and is what the lock lets go to", async ({ page }) => {
    const r = await render(page, { what: "lock", turn: { at: 0.25, value: 50 }, seconds: 0.5 });
    expect(ccs(r)).toEqual([
      [0, 1, 0xb0, 74, 20],
      [STEP, 1, 0xb0, 74, 100],
      [3 * STEP, 1, 0xb0, 74, 50],
    ]);
  });

  test("STOP sends the knob's value back", async ({ page }) => {
    const r = await render(page, { what: "lock", stopAt: 0.2, seconds: 0.5 });
    // Stopped at 9 600 (a block boundary).
    expect(ccs(r)).toEqual([
      [0, 1, 0xb0, 74, 20],
      [STEP, 1, 0xb0, 74, 100],
      [9600, 1, 0xb0, 74, 20],
    ]);
  });

  test("an LFO's CCs follow it, only on a change and at most one per 5 ms", async ({ page }) => {
    const r = ccs(await render(page, { what: "lfo", seconds: 1.1 }));
    // Sine over 2 steps (half a beat, 12 000 frames), depth 0.25 of 0..127, around 64: about
    // two CC values a block, so the 5 ms gap (240 frames) is what spaces them.
    const want = (frame: number) => 64 + 31.75 * Math.sin((2 * Math.PI * (frame / 24000)) / 0.5);
    expect(r.length).toBeGreaterThan(150);
    let tight = 0;
    for (let i = 1; i < r.length; i++) {
      const gap = r[i][0] - r[i - 1][0];
      expect(gap).toBeGreaterThanOrEqual(240);
      if (gap < 260) tight++;
      expect(r[i][4]).not.toBe(r[i - 1][4]);
    }
    // Mostly at the gap: it is the limit, not the LFO.
    expect(tight).toBeGreaterThan(r.length / 2);
    // A value waits at most a block and a gap: within 5 of the LFO at its frame.
    for (const m of r) expect(Math.abs(m[4] - want(m[0]))).toBeLessThanOrEqual(5);
    expect(Math.max(...r.map((m) => m[4]))).toBeGreaterThanOrEqual(93);
    expect(Math.min(...r.map((m) => m[4]))).toBeLessThanOrEqual(35);
  });

  test("DK12.6: a pattern's program change goes out on its first frame, before its first note", async ({ page }) => {
    // A chain of patterns 0 and 1, a beat (24 000 frames) each.
    const r = (await render(page, { what: "programs", seconds: 1.1 })).filter((m) => (m[2] & 0xf0) !== 0x80);
    expect(r).toEqual([
      [0, 0, 0xc0, 5, 0],
      [0, 0, 0x90, 60, 100],
      [24_000, 0, 0xc0, 9, 0],
      [24_000, 0, 0x90, 62, 100],
      [48_000, 0, 0xc0, 5, 0],
      [48_000, 0, 0x90, 60, 100],
    ]);
  });

  // DK12.3: the desk's clock for outside gear (device 255), each message on its frame.
  const clock = (r: number[][]) => r.filter((m) => m[1] === 255).map((m) => [m[0], m[2], m[3]]);

  test("clock out: START, a tick every 1/24 beat on its frame, STOP; a song position and CONTINUE go on from the next sixteenth", async ({ page }) => {
    // 120 BPM: a tick is 1000 frames. Stopped at 23 040 (beat 0.96), continued at 30 720.
    const r = clock(await render(page, { what: "clock", stopAt: 0.48, continueAt: 0.64, seconds: 0.72 }));
    const ticks = (from: number, to: number) => r.filter((m) => m[1] === 0xf8 && m[0] >= from && m[0] < to).map((m) => m[0]);
    expect(r[0]).toEqual([0, 0xfa, 0]);
    expect(ticks(0, 23_040)).toEqual(Array.from({ length: 24 }, (_, k) => k * 1000));
    // STOP on its block, nothing while stopped.
    const stopAt = r.findIndex((m) => m[1] === 0xfc);
    expect(r[stopAt]).toEqual([23_040, 0xfc, 0]);
    expect(r[stopAt + 1]).toEqual([30_720, 0xf2, 4]);
    expect(r[stopAt + 2]).toEqual([30_720, 0xfb, 0]);
    // The next sixteenth is beat 1: its tick 960 frames on, then one every 1000.
    expect(ticks(23_040, 34_560)).toEqual([31_680, 32_680, 33_680]);
  });

  test("clock out at 133 BPM: one tick every 1/24 beat, each within a frame", async ({ page }) => {
    const r = clock(await render(page, { what: "clock", bpm: 133, seconds: 1 }));
    const per = (48000 * 60) / (133 * 24);
    const t = r.filter((m) => m[1] === 0xf8).map((m) => m[0]);
    expect(t.length).toBe(Math.floor((48000 - 1) / per) + 1);
    t.forEach((f, k) => expect(Math.abs(f - k * per)).toBeLessThanOrEqual(1));
  });
});

test.describe("LINE UP in the host", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto("./dev/host.html");
    await expect(page.locator("#ready")).toHaveText("ready");
  });
  type SeqRun = { left: number[] };
  const seqRender = (page: Page, spec: object) => page.evaluate((s) => (window as unknown as { seqRender(s: object): Promise<SeqRun> }).seqRender(s), spec);

  test("an engine's output comes out exactly the delay later; none, unchanged", async ({ page }) => {
    // A lock on the probe's DC at step 1 (frame 6000), base 0.1, lock 0.5.
    const f32 = (x: number) => Math.fround(x);
    const plain = await seqRender(page, { what: "lock", base: 0.1, seconds: 0.25 });
    expect(plain.left[5999]).toBe(f32(0.1));
    expect(plain.left[6000]).toBe(f32(0.5));
    // 30 ms at 48 kHz.
    const late = await seqRender(page, { what: "lock", base: 0.1, delay: 1440, seconds: 0.25 });
    // Silence until the delay has passed, then the probe as it was, 1440 frames on.
    expect(late.left[1439]).toBe(0);
    expect(late.left[1440]).toBe(f32(0.1));
    expect(late.left[7439]).toBe(f32(0.1));
    expect(late.left[7440]).toBe(f32(0.5));
    for (let f = 1440; f < 12_000; f += 97) expect(late.left[f]).toBe(plain.left[f - 1440]);
  });
});

test.describe("on the page", () => {
  class Port implements MidiPort {
    sent: [number[], number | undefined][] = [];
    shift?: number;
    send(data: number[], timestamp?: number): void {
      this.sent.push([data, timestamp]);
    }
  }
  // Context time 2 s is heard at page time 10 000 ms; the page is at 9 990 ms.
  const ctx = { sampleRate: 48000, getOutputTimestamp: () => ({ contextTime: 2, performanceTime: 10_000 }) };

  test("each message goes out with the time its frame is heard", () => {
    const s = new DeviceSender(ctx, () => 9990);
    const a = new Port();
    const b = new Port();
    s.ports[0] = a;
    s.ports[3] = b;
    const d = Float64Array.from([2.5 * 48000, 0, 0x92, 48, 100, 2.5 * 48000 + 4800, 3, 0xb0, 74, 9, 96000, 7, 0x90, 1, 1]);
    s.take(d, 3);
    expect(a.sent).toEqual([[[0x92, 48, 100], 10_500]]);
    expect(b.sent[0][0]).toEqual([0xb0, 74, 9]);
    expect(b.sent[0][1]).toBeCloseTo(10_600, 6);
  });

  test("DK12.4: a port's shift (the desk's delay less its HEARD AFTER) moves its messages", () => {
    const s = new DeviceSender(ctx, () => 9990);
    const a = new Port();
    const c = new Port();
    a.shift = 25;
    c.shift = -15;
    s.ports[0] = a;
    s.setClockPorts([c]);
    s.take(Float64Array.from([2.5 * 48000, 0, 0x90, 60, 9, 2.5 * 48000, 255, 0xf8, 0, 0, 2.0 * 48000, 255, 0xf8, 0, 0]), 3);
    expect(a.sent).toEqual([[[0x90, 60, 9], 10_525]]);
    // 15 ms early; the second is already past, so at once.
    expect(c.sent).toEqual([
      [[0xf8], 10_485],
      [[0xf8], undefined],
    ]);
  });

  test("the clock goes to every clock port, one byte a real-time message; a port left out gets STOP", () => {
    const s = new DeviceSender(ctx, () => 9990);
    const a = new Port();
    const b = new Port();
    s.setClockPorts([a, b]);
    s.take(Float64Array.from([2.5 * 48000, 255, 0xfa, 0, 0, 2.5 * 48000, 255, 0xf8, 0, 0]), 2);
    expect(a.sent).toEqual([
      [[0xfa], 10_500],
      [[0xf8], 10_500],
    ]);
    expect(b.sent).toEqual(a.sent);
    s.setClockPorts([a]);
    expect(b.sent[2]).toEqual([[0xfc], undefined]);
    expect(bytesOf(0xf2, 4, 0)).toEqual([0xf2, 4, 0]);
    expect(bytesOf(0xc3, 7, 0)).toEqual([0xc3, 7]);
  });

  test("a time already past, or no timestamp yet, goes out at once", () => {
    const a = new Port();
    const s = new DeviceSender(ctx, () => 9990);
    s.ports[0] = a;
    s.take(Float64Array.from([1.9 * 48000, 0, 0x90, 60, 1]), 1);
    const cold = new DeviceSender({ sampleRate: 48000, getOutputTimestamp: () => ({ contextTime: 0, performanceTime: 0 }) }, () => 5);
    cold.ports[0] = a;
    cold.take(Float64Array.from([480, 0, 0x80, 60, 0]), 1);
    expect(a.sent).toEqual([
      [[0x90, 60, 1], undefined],
      [[0x80, 60, 0], undefined],
    ]);
    expect(heardAt(48000, 48000, { contextTime: 0.5, performanceTime: 100 })).toBe(600);
  });
});

test.describe("MEASURE", () => {
  // Context time 2 s is heard at page time 10 000 ms; the page clock moves on as it waits.
  const stamp = { sampleRate: 48000, getOutputTimestamp: () => ({ contextTime: 2, performanceTime: 10_000 }) };
  const frameHeard = (t: number) => Math.round((2 + (t - 10_000) / 1000) * 48000);
  /** A fake desk: a note sent at `at` comes back `echo(at)` ms later (undefined: never);
   * the first `loud` quiet checks find sound. */
  function fake(echo: () => number | undefined, loud = 0): { env: MeasureEnv; sent: number[][] } {
    let now = 9000;
    let noteAt: number | undefined;
    let louds = loud;
    const sent: number[][] = [];
    const env: MeasureEnv = {
      ctx: stamp,
      now: () => now,
      wait: async (ms) => {
        now += ms;
      },
      send: (data, at) => {
        sent.push([...data, at]);
        if ((data[0] & 0xf0) === 0x90) noteAt = at;
      },
      onset: async (_t, from, until) => {
        // Armed before the note is sent (as the host is): look once it has been.
        await Promise.resolve();
        // A quiet check comes with no note sent.
        if (noteAt === undefined) return louds-- > 0 ? from : -1;
        const e = echo();
        const f = e === undefined ? -1 : frameHeard(noteAt + e);
        noteAt = undefined;
        return f >= from && f <= until ? f : -1;
      },
    };
    return { env, sent };
  }

  test("five takes of a 37 ms echo: the median, the spread; notes on the channel asked", async () => {
    let k = 0;
    const jitter = [0, 0.5, -0.5, 1, -1];
    const { env, sent } = fake(() => 37 + jitter[k++]);
    const r = await measureHeard(env, { channel: 10 });
    if ("error" in r) throw new Error(r.error);
    expect(r.takes.length).toBe(5);
    // To the frame (1/48 ms).
    expect(Math.abs(r.ms - 37)).toBeLessThan(0.03);
    expect(Math.abs(r.spread - 2)).toBeLessThan(0.05);
    expect(sent.filter((m) => m[0] === 0x99).length).toBe(5);
    expect(sent.filter((m) => m[0] === 0x89).length).toBe(5);
  });

  test("no echo, or an input that is never quiet: an error", async () => {
    expect(await measureHeard(fake(() => undefined).env, { channel: 1 })).toEqual({ error: "no-onset" });
    expect(await measureHeard(fake(() => 37, 100).env, { channel: 1 })).toEqual({ error: "not-quiet" });
  });
});
