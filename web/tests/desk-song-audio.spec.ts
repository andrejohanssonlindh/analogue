// DK14.2 (D-202): SUPPER's timed changes in the desk host, rendered offline on a probe
// engine whose output is its DC control: a set lands on its exact sample and becomes the
// base a sequencer's lock comes back to; a mute ramps down in 5 ms and back; a cue starts a
// RECIPE pattern from its first step on the beat; a section's tempo is the transport's from
// the next block, and the song's end stops it. Chromium (WebKit in CI).
import { expect, test, type Page } from "@playwright/test";

interface Run {
  left: number[];
  transport: { running: boolean; bpm: number };
  report?: { started: number; section: number; running: boolean };
}
const render = (page: Page, what: string, seconds: number) =>
  page.evaluate((s) => (window as unknown as { songRender(s: object): Promise<Run> }).songRender(s), { what, seconds });

// 120 BPM at 48 kHz: a beat is 24 000 frames.
const BEAT = 24_000;
const f32 = (x: number) => Math.fround(x);

test.beforeEach(async ({ page }) => {
  await page.goto("./dev/host.html");
  await expect(page.locator("#ready")).toHaveText("ready");
});

test("a section's value lands on the sample of its first beat", async ({ page }) => {
  const r = await render(page, "set", 1.5);
  expect(r.left[10]).toBe(f32(0.2));
  expect(r.left[BEAT - 1]).toBe(f32(0.2));
  expect(r.left[BEAT]).toBe(f32(0.5));
  expect(r.left[BEAT + 5000]).toBe(f32(0.5));
  expect(r.report?.started).toBe(2);
});

test("a value set under a lock is what the lock lets go to", async ({ page }) => {
  const r = await render(page, "lock", 0.6);
  expect(r.left[BEAT / 4 - 1]).toBe(f32(0.2));
  expect(r.left[BEAT / 4]).toBe(f32(0.9));
  // The song's 0.5 at beat 0.5 is the new base: the lock still holds.
  expect(r.left[BEAT / 2 + 10]).toBe(f32(0.9));
  expect(r.left[(3 * BEAT) / 4 - 1]).toBe(f32(0.9));
  expect(r.left[(3 * BEAT) / 4]).toBe(f32(0.5));
});

test("a mute ramps down in 5 ms on its beat and back on the next", async ({ page }) => {
  const r = await render(page, "mute", 1.6);
  expect(r.left[BEAT - 1]).toBe(f32(0.5));
  // Half way through the 240-frame ramp, then silent.
  expect(r.left[BEAT + 120]).toBeGreaterThan(0.2);
  expect(r.left[BEAT + 120]).toBeLessThan(0.3);
  expect(r.left[BEAT + 240]).toBe(0);
  expect(r.left[2 * BEAT - 1]).toBe(0);
  expect(r.left[2 * BEAT + 240]).toBe(f32(0.5));
});

test("DK14.10 a muted engine is silent through an audio cable too: the pedal it feeds hears it fade and come back", async ({ page }) => {
  const r = await render(page, "mute-cable", 1.6);
  expect(r.left[BEAT - 1]).toBeCloseTo(0.5, 5);
  expect(r.left[BEAT + 120]).toBeGreaterThan(0.2);
  expect(r.left[BEAT + 120]).toBeLessThan(0.3);
  expect(r.left[BEAT + 240]).toBe(0);
  expect(r.left[2 * BEAT - 1]).toBe(0);
  expect(r.left[2 * BEAT + 240]).toBeCloseTo(0.5, 5);
});

test("a cue starts RECIPE's pattern from its first step on the beat", async ({ page }) => {
  const r = await render(page, "cue", 1.5);
  expect(r.left[10]).toBe(f32(0.2));
  expect(r.left[2 * BEAT - 1]).toBe(f32(0.2));
  expect(r.left[2 * BEAT]).toBe(f32(0.7));
  expect(r.left[2 * BEAT + 9000]).toBe(f32(0.7));
});

test("a section's tempo is the transport's; the song's end stops it", async ({ page }) => {
  const r = await render(page, "end", 1.5);
  expect(r.left[10]).toBe(f32(0.3));
  expect(r.transport.bpm).toBe(60);
  expect(r.transport.running).toBe(false);
  expect(r.report?.running).toBe(false);
});
