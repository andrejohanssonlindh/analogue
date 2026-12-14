// DK5.1: TANGLE's samples. The test pass-through's DC into TANGLE: CAPTURE freezes the
// last LENGTH (2 s) into the selected slot, and the face keeps it in the sample library
// (kind "capture", from this item) and in the slot's history; CLEAR empties the slot, and
// recalling the entry puts the sample back; SAMPLES loads a library sample (a 44.1 kHz WAV,
// resampled to the engine's rate) into a slot; after a reload each slot's sample comes back
// from the library. Audio: Chromium (WebKit in CI).
import { expect, test, type Page } from "@playwright/test";

type Lib = import("../src/kit/samples/library").SampleLibrary;
type W = {
  desk: {
    samples: Lib;
    ctx(): AudioContext | undefined;
    slots: { synth?: { set(id: string, v: number): void; indicators: readonly number[]; getSample(k: number): Promise<{ l: Float32Array; frames: number; rate: number }> } }[];
  };
};

async function open(page: Page, keep = false) {
  await page.setViewportSize({ width: 1600, height: 1000 });
  if (!keep) {
    await page.goto("./");
    await page.evaluate(
      () =>
        new Promise<void>((res, rej) => {
          localStorage.clear();
          const it = (slot: number, kind: string, x: number) => ({ slot, kind, x, y: 0, midi: "off", theme: "desk" });
          localStorage.setItem("desk.v1", JSON.stringify({ items: [it(0, "probe", 0), it(1, "tangle", 500)], theme: "black" }));
          localStorage.setItem("desk.audio.v1", JSON.stringify([{ from: 0, to: 1, gain: 1 }]));
          const r = indexedDB.deleteDatabase("kit-samples");
          r.onsuccess = () => res();
          r.onerror = () => rej(r.error);
        }),
    );
  }
  await page.goto("./desk/");
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await expect.poll(() => page.evaluate(() => [0, 1].every((k) => !!(window as unknown as W).desk.slots[k]?.synth)), { timeout: 10_000 }).toBe(true);
  await page.evaluate(() => (window as unknown as W).desk.slots[0].synth!.set("dc", 0.25));
  return page.locator(".panel.look-pedal").filter({ hasText: "chance capture looper" });
}

const ind = (page: Page, k: number) => page.evaluate((k) => (window as unknown as W).desk.slots[1].synth!.indicators[k] ?? -1, k);
const rate = (page: Page) => page.evaluate(() => (window as unknown as W).desk.ctx()!.sampleRate);
/** Slot k's sample in the engine: frames, and whether it is all `v`. */
const slotSample = (page: Page, k: number, v: number) =>
  page.evaluate(
    async ([k, v]) => {
      const s = await (window as unknown as W).desk.slots[1].synth!.getSample(k);
      return { frames: s.frames, flat: s.l.length > 0 && s.l.every((x) => Math.abs(x - v) < 1e-6) };
    },
    [k, v],
  );
const library = (page: Page) =>
  page.evaluate(async () => (await (window as unknown as W).desk.samples.list()).map((m) => ({ id: m.id, kind: m.kind, source: m.source, frames: m.frames, rate: m.rate, name: m.name })));

test("CAPTURE keeps the slot's capture in the library and its history; CLEAR and recall", async ({ page }) => {
  const panel = await open(page);
  const sr = await rate(page);
  await page.waitForTimeout(2300); // more than LENGTH of DC in TANGLE's ring
  await panel.getByRole("button", { name: "Tangle Capture (into slot 1)" }).click();
  await expect.poll(() => ind(page, 8)).toBe(1);
  expect(await ind(page, 11)).toBe(2 * sr);
  await expect.poll(() => library(page)).toHaveLength(1);
  const [m] = await library(page);
  expect(m).toMatchObject({ kind: "capture", source: "Tangle 2", frames: 2 * sr, rate: sr });
  expect(m.name).toMatch(/^Tangle 2 · slot 1 · \d\d:\d\d:\d\d$/);
  expect(await slotSample(page, 0, 0.25)).toEqual({ frames: 2 * sr, flat: true });
  // The history: a new entry with the sample.
  await expect(panel.locator(".tangle-head")).toHaveText("SLOT 1   PATTERN 002/002");
  await expect(panel.getByRole("list", { name: "Pattern history" }).getByRole("listitem").nth(1)).toContainText(`#${m.id} W  0 RHY SCL`);
  await expect(panel.getByRole("button", { name: "Slot 1 (playing)" })).toBeVisible();
  await expect(panel.getByRole("status")).toHaveText(/^slot 1: captured 2\.00 s · /);
  // CLEAR empties it; recalling the entry (BACK, FWD) loads the sample back.
  await panel.getByRole("button", { name: "Clear the selected slot" }).click();
  await expect.poll(() => ind(page, 11)).toBe(0);
  await expect(panel.getByRole("button", { name: "Slot 1 (empty)" })).toBeVisible();
  await panel.getByRole("button", { name: "Back: the pattern before" }).click();
  await panel.getByRole("button", { name: "Forward: the pattern after" }).click();
  await expect.poll(() => ind(page, 11)).toBe(2 * sr);
  expect(await slotSample(page, 0, 0.25)).toEqual({ frames: 2 * sr, flat: true });
  expect(await library(page)).toHaveLength(1);

  // Verifier DK5 (DK5.1a): while the slot plays (its steps and the input's peak redraw the
  // face many times a second) the history stays put: a scrolled list keeps its place and
  // a slow click on a line recalls it.
  await page.evaluate(() => {
    const p = (window as unknown as { desk: { slots: { panel: { set(id: string, v: number, n: boolean): void } }[] } }).desk.slots[1].panel;
    for (let i = 1; i <= 15; i++) p.set("weave", i / 16 + 0.01, true);
  });
  const list = panel.getByRole("list", { name: "Pattern history" });
  await expect(panel.locator(".tangle-head")).toHaveText("SLOT 1   PATTERN 017/017");
  await expect(panel.getByRole("button", { name: "Slot 1 (playing)" })).toBeVisible();
  await list.evaluate((el) => (el.scrollTop = 0));
  await page.waitForTimeout(250);
  expect(await list.evaluate((el) => el.scrollTop)).toBe(0);
  const line = list.getByRole("listitem").nth(2);
  const box = (await line.boundingBox())!;
  await page.mouse.move(box.x + 20, box.y + box.height / 2);
  await page.mouse.down();
  await page.waitForTimeout(150);
  await page.mouse.up();
  await expect(panel.locator(".tangle-head")).toHaveText("SLOT 1   PATTERN 003/017");
  await expect(list.getByRole("listitem").nth(2)).toHaveAttribute("aria-current", "true");
});

