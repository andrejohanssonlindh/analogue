// DK12.1 (D-189): MIDI out from the desk host to outside devices. A sequencer aimed at a
// device's aim id gives MIDI messages stamped with the exact frame of each step, on the
// aim's channel; locks and LFOs become CCs, an LFO's only on a change of the 7-bit value and
// at most one per 5 ms; the base (the page's knob) comes back after a lock and at STOP;
// a knob moved under a lock is held back and becomes the base. The page sends each message
// with the time its frame is heard (Web MIDI timestamps).
import { expect, test, type Page } from "@playwright/test";
import { DeviceSender, heardAt, type MidiPort } from "../src/kit/seq/devices-send";

interface Spec {
  what: "notes" | "lock" | "lfo";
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
});

test.describe("on the page", () => {
  class Port implements MidiPort {
    sent: [number[], number | undefined][] = [];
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
