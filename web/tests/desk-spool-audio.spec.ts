// DK5.2: SPOOL's notes and samples. The test pass-through's DC into SPOOL: CAPTURE holds
// the last LENGTH (2 s), and the face keeps it in the sample library (kind "capture");
// notes reach the engine from the desk's MIDI on the item's channel only (FXboard's
// channel filter), from the computer keys and from the face's strip, and are let go
// again; CLEAR empties the sound and notes then do nothing; SAMPLES loads a 44.1 kHz WAV
// (resampled to the engine's rate); after a reload the sound comes back from the library.
// Audio: Chromium (WebKit in CI).
import { expect, test, type Page } from "@playwright/test";

type Lib = import("../src/kit/samples/library").SampleLibrary;
type Synth = { set(id: string, v: number): void; indicators: readonly number[]; getSample(k: number): Promise<{ l: Float32Array; frames: number; rate: number }> };
type W = { desk: { samples: Lib; ctx(): AudioContext | undefined; midiIn(d: number[]): void; slots: { synth?: Synth }[]; view: { set(v: object): void } } };

async function open(page: Page, keep = false) {
  await page.setViewportSize({ width: 1600, height: 1000 });
  if (!keep) {
    await page.goto("./");
    await page.evaluate(
      () =>
        new Promise<void>((res, rej) => {
          localStorage.clear();
          const it = (slot: number, kind: string, x: number, midi = "off") => ({ slot, kind, x, y: 0, midi, theme: "desk" });
          localStorage.setItem("desk.v1", JSON.stringify({ items: [it(0, "probe", 0), it(1, "spool", 500, "3")], theme: "black" }));
          localStorage.setItem("desk.audio.v1", JSON.stringify([{ from: 0, to: 1, gain: 1 }]));
          const r = indexedDB.deleteDatabase("kit-samples");
          r.onsuccess = () => res();
          r.onerror = () => rej(r.error);
        }),
    );
  }
  await page.goto("./desk/");
  await page.evaluate(() => (window as unknown as W).desk.view.set({ x: 10, y: 10, zoom: 1 }));
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await expect.poll(() => page.evaluate(() => [0, 1].every((k) => !!(window as unknown as W).desk.slots[k]?.synth)), { timeout: 10_000 }).toBe(true);
  await page.evaluate(() => (window as unknown as W).desk.slots[0].synth!.set("dc", 0.25));
  return page.locator(".panel.look-pedal").filter({ hasText: "midi stretch sampler" });
}

/** SPOOL's indicators: voices, peak, seconds, last note, playhead, captures, frames. */
const ind = (page: Page, k: number) => page.evaluate((k) => (window as unknown as W).desk.slots[1].synth!.indicators[k] ?? -9, k);
const rate = (page: Page) => page.evaluate(() => (window as unknown as W).desk.ctx()!.sampleRate);
const midi = (page: Page, d: number[]) => page.evaluate((d) => (window as unknown as W).desk.midiIn(d), d);
const library = (page: Page) => page.evaluate(async () => (await (window as unknown as W).desk.samples.list()).map((m) => ({ id: m.id, kind: m.kind, source: m.source, frames: m.frames, name: m.name })));
const sound = (page: Page, v: number) =>
  page.evaluate(async (v) => {
    const s = await (window as unknown as W).desk.slots[1].synth!.getSample(0);
    return { frames: s.frames, flat: s.l.length > 0 && s.l.every((x) => Math.abs(x - v) < 1e-6) };
  }, v);