test("SAMPLES loads a library sample into a slot at the engine's rate; a reload brings the slots back", async ({ page }) => {
  const panel = await open(page);
  const sr = await rate(page);
  // A 1 s 44.1 kHz WAV of 0.5 into the library.
  await page.evaluate(async () => {
    const n = 44100;
    const b = new ArrayBuffer(44 + n * 2);
    const d = new DataView(b);
    const s = (o: number, t: string) => [...t].forEach((c, i) => d.setUint8(o + i, c.charCodeAt(0)));
    s(0, "RIFF");
    d.setUint32(4, 36 + n * 2, true);
    s(8, "WAVE");
    s(12, "fmt ");
    d.setUint32(16, 16, true);
    d.setUint16(20, 1, true);
    d.setUint16(22, 1, true);
    d.setUint32(24, 44100, true);
    d.setUint32(28, 88200, true);
    d.setUint16(32, 2, true);
    d.setUint16(34, 16, true);
    s(36, "data");
    d.setUint32(40, n * 2, true);
    for (let i = 0; i < n; i++) d.setInt16(44 + i * 2, 16384, true);
    await (window as unknown as W).desk.samples.importWav("half", b);
  });
  await panel.getByRole("button", { name: /^Slot 3/ }).click();
  await panel.getByRole("button", { name: "Samples: load one into the selected slot" }).click();
  const picker = panel.getByRole("group", { name: "Load a sample" });
  await expect(picker.locator(".tangle-picker-title")).toHaveText("Load into slot 3 (the first 4 s of longer ones)");
  await picker.getByRole("button", { name: /^half · 1\.00 s · 44\.1 kHz/ }).click();
  await expect.poll(() => ind(page, 13)).toBe(Math.floor(sr)); // 1 s at the engine's rate
  expect(await slotSample(page, 2, 0.5)).toEqual({ frames: sr, flat: true });
  await expect(panel.locator(".tangle-head")).toHaveText("SLOT 3   PATTERN 002/002");
  await expect(panel.getByRole("button", { name: "Slot 3 (playing)" })).toBeVisible();
  expect(await ind(page, 10)).toBe(0); // a load is not a capture: nothing new in the library
  expect(await library(page)).toHaveLength(1);
  // A capture into slot 1 as well, then a reload: both come back from the library.
  await page.waitForTimeout(2300);
  await panel.getByRole("button", { name: /^Slot 1/ }).click();
  await panel.getByRole("button", { name: "Tangle Capture (into slot 1)" }).click();
  await expect.poll(() => library(page)).toHaveLength(2);
  await page.evaluate(() => document.dispatchEvent(new Event("visibilitychange")));
  await page.reload();
  const again = await open(page, true);
  await expect.poll(() => ind(page, 13), { timeout: 10_000 }).toBe(sr);
  await expect.poll(() => ind(page, 11)).toBe(2 * sr);
  expect(await slotSample(page, 2, 0.5)).toEqual({ frames: sr, flat: true });
  expect(await slotSample(page, 0, 0.25)).toEqual({ frames: 2 * sr, flat: true });
  await expect(again.getByRole("button", { name: "Slot 1 (playing)" })).toBeVisible();
  expect(await library(page)).toHaveLength(2);
});
