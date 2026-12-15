// DK10.3, DK10.5, DK10.6: RECIPE with audio running. PLAY moves the playhead and Kettle
// sounds from a track; a lane on CRUMB's FILTER, drawn on the face, holds a lock in the host
// while the pattern runs and lets go at STOP; a knob turned with REC on becomes a lock on
// the playing step; notes played while running land on the steps playing; an LFO on a
// Kettle knob is live in the host. Chromium (WebKit in CI).
import { expect, test, type Page } from "@playwright/test";

type Program = { patterns: { tracks: { slot: number; steps: ({ notes: number[]; locks: { lane: number; value: number }[] } | null)[]; lanes: { slot: number; param: number }[] }[] }[] };
type Recipe = {
  program(): Program;
  position?: { running: boolean; steps: number[] };
  input: { noteOn(n: number, v: number): void; noteOff(n: number): void };
  saveState(): { patterns: ({ tracks: { steps: Record<string, { n?: number[]; l?: Record<string, number>; t?: number; g?: number; m?: number }>; lanes: { slot: number | null; control: string }[] }[] } | null)[] };
};
type Mod = Recipe & { synth?: { indexOf(id: string): number }; panel: { set(id: string, v: number, notify: boolean): void; get(id: string): number } };
type W = {
  desk: {
    slots: (Mod | undefined)[];
    view: { set(v: object): void };
    host(): { destsState(slot: number, param: number): Promise<{ base: number; active: number }> } | undefined;
    tempo: { toggle(): void; running: boolean };
  };
};

/** RECIPE's slot: the first sequencer slot (after 16 engines, Output and Input). */
const R = 18;
const item = (slot: number, kind: string, x: number, y: number) => ({ slot, kind, x, y, midi: "off", theme: "desk" });
const recipe = (page: Page) => page.locator('[data-module="recipe"]');
const cell = (page: Page, track: number, step: number) => recipe(page).locator(`.recipe-step[data-track="${track}"][data-step="${step}"]`);

async function open(page: Page, extra: ReturnType<typeof item>[] = [], bpm = 120): Promise<void> {
  await page.setViewportSize({ width: 1800, height: 1200 });
  await page.goto("./desk/");
  await page.evaluate(
    ([items, bpm]) => {
      localStorage.clear();
      localStorage.setItem("desk.v1", JSON.stringify({ v: 2, items, theme: "black" }));
      localStorage.setItem("desk.tempo.v1", JSON.stringify({ bpm, source: "internal" }));
    },
    [[item(0, "kettle", 0, 0), item(R, "recipe", 0, 900), ...extra], bpm] as const,
  );
  await page.reload();
  await page.evaluate(() => (window as unknown as W).desk.view.set({ x: 10, y: -880, zoom: 1 }));
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  const slots = [0, ...extra.map((e) => e.slot)];
  await expect.poll(() => page.evaluate((s) => s.every((k) => !!(window as unknown as W).desk.slots[k]?.synth), slots), { timeout: 10_000 }).toBe(true);
  await recipe(page).getByRole("combobox", { name: "Track 1 plays" }).selectOption({ label: "Kettle 1" });
}

const play = (page: Page) => page.getByRole("button", { name: "Play", exact: true }).click();
const stop = (page: Page) => page.getByRole("button", { name: "Stop", exact: true }).click();
const pos = (page: Page) => page.evaluate(() => (window as unknown as W).desk.slots[18]!.position);

test("PLAY moves the playhead and a track sounds Kettle; STOP stops it", async ({ page }) => {
  await open(page);
  for (const i of [0, 4, 8, 12]) await cell(page, 0, i).click();
  // The compiled track plays the running engine now.
  expect((await page.evaluate(() => (window as unknown as W).desk.slots[18]!.program())).patterns[0].tracks[0].slot).toBe(0);
  // A meter on the host's output.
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
  const peak = () => page.evaluate(() => (window as unknown as { peak: () => number }).peak());
  await play(page);
  const seen = new Set<number>();
  await expect.poll(async () => (seen.add((await pos(page))?.steps[0] ?? -1), seen.size), { timeout: 5000 }).toBeGreaterThan(4);
  await expect(recipe(page).locator(".recipe-step.now").first()).toBeVisible();
  let loud = 0;
  await expect.poll(async () => (loud = Math.max(loud, await peak())), { timeout: 5000 }).toBeGreaterThan(0.01);
  await stop(page);
  await expect.poll(async () => (await pos(page))?.running, { timeout: 3000 }).toBe(false);
  await expect(recipe(page).locator(".recipe-step.now")).toHaveCount(0);
});

test("a lane on CRUMB's FILTER from a Kettle track holds a lock in the host while running", async ({ page }) => {
  await open(page, [item(2, "crumb", 1300, 0)]);
  await cell(page, 0, 0).click();
  const ed = recipe(page).locator(".recipe-editor");
  await ed.getByRole("tab", { name: "Locks" }).click();
  await ed.getByRole("button", { name: "Add a lock lane" }).click();
  await ed.getByRole("combobox", { name: "Lane 1: item" }).selectOption("2");
  await ed.getByRole("combobox", { name: "Lane 1: control" }).selectOption("filter");
  // Drawn near the top of step 1's box: a high value.
  const box = (await ed.locator('.recipe-bar-cell[data-step="0"]').boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height * 0.1);
  await page.mouse.down();
  await page.mouse.up();
  const st = await page.evaluate(() => (window as unknown as W).desk.slots[18]!.saveState());
  const t = st.patterns[0]!.tracks[0];
  expect(t.lanes).toEqual([{ slot: 2, control: "filter" }]);
  expect(t.steps[0].l?.[0]).toBeGreaterThan(0.8 * 1);
  const param = await page.evaluate(() => (window as unknown as W).desk.slots[2]!.synth!.indexOf("filter"));
  const prog = await page.evaluate(() => (window as unknown as W).desk.slots[18]!.program());
  expect(prog.patterns[0].tracks[0].lanes[0]).toMatchObject({ slot: 2, param });
  const dests = () => page.evaluate((p) => (window as unknown as W).desk.host()!.destsState(2, p), param);
  const knob = await page.evaluate(() => (window as unknown as W).desk.slots[2]!.panel.get("filter"));
  await play(page);
  await expect.poll(async () => (await dests()).active, { timeout: 5000 }).toBeGreaterThan(0);
  expect((await dests()).base).toBeCloseTo(knob, 5);
  await stop(page);
  await expect.poll(async () => (await dests()).active, { timeout: 5000 }).toBe(0);
});

