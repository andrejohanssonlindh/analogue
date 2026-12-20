// DK14.4 (D-202): SUPPER with audio running. A two-section song changes Kettle's sound in
// the engine when the second section starts and the panel shows it; at the song's end the
// desk stops. A section mutes an item (its mark on the desk), cues a RECIPE pattern (its
// face follows) and sets the tempo (the bar shows it); removing SUPPER ends its mutes.
// Chromium (WebKit in CI).
import { expect, test, type Page } from "@playwright/test";

const SUPPER = 30;
type Mod = {
  synth?: { debug(): Promise<{ values: Record<string, number> }> };
  panel: { get(id: string): number | boolean; set(id: string, v: number, notify?: boolean): void };
  position?: { section: number; running: boolean; started: number };
};
type W = { desk: { slots: (Mod | undefined)[]; view: { set(v: object): void }; remove(slot: number): void } };
const item = (slot: number, kind: string, x: number, y: number) => ({ slot, kind, x, y, midi: "off", theme: "desk" });
const sp = (page: Page) => page.locator('[data-module="supper"]');

async function open(page: Page, items: ReturnType<typeof item>[]): Promise<void> {
  await page.setViewportSize({ width: 1800, height: 1400 });
  await page.goto("./desk/");
  await page.evaluate((items) => {
    localStorage.clear();
    localStorage.setItem("desk.v1", JSON.stringify({ v: 3, items, theme: "black" }));
  }, items);
  await page.reload();
  await page.evaluate(() => (window as unknown as W).desk.view.set({ x: 10, y: -600, zoom: 0.8 }));
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await expect.poll(() => page.evaluate(() => !!(window as unknown as W).desk.slots[0]?.synth), { timeout: 15_000 }).toBe(true);
}
const turn = (page: Page, id: string, v: number) => page.evaluate(([id, v]) => (window as unknown as W).desk.slots[0]!.panel.set(id as string, v as number, true), [id, v] as const);
const engine = (page: Page, id: string) => page.evaluate(async (id) => (await (window as unknown as W).desk.slots[0]!.synth!.debug()).values[id], id);
const pos = (page: Page) => page.evaluate((k) => (window as unknown as W).desk.slots[k]!.position ?? null, SUPPER);

test("a two-section song changes Kettle's sound on the second section; the song's end stops the desk", async ({ page }) => {
  await open(page, [item(0, "kettle", 0, 0), item(SUPPER, "supper", 0, 1000)]);
  const s = sp(page);
  await turn(page, "vco1_freq", 0.2);
  await s.getByRole("button", { name: "Take section A from the desk" }).click();
  await turn(page, "vco1_freq", 0.8);
  await s.getByRole("button", { name: "Take section B from the desk" }).click();
  for (const n of ["A", "B"]) {
    await s.getByRole("spinbutton", { name: `Section ${n} bars` }).fill("1");
    await s.getByRole("spinbutton", { name: `Section ${n} bars` }).press("Enter");
  }
  await turn(page, "vco1_freq", 0.5);
  await expect.poll(() => engine(page, "vco1_freq")).toBeCloseTo(0.5, 4);
  await page.getByRole("button", { name: "Play", exact: true }).click();
  // Section A at once (beat 0), B after one bar (2 s at 120 BPM).
  await expect.poll(() => engine(page, "vco1_freq"), { timeout: 2000 }).toBeCloseTo(0.2, 4);
  await expect.poll(() => engine(page, "vco1_freq"), { timeout: 4000 }).toBeCloseTo(0.8, 4);
  // The page shows what the host applied.
  await expect.poll(() => page.evaluate(() => (window as unknown as W).desk.slots[0]!.panel.get("vco1_freq"))).toBeCloseTo(0.8, 4);
  expect((await pos(page))?.section).toBe(1);
  await expect(s.locator(".supper-sec.playing")).toHaveAttribute("data-index", "1");
  // No LOOP: the song ends after B and the desk stops.
  await expect(page.locator(".desk-tempo-play")).toHaveAttribute("aria-pressed", "false", { timeout: 5000 });
});

