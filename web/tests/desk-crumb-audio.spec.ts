// DK9.7: CRUMB's looper from its footswitches, and a user preset with its loop. The test
// pass-through's DC into CRUMB (dry, MIX 0): REC records, REC again plays; holding STOP
// erases. SAVE and a user slot keep the settings and the loop (mixed down, into the
// sample library as a capture from this item); after a reload the slot recalls both, the
// loop loaded back into the looper. Audio: Chromium (WebKit in CI).
import { expect, test, type Page } from "@playwright/test";

type Lib = import("../src/kit/samples/library").SampleLibrary;
type Mod = {
  panel: { set(id: string, v: number | boolean, notify?: boolean): void; get(id: string): number | boolean };
  synth?: { set(id: string, v: number): void; indicators: readonly number[]; getSample(k: number): Promise<{ l: Float32Array; frames: number; rate: number }> };
};
type W = { desk: { samples: Lib; view: { set(v: object): void }; slots: Mod[] } };

async function open(page: Page, keep = false) {
  await page.setViewportSize({ width: 1600, height: 1100 });
  if (!keep) {
    await page.goto("./");
    await page.evaluate(
      () =>
        new Promise<void>((res, rej) => {
          localStorage.clear();
          const it = (slot: number, kind: string, x: number) => ({ slot, kind, x, y: 0, midi: "off", theme: "desk" });
          localStorage.setItem("desk.v1", JSON.stringify({ items: [it(0, "probe", 0), it(1, "crumb", 400)], theme: "black" }));
          localStorage.setItem("desk.audio.v1", JSON.stringify([{ from: 0, to: 1, gain: 1 }]));
          const r = indexedDB.deleteDatabase("kit-samples");
          r.onsuccess = () => res();
          r.onerror = () => rej(r.error);
        }),
    );
  }
  await page.goto("./desk/");
  await page.evaluate(() => (window as unknown as W).desk.view.set({ x: -380, y: 10, zoom: 1 }));
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await expect.poll(() => page.evaluate(() => [0, 1].every((k) => !!(window as unknown as W).desk.slots[k]?.synth)), { timeout: 10_000 }).toBe(true);
  await page.evaluate(() => (window as unknown as W).desk.slots[0].synth!.set("dc", 0.25));
  return page.locator(".panel.look-pedal.pedal-face-crumb");
}

const ind = (page: Page, k: number) => page.evaluate((k) => (window as unknown as W).desk.slots[1].synth!.indicators[k] ?? -1, k);
const turn = (page: Page, id: string, v: number | boolean) => page.evaluate(([id, v]) => (window as unknown as W).desk.slots[1].panel.set(id as string, v as number, true), [id, v] as const);
const get = (page: Page, id: string) => page.evaluate((id) => Number((window as unknown as W).desk.slots[1].panel.get(id)), id);
const loop = (page: Page) =>
  page.evaluate(async () => {
    const s = await (window as unknown as W).desk.slots[1].synth!.getSample(0);
    return { frames: s.frames, flat: s.l.length > 0 && s.l.every((x) => Math.abs(x - 0.25) < 1e-6) };
  });
const library = (page: Page) => page.evaluate(async () => (await (window as unknown as W).desk.samples.list()).map((m) => ({ id: m.id, kind: m.kind, source: m.source, frames: m.frames, rate: m.rate, name: m.name })));
/** Hold a footswitch down past the hold time. */
async function hold(page: Page, b: import("@playwright/test").Locator) {
  await b.hover();
  await page.mouse.down();
  await page.waitForTimeout(700);
  await page.mouse.up();
}

test("REC / STOP from the footswitches; a user preset keeps its loop over a reload", async ({ page }) => {
  const panel = await open(page);
  const foot = panel.locator(".pedal-foot");
  await turn(page, "mix", 0);
  await turn(page, "fade_time", 0);
  await panel.getByRole("button", { name: /^Phrase looper/ }).click();
  const rec = foot.getByRole("button", { name: /^Rec/ });
  await rec.click();
  await expect.poll(() => ind(page, 4)).toBe(1);
  await page.waitForTimeout(600);
  await rec.click();
  await expect.poll(() => ind(page, 4)).toBe(2);
  const secs = await ind(page, 5);
  expect(secs).toBeGreaterThan(0.4);
  const display = panel.getByRole("group", { name: "Crumb display" });
  await expect(display).toContainText("LOOP playing");
  const got = await loop(page);
  expect(got.flat).toBe(true);
  // Stop keeps it, REC plays it again.
  await foot.getByRole("button", { name: /^Stop/ }).click();
  await expect.poll(() => ind(page, 4)).toBe(4);
  await rec.click();
  await expect.poll(() => ind(page, 4)).toBe(2);

  // Saved to Red B, with its loop.
  await panel.getByRole("button", { name: "Glide", exact: true }).click();
  await panel.getByRole("button", { name: "User presets" }).click();
  const users = panel.getByRole("group", { name: "User presets" });
  await expect(users).toBeVisible();
  await expect(panel.getByRole("status")).toHaveText(/^Red A: empty/);
  await users.getByRole("button", { name: /^Save/ }).click();
  await users.getByRole("button", { name: "User preset Red B (empty)" }).click();
  await expect(panel.getByRole("status")).toHaveText(/^saved to Red B: Glide A with its loop \(#\d+\)$/);
  await expect(users.getByRole("button", { name: "User preset Red B (Glide A, with a loop)" })).toBeVisible();
  const lib = await library(page);
  expect(lib).toHaveLength(1);
  expect(lib[0]).toMatchObject({ kind: "capture", source: "Crumb 2", frames: got.frames });
  expect(lib[0].name).toMatch(/^Crumb 2 · Red B · \d\d:\d\d:\d\d$/);

  // Erased (hold STOP), another effect; then a reload.
  await hold(page, foot.getByRole("button", { name: /^Stop/ }));
  await expect.poll(() => ind(page, 4)).toBe(0);
  await panel.getByRole("button", { name: "Haze", exact: true }).click();
  expect(await get(page, "effect")).toBe(3);
  await page.reload();
  const again = await open(page, true);
  await expect.poll(() => ind(page, 4)).toBe(0); // the first indicators, then nothing looped
  // The selector into the user presets: Red A is empty, Red B recalls Glide A and the loop.
  await again.getByRole("button", { name: "User presets" }).click();
  await again.getByRole("group", { name: "User presets" }).getByRole("button", { name: "User preset Red B (Glide A, with a loop)" }).click();
  expect(await get(page, "effect")).toBe(2);
  expect(await get(page, "looper")).toBe(1);
  await expect.poll(() => ind(page, 4)).toBe(2);
  expect(await ind(page, 5)).toBe(secs);
  expect(await loop(page)).toEqual(got);
  await expect(again.getByRole("status")).toHaveText("Red B: Glide A with its loop");
});