test("REC: a knob turned while running is a lock on the playing step; notes played land on the playing steps", async ({ page }) => {
  // Slow, so a step lasts long enough to read.
  await open(page, [], 40);
  await cell(page, 0, 0).click();
  await recipe(page).getByRole("button", { name: "Record" }).click();
  await play(page);
  await expect.poll(async () => (await pos(page))?.steps[0] ?? -1, { timeout: 5000 }).toBeGreaterThan(1);
  const at = (await pos(page))!.steps[0];
  await page.evaluate(() => (window as unknown as W).desk.slots[0]!.panel.set("vco_decay", 0.3, true));
  const st = await page.evaluate(() => (window as unknown as W).desk.slots[18]!.saveState());
  const t = st.patterns[0]!.tracks[0];
  expect(t.lanes).toEqual([{ slot: null, control: "vco_decay" }]);
  const locked = Object.entries(t.steps).filter(([, s]) => s.l?.[0] !== undefined);
  expect(locked.length).toBe(1);
  expect([at, at + 1]).toContain(Number(locked[0][0]));
  expect(locked[0][1].l![0]).toBeCloseTo(0.3, 5);
  // A note played now lands on the step playing (or the next, if it is late in its step).
  const now = (await pos(page))!.steps[0];
  await page.evaluate(() => {
    const r = (window as unknown as W).desk.slots[18]!;
    r.input.noteOn(67, 110);
    setTimeout(() => r.input.noteOff(67), 100);
  });
  const st2 = await page.evaluate(() => (window as unknown as W).desk.slots[18]!.saveState());
  const hit = Object.entries(st2.patterns[0]!.tracks[0].steps).filter(([, s]) => s.n?.[0] === 67);
  expect(hit.length).toBe(1);
  expect([now, (now + 1) % 16]).toContain(Number(hit[0][0]));
  await stop(page);
});

test("an LFO on a Kettle knob is live in the host while running", async ({ page }) => {
  await open(page);
  await cell(page, 0, 0).click();
  const ed = recipe(page).locator(".recipe-editor");
  await ed.getByRole("tab", { name: "LFOs" }).click();
  await ed.getByRole("checkbox", { name: "LFO 1 on" }).check();
  await ed.getByRole("combobox", { name: "LFO 1: control" }).selectOption("vco_decay");
  const param = await page.evaluate(() => (window as unknown as W).desk.slots[0]!.synth!.indexOf("vco_decay"));
  const prog = await page.evaluate(() => (window as unknown as W).desk.slots[18]!.program());
  expect((prog.patterns[0].tracks[0] as unknown as { lfos: { dest: { slot: number; param: number } }[] }).lfos[0].dest).toMatchObject({ slot: 0, param });
  const dests = () => page.evaluate((p) => (window as unknown as W).desk.host()!.destsState(0, p), param);
  await play(page);
  await expect.poll(async () => (await dests()).active, { timeout: 5000 }).toBeGreaterThan(0);
  await stop(page);
  await expect.poll(async () => (await dests()).active, { timeout: 5000 }).toBe(0);
});

test("DK10.14: a note recorded live keeps its timing as micro (1/24 step) and its length as the gate", async ({ page }) => {
  // 40 BPM: a sixteenth lasts 375 ms.
  await open(page, [], 40);
  await recipe(page).getByRole("button", { name: "Record" }).click();
  await play(page);
  await expect.poll(async () => (await pos(page))?.steps[0] ?? -1, { timeout: 5000 }).toBeGreaterThan(0);
  // Held for three steps (1125 ms).
  await page.evaluate(() => (window as unknown as W).desk.slots[18]!.input.noteOn(64, 100));
  await page.waitForTimeout(1125);
  await page.evaluate(() => (window as unknown as W).desk.slots[18]!.input.noteOff(64));
  const st = await page.evaluate(() => (window as unknown as W).desk.slots[18]!.saveState());
  const hit = Object.entries(st.patterns[0]!.tracks[0].steps).filter(([, s]) => s.n?.[0] === 64);
  expect(hit.length).toBe(1);
  const s = hit[0][1];
  // The gate in eighths of a step, about three steps (the page's clock reads the report).
  expect(s.g).toBeGreaterThanOrEqual(2.5);
  expect(s.g).toBeLessThanOrEqual(3.5);
  expect((s.g! * 8) % 1).toBe(0);
  // Micro: off the step by up to half a step, in 24ths (none when right on it).
  const m = s.m ?? 0;
  expect(Number.isInteger(m)).toBe(true);
  expect(Math.abs(m)).toBeLessThanOrEqual(12);
  await stop(page);
});
