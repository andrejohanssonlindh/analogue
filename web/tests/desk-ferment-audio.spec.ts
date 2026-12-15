// DK11.2: FERMENT with audio running. Playing Kettle, its notes reach the host (Kettle
// sounds, the strip fills); notes from the keys feed ARP; a RECIPE track aimed at FERMENT
// in ECHO comes back transposed; MOD moves a control in the host. Chromium (WebKit in CI).
import { expect, test, type Page } from "@playwright/test";

type Report = { running: boolean; step: number; recent: number[]; played: number; held: number };
type Mod = {
  synth?: { indexOf(id: string): number };
  position?: Report;
  input: { noteOn(n: number, v: number): void; noteOff(n: number): void };
  program(): { slot: number; mod: { slot: number; param: number } };
};
type W = {
  desk: {
    slots: (Mod | undefined)[];
    view: { set(v: object): void };
    host(): { destsState(slot: number, param: number): Promise<{ base: number; active: number; value: number }> } | undefined;
  };
};
const F = 18;
const R = 19;
const item = (slot: number, kind: string, x: number, y: number) => ({ slot, kind, x, y, midi: "off", theme: "desk" });
const ferment = (page: Page) => page.locator('[data-module="ferment"]');
const pos = (page: Page) => page.evaluate((f) => (window as unknown as W).desk.slots[f]!.position, F);

async function open(page: Page, extra: ReturnType<typeof item>[] = []): Promise<void> {
  await page.setViewportSize({ width: 1800, height: 1400 });
  await page.goto("./desk/");
  await page.evaluate(
    ([items]) => {
      localStorage.clear();
      localStorage.setItem("desk.v1", JSON.stringify({ v: 2, items, theme: "black" }));
    },
    [[item(0, "kettle", 0, 0), item(F, "ferment", 0, 900), ...extra]] as const,
  );
  await page.reload();
  await page.evaluate(() => (window as unknown as W).desk.view.set({ x: 10, y: -650, zoom: 1 }));
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await expect.poll(() => page.evaluate(() => !!(window as unknown as W).desk.slots[0]?.synth), { timeout: 10_000 }).toBe(true);
  await ferment(page).getByRole("combobox", { name: "Ferment plays" }).selectOption({ label: "Kettle 1" });
  await expect.poll(() => page.evaluate((f) => (window as unknown as W).desk.slots[f]!.program().slot, F)).toBe(0);
}
const play = (page: Page) => page.getByRole("button", { name: "Play", exact: true }).click();
const stop = (page: Page) => page.getByRole("button", { name: "Stop", exact: true }).click();

test("FERMENT (DRIFT) plays Kettle: notes reach the host and the strip fills; STOP stops it", async ({ page }) => {
  await open(page);
  await page.evaluate(() => {
    const d = (window as unknown as { desk: { ctx(): AudioContext; out(): AudioNode } }).desk;
    const a = d.ctx().createAnalyser();
    a.fftSize = 2048;
    d.out().connect(a);
    // Read every 10 ms in the page, so a short hit is not missed between polls (a loaded
    // machine polls slowly); peak() is the loudest since it was last read.
    const b = new Float32Array(2048);
    let max = 0;
    setInterval(() => {
      a.getFloatTimeDomainData(b);
      for (let i = 0; i < b.length; i++) max = Math.max(max, Math.abs(b[i]));
    }, 10);
    (window as unknown as { peak: () => number }).peak = () => {
      const m = max;
      max = 0;
      return m;
    };
  });
  await play(page);
  await expect.poll(async () => (await pos(page))?.played ?? 0, { timeout: 5000 }).toBeGreaterThan(4);
  let loud = 0;
  await expect.poll(async () => (loud = Math.max(loud, await page.evaluate(() => (window as unknown as { peak: () => number }).peak()))), { timeout: 5000 }).toBeGreaterThan(0.01);
  await expect(ferment(page).locator(".ferment-cell.on").first()).toBeVisible();
  await expect(ferment(page).locator(".ferment-cell.now")).toHaveCount(1);
  await stop(page);
  await expect.poll(async () => (await pos(page))?.running, { timeout: 3000 }).toBe(false);
  const n = (await pos(page))!.played;
  await page.waitForTimeout(400);
  expect((await pos(page))!.played).toBe(n);
});

test("ARP: notes held on the keys play as an arpeggio, in the chord's notes only", async ({ page }) => {
  await open(page);
  await ferment(page).getByRole("radio", { name: "ARP" }).click();
  await page.evaluate((f) => {
    const m = (window as unknown as W).desk.slots[f]!;
    for (const n of [60, 63, 67]) m.input.noteOn(n, 100);
  }, F);
  await expect.poll(async () => (await pos(page))?.held ?? 0, { timeout: 3000 }).toBe(3);
  await play(page);
  await expect.poll(async () => (await pos(page))?.played ?? 0, { timeout: 5000 }).toBeGreaterThan(6);
  const r = (await pos(page))!;
  const notes = r.recent.filter((x) => x >= 0);
  expect(notes.length).toBeGreaterThan(3);
  for (const x of notes) expect([60, 63, 67]).toContain(x);
  await stop(page);
});

