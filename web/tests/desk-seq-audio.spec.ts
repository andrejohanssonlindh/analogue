// DK10.2 (D-182): sequencers in the desk host. A lock on a probe engine's DC lands on its
// exact sample (the host renders the engine in pieces at the events' frames); the base
// comes back at the track's next trig and on STOP; a knob turned while locked is kept;
// an LFO moves the control at the block rate; a note reaches an instrument.
import { expect, test, type Page } from "@playwright/test";

interface Spec {
  what: "lock" | "lfo" | "note";
  base: number;
  turn?: { at: number; value: number };
  stopAt?: number;
  seconds: number;
}
interface Run {
  left: number[];
  dests: { base: number; active: number };
  reports: number;
}
const render = (page: Page, spec: Spec) =>
  page.evaluate((s) => (window as unknown as { seqRender(s: Spec): Promise<Run> }).seqRender(s), spec);

// 120 BPM at 48 kHz: a sixteenth is 6000 frames.
const STEP = 6000;
const f32 = (x: number) => Math.fround(x);

test.beforeEach(async ({ page }) => {
  await page.goto("./dev/host.html");
  await expect(page.locator("#ready")).toHaveText("ready");
});

test("a lock lands on its sample and lets go at the next trig", async ({ page }) => {
  const r = await render(page, { what: "lock", base: 0.1, seconds: 0.5 });
  expect(r.left[STEP - 1]).toBe(f32(0.1));
  expect(r.left[STEP]).toBe(f32(0.5));
  expect(r.left[3 * STEP - 1]).toBe(f32(0.5));
  expect(r.left[3 * STEP]).toBe(f32(0.1));
  expect(r.left[3 * STEP + 3000]).toBe(f32(0.1));
  // Nothing left in the table once the base is back.
  expect(r.dests.active).toBe(0);
  expect(r.reports).toBeGreaterThan(0);
});

test("a knob turned while locked becomes the value the lock lets go to", async ({ page }) => {
  const r = await render(page, { what: "lock", base: 0.1, turn: { at: 0.25, value: 0.3 }, seconds: 0.5 });
  expect(r.left[STEP]).toBe(f32(0.5));
  // The turn (at 12 000, a block boundary) is heard at once.
  expect(r.left[12_200]).toBe(f32(0.3));
  expect(r.left[3 * STEP + 10]).toBe(f32(0.3));
});

test("STOP puts the base back", async ({ page }) => {
  const r = await render(page, { what: "lock", base: 0.1, stopAt: 0.2, seconds: 0.4 });
  expect(r.left[STEP + 10]).toBe(f32(0.5));
  // Stopped at 9 600: the next block has the base.
  expect(r.left[9_600 + 256]).toBe(f32(0.1));
  expect(r.left[3 * STEP + 10]).toBe(f32(0.1));
  expect(r.dests.active).toBe(0);
});

test("an LFO moves the control at the block rate", async ({ page }) => {
  const r = await render(page, { what: "lfo", base: 0, seconds: 1.2 });
  // Sine over 16 steps (4 beats), depth 0.25 of a range of 2: 0.5 · sin(2π · beat / 4),
  // taken at each block's start.
  for (const n of [10, 93, 200, 400]) {
    const beat = (n * 128) / 24000;
    expect(r.left[n * 128 + 5]).toBeCloseTo(0.5 * Math.sin((2 * Math.PI * beat) / 4), 4);
  }
});

test("a note reaches an instrument on its step", async ({ page }) => {
  const r = await render(page, { what: "note", base: 0, seconds: 0.5 });
  const peak = (a: number, b: number) => Math.max(...r.left.slice(a, b).map(Math.abs));
  expect(peak(0, 2 * STEP)).toBeLessThan(1e-3);
  expect(peak(2 * STEP, 2 * STEP + 4000)).toBeGreaterThan(0.01);
});

test("DK10.10: a knob turned while an LFO moves it is the new centre, and stays after STOP", async ({ page }) => {
  const r = await render(page, { what: "lfo", base: 0, turn: { at: 0.25, value: 0.3 }, stopAt: 0.8, seconds: 1.0 });
  for (const n of [120, 200, 280]) {
    const beat = (n * 128) / 24000;
    expect(r.left[n * 128 + 5]).toBeCloseTo(0.3 + 0.5 * Math.sin((2 * Math.PI * beat) / 4), 4);
  }
  // Stopped at 0.8 s: the knob's value, not the old base.
  expect(r.left[Math.round(0.9 * 48000)]).toBeCloseTo(0.3, 6);
  expect(r.dests.active).toBe(0);
});