test("a capture into the library; notes on the item's channel, the computer keys and the strip; CLEAR", async ({ page }) => {
  const panel = await open(page);
  const sr = await rate(page);
  // Nothing held: a note does nothing.
  await midi(page, [0x92, 60, 100]);
  await page.waitForTimeout(100);
  expect(await ind(page, 0)).toBe(0);
  expect(await ind(page, 3)).toBe(-1);
  await midi(page, [0x82, 60, 0]);
  await page.waitForTimeout(2300); // more than LENGTH of DC in SPOOL's ring
  await panel.getByRole("button", { name: "Spool Capture" }).click();
  await expect.poll(() => ind(page, 5)).toBe(1);
  // LENGTH's default is 2 s on its 0.25 to 12 s curve (the stored knob position is 0.3 ms off).
  const n = await ind(page, 6);
  expect(Math.abs(n - 2 * sr)).toBeLessThan(sr / 100);
  await expect.poll(() => library(page)).toHaveLength(1);
  const [m] = await library(page);
  expect(m).toMatchObject({ kind: "capture", source: "Spool 2", frames: n });
  expect(m.name).toMatch(/^Spool 2 · \d\d:\d\d:\d\d$/);
  expect(await sound(page, 0.25)).toEqual({ frames: n, flat: true });
  await expect(panel.locator(".spool-head")).toHaveText(`#${m.id} ${m.name} · 2.00 s`);
  await expect(panel.getByRole("status")).toHaveText(/^captured 2\.00 s · /);

  // MIDI on channel 1 does not reach a SPOOL on channel 3; channel 3 does.
  await midi(page, [0x90, 64, 100]);
  await page.waitForTimeout(100);
  expect(await ind(page, 0)).toBe(0);
  await midi(page, [0x80, 64, 0]);
  await midi(page, [0x92, 64, 100]);
  await expect.poll(() => ind(page, 0)).toBe(1);
  expect(await ind(page, 3)).toBe(64);
  await expect(panel.locator(".spool-line")).toHaveText("1 voice · last E4");
  await midi(page, [0x82, 64, 0]);
  await expect.poll(() => ind(page, 0), { timeout: 5000 }).toBe(0); // RELEASE 0.4 s

  // The computer keys (SPOOL is the Keys item): KeyA is C3.
  await page.locator("body").click({ position: { x: 1200, y: 900 } });
  await page.keyboard.down("a");
  await expect.poll(() => ind(page, 0)).toBe(1);
  expect(await ind(page, 3)).toBe(48);
  await page.keyboard.up("a");
  await expect.poll(() => ind(page, 0), { timeout: 5000 }).toBe(0);

  // The strip, from ROOT: its fourth key is D#4.
  const key = panel.getByRole("button", { name: "Play D#4" });
  const box = (await key.boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.down();
  await expect.poll(() => ind(page, 0)).toBe(1);
  expect(await ind(page, 3)).toBe(63);
  expect(await ind(page, 4)).toBeGreaterThanOrEqual(0); // the playhead
  await page.mouse.up();
  await expect.poll(() => ind(page, 0), { timeout: 5000 }).toBe(0);

  // CLEAR: empty, and notes do nothing again.
  await panel.getByRole("button", { name: "Clear the sound" }).click();
  await expect.poll(() => ind(page, 6)).toBe(0);
  await expect(panel.locator(".spool-head")).toHaveText("EMPTY · CAPTURE or SAMPLES");
  await midi(page, [0x92, 60, 100]);
  await page.waitForTimeout(100);
  expect(await ind(page, 0)).toBe(0);
  expect(await library(page)).toHaveLength(1);
});

test("SAMPLES loads a library sample at the engine's rate; a reload brings it back", async ({ page }) => {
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
  await panel.getByRole("button", { name: "Samples: load one to play" }).click();
  const picker = panel.getByRole("group", { name: "Load a sample" });
  await expect(picker.locator(".spool-picker-title")).toHaveText("Load into Spool (the first 12 s of longer ones)");
  await picker.getByRole("button", { name: /^half · 1\.00 s · 44\.1 kHz/ }).click();
  await expect.poll(() => ind(page, 6)).toBe(sr);
  expect(await sound(page, 0.5)).toEqual({ frames: sr, flat: true });
  const [m] = await library(page);
  await expect(panel.locator(".spool-head")).toHaveText(`#${m.id} half · 1.00 s`);
  expect(await ind(page, 5)).toBe(0); // a load is not a capture: nothing new in the library
  await midi(page, [0x92, 60, 100]);
  await expect.poll(() => ind(page, 0)).toBe(1);
  await midi(page, [0x82, 60, 0]);
  // A saved state put back onto the running engine (verifier DK5): its sound replaces
  // what the engine holds, and a state with none clears it.
  await page.waitForTimeout(2300);
  await panel.getByRole("button", { name: "Spool Capture" }).click();
  await expect.poll(() => library(page)).toHaveLength(2);
  expect((await sound(page, 0.25)).flat).toBe(true);
  type R = { desk: { slots: { restoreFace(s: unknown): void }[] } };
  await page.evaluate((id) => (window as unknown as R).desk.slots[1].restoreFace({ sample: id }), m.id);
  await expect.poll(() => sound(page, 0.5)).toEqual({ frames: sr, flat: true });
  await page.evaluate(() => (window as unknown as R).desk.slots[1].restoreFace({ sample: null }));
  await expect.poll(() => ind(page, 6)).toBe(0);
  await page.evaluate((id) => (window as unknown as R).desk.slots[1].restoreFace({ sample: id }), m.id);
  await expect.poll(() => ind(page, 6)).toBe(sr);
  await page.evaluate(() => document.dispatchEvent(new Event("visibilitychange")));
  await page.reload();
  const again = await open(page, true);
  await expect.poll(() => ind(page, 6), { timeout: 10_000 }).toBe(sr);
  expect(await sound(page, 0.5)).toEqual({ frames: sr, flat: true });
  await expect(again.locator(".spool-head")).toHaveText(`#${m.id} half · 1.00 s`);
  expect(await library(page)).toHaveLength(2);
});