test("a RECIPE track into FERMENT in ECHO comes back transposed", async ({ page }) => {
  await open(page, [item(R, "recipe", 0, 1700)]);
  await ferment(page).getByRole("radio", { name: "ECHO" }).click();
  // One repeat, two degrees up (C minor: C4 → E♭4), the dry note not passed on.
  const set = async (name: RegExp, key: string, times = 1) => {
    const k = ferment(page).getByRole("slider", { name });
    await k.focus();
    for (let i = 0; i < times; i++) await k.press(key);
  };
  await set(/Repeats/, "Home");
  await ferment(page).getByRole("button", { name: "Feel Thru" }).click();
  const recipe = page.locator('[data-module="recipe"]');
  await recipe.getByRole("combobox", { name: "Track 1 plays" }).selectOption({ label: "Ferment 1" });
  await recipe.locator('.recipe-step[data-track="0"][data-step="0"]').click();
  await expect.poll(() => page.evaluate((r) => (window as unknown as { desk: { slots: { program(): { patterns: { tracks: { slot: number }[] }[] } }[] } }).desk.slots[r].program().patterns[0].tracks[0].slot, R)).toBe(F);
  await play(page);
  await expect.poll(async () => (await pos(page))?.played ?? 0, { timeout: 5000 }).toBeGreaterThan(0);
  const notes = (await pos(page))!.recent.filter((x) => x >= 0);
  expect(notes).toContain(63);
  expect(notes).not.toContain(60);
  await stop(page);
});

test("MOD: each step's value moves a Kettle knob in the host while running", async ({ page }) => {
  await open(page);
  await ferment(page).getByRole("combobox", { name: "Mod: item" }).selectOption({ label: "Kettle 1" });
  await ferment(page).getByRole("combobox", { name: "Mod: control" }).selectOption("vco_decay");
  const param = await page.evaluate(() => (window as unknown as W).desk.slots[0]!.synth!.indexOf("vco_decay"));
  expect((await page.evaluate((f) => (window as unknown as W).desk.slots[f]!.program().mod, F))).toMatchObject({ slot: 0, param });
  const dests = () => page.evaluate((p) => (window as unknown as W).desk.host()!.destsState(0, p), param);
  const before = (await dests()).value;
  await play(page);
  await expect.poll(async () => (await dests()).active, { timeout: 5000 }).toBeGreaterThan(0);
  // While running the knob moves around its base, the value the knob had.
  expect((await dests()).base).toBeCloseTo(before, 6);
  await stop(page);
  await expect.poll(async () => (await dests()).active, { timeout: 5000 }).toBe(0);
  // After STOP the engine holds the knob's own value again (DK11.7).
  expect((await dests()).value).toBeCloseTo(before, 6);
});

test("DK11.6: a RECIPE chord into a FERMENT in a lower slot (ARP) plays on its own step, not a block late", async ({ page }) => {
  // FERMENT in slot 18 runs before RECIPE in 19 by slot; the host runs RECIPE first because
  // it plays FERMENT.
  await open(page, [item(R, "recipe", 0, 1700)]);
  await ferment(page).getByRole("radio", { name: "ARP" }).click();
  const density = ferment(page).getByRole("slider", { name: /Density/ });
  await density.focus();
  await density.press("End");
  await ferment(page).getByRole("button", { name: "Feel Thru" }).click();
  const recipe = page.locator('[data-module="recipe"]');
  await recipe.getByRole("combobox", { name: "Track 1 plays" }).selectOption({ label: "Ferment 1" });
  await recipe.locator('.recipe-step[data-track="0"][data-step="0"]').click();
  const notes = recipe.locator(".recipe-editor").getByRole("textbox", { name: /Notes/ });
  await notes.fill("C4 E4 G4");
  await notes.press("Enter");
  await expect.poll(() => page.evaluate((r) => (window as unknown as { desk: { slots: { program(): { patterns: { tracks: { steps: ({ notes: number[] } | null)[] }[] }[] } }[] } }).desk.slots[r].program().patterns[0].tracks[0].steps[0]?.notes.length ?? 0, R)).toBe(3);
  await play(page);
  // Once the first loop is past step 0, step 0 holds the chord's first note.
  await expect.poll(async () => ((await pos(page))?.step ?? 0) >= 2 || ((await pos(page))?.played ?? 0) > 2, { timeout: 5000 }).toBe(true);
  expect((await pos(page))!.recent[0]).toBe(60);
  await stop(page);
});