test("a section mutes an item, cues RECIPE's pattern and sets the tempo; removing SUPPER ends its mutes", async ({ page }) => {
  await open(page, [item(0, "kettle", 0, 0), item(18, "recipe", 1900, 0), item(SUPPER, "supper", 0, 1000)]);
  const s = sp(page);
  await s.getByRole("spinbutton", { name: "Section A bars" }).fill("1");
  await s.getByRole("spinbutton", { name: "Section A bars" }).press("Enter");
  await s.getByRole("button", { name: "Edit section B" }).click();
  const ed = s.getByRole("group", { name: "Section B changes" });
  await ed.getByRole("combobox", { name: "Change what" }).selectOption("mute");
  await ed.getByRole("button", { name: "Add the change" }).click();
  await ed.getByRole("combobox", { name: "Change which item" }).selectOption("18");
  await ed.getByRole("combobox", { name: "Change what" }).selectOption("cue");
  await ed.getByRole("combobox", { name: "Pattern" }).selectOption("2");
  await ed.getByRole("button", { name: "Add the change" }).click();
  await s.getByRole("spinbutton", { name: "Section B tempo", exact: true }).fill("90");
  await s.getByRole("spinbutton", { name: "Section B tempo", exact: true }).press("Enter");
  const cell = page.locator('.desk-item[data-slot="0"]');
  await expect(cell).not.toHaveAttribute("data-muted", "true");
  await page.getByRole("button", { name: "Play", exact: true }).click();
  await expect(cell).toHaveAttribute("data-muted", "true", { timeout: 5000 });
  await expect(page.getByRole("button", { name: "Pattern 3", exact: true })).toHaveAttribute("aria-pressed", "true");
  await expect(page.getByRole("spinbutton", { name: "Tempo (BPM)" })).toHaveValue("90");
  await page.locator(".desk-tempo-play").click();
  await page.evaluate((k) => (window as unknown as W).desk.remove(k), SUPPER);
  await expect(cell).toHaveAttribute("data-muted", "false");
});

test("playing, a section's scene loads once: the desk stops, changes and plays the section on", async ({ page }) => {
  await open(page, [item(0, "kettle", 0, 0), item(1, "skillet", 1900, 0)]);
  await page.evaluate(async () => {
    const d = (window as unknown as { desk: { scenes: { host: { capture(n: string): unknown }; store: { put(s: unknown): Promise<void> } } } }).desk;
    await d.scenes.store.put(d.scenes.host.capture("Two"));
  });
  await open(page, [item(0, "kettle", 0, 0), item(SUPPER, "supper", 0, 1000)]);
  const s = sp(page);
  await s.getByRole("spinbutton", { name: "Section A bars" }).fill("1");
  await s.getByRole("spinbutton", { name: "Section A bars" }).press("Enter");
  await s.getByRole("button", { name: "LOOP" }).click();
  await s.getByRole("button", { name: "Edit section B" }).click();
  const ed = s.getByRole("group", { name: "Section B changes" });
  await ed.getByRole("combobox", { name: "Change which item" }).selectOption("-1");
  await expect(ed.getByRole("combobox", { name: "Scene" })).toHaveValue("Two");
  await ed.getByRole("button", { name: "Add the change" }).click();
  const kinds = () => page.evaluate(() => (window as unknown as { desk: { items(): { kind: string }[] } }).desk.items().map((i) => i.kind).sort());
  await page.getByRole("button", { name: "Play", exact: true }).click();
  await expect.poll(kinds, { timeout: 8000 }).toEqual(["kettle", "skillet", "supper"]);
  // Playing again, in section B (once: no second load).
  await expect(page.locator(".desk-tempo-play")).toHaveAttribute("aria-pressed", "true", { timeout: 8000 });
  await expect.poll(async () => (await pos(page))?.section, { timeout: 5000 }).toBe(1);
  const loads = await page.locator(".desk-scene-msg").textContent();
  expect(loads).toBe("Loaded “Two”.");
  await page.waitForTimeout(1000);
  expect(await kinds()).toEqual(["kettle", "skillet", "supper"]);
  await page.locator(".desk-tempo-play").click();
});

test("DK14.9 removing the playing section while the song plays: its bar ends, then the song goes on", async ({ page }) => {
  await open(page, [item(0, "kettle", 0, 0), item(SUPPER, "supper", 0, 1000)]);
  const s = sp(page);
  await s.getByRole("button", { name: "Add a section" }).click();
  await s.getByRole("button", { name: "Add an entry" }).click();
  await s.getByRole("combobox", { name: "Entry 3 section" }).selectOption("2");
  for (const n of ["A", "B", "C"]) {
    await s.getByRole("spinbutton", { name: `Section ${n} bars` }).fill("1");
    await s.getByRole("spinbutton", { name: `Section ${n} bars` }).press("Enter");
  }
  await page.locator(".desk-tempo-play").click();
  await expect.poll(async () => (await pos(page))?.section, { timeout: 5000 }).toBe(1);
  await s.getByRole("button", { name: "Remove section B" }).click();
  // C (now the second section) starts where B would have ended: a third start, and the
  // song ends after it (before the fix it fell silent and played on).
  await expect.poll(async () => (await pos(page))?.started, { timeout: 4000 }).toBe(3);
  expect((await pos(page))?.section).toBe(1);
  await expect(page.locator(".desk-tempo-play")).toHaveAttribute("aria-pressed", "false", { timeout: 4000 });
});
