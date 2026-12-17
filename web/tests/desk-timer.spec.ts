// DK13.2: TIMER on the desk without audio: Add → Sequencers; its target list holds the items
// whose sequencer it can drive (Kettle, not Fivefold); the face's controls reach its
// program; the picked step's MICRO and PLAYS; CUSTOM's RECORD; a reload keeps it all.
import { expect, test, type Page } from "@playwright/test";

type Prog = {
  slot: number;
  on: boolean;
  own: boolean;
  pattern: number;
  length: number;
  rate: number;
  swing: boolean;
  micro: boolean;
  microSteps: number[];
  multi: boolean;
  plays: number[];
  custom: number[];
  shuffle: number;
};
type W = { desk: { slots: ({ program(): Prog } | undefined)[]; view: { set(v: object): void } } };
const T = 18;
const item = (slot: number, kind: string, x: number, y: number) => ({ slot, kind, x, y, midi: "off", theme: "desk" });
const timer = (page: Page) => page.locator('[data-module="timer"]');
const prog = (page: Page) => page.evaluate((t) => (window as unknown as W).desk.slots[t]!.program(), T);

async function open(page: Page): Promise<void> {
  await page.setViewportSize({ width: 1800, height: 1400 });
  await page.goto("./desk/");
  await page.evaluate(
    ([items]) => {
      localStorage.clear();
      localStorage.setItem("desk.v1", JSON.stringify({ v: 2, items, theme: "black" }));
    },
    [[item(0, "kettle", 0, 0), item(1, "fivefold", 900, 0), item(T, "timer", 0, 900)]] as const,
  );
  await page.reload();
  await page.evaluate(() => (window as unknown as W).desk.view.set({ x: 10, y: -650, zoom: 1 }));
}

async function knob(page: Page, name: string, ...keys: string[]): Promise<void> {
  const k = timer(page).getByRole("slider", { name });
  await k.focus();
  for (const key of keys) await k.press(key);
}

test("Add → Sequencers → Timer puts one on the desk", async ({ page }) => {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
  await page.locator("summary", { hasText: "Add" }).first().click();
  await page.getByRole("button", { name: "Add Timer" }).click();
  await expect(timer(page)).toHaveCount(1);
  await expect(timer(page).getByRole("button", { name: "Timer run" })).toHaveAttribute("aria-pressed", "true");
  await expect(timer(page).getByText("Add a Kettle to the desk")).toBeVisible();
});

test("the face reaches the program; the target list holds Kettle only; a reload keeps it all", async ({ page }) => {
  await open(page);
  const plays = timer(page).getByRole("combobox", { name: "Timer plays" });
  await expect(plays.locator("option")).toHaveText(["— none —", "Kettle 1"]);
  await plays.selectOption({ label: "Kettle 1" });
  // REVERSE, LENGTH 5, RATE ÷2, SWING, MICRO, MULTI.
  await knob(page, "Play Pattern", "Home", "ArrowUp");
  await knob(page, "Play Length", "End", "ArrowDown", "ArrowDown", "ArrowDown");
  await knob(page, "Clock Rate", "Home", "ArrowUp", "ArrowUp", "ArrowUp", "ArrowUp");
  for (const n of ["Play Swing", "Play Micro", "Play Multi"]) await timer(page).getByRole("button", { name: n }).click();
  // Step 3: micro +5, plays ×3.
  await timer(page).getByRole("button", { name: "Step 3", exact: true }).click();
  await timer(page).getByRole("slider", { name: "Step 3 micro" }).fill("5");
  await timer(page).getByRole("combobox", { name: "Step 3 plays" }).selectOption("3");
  await timer(page).getByRole("combobox", { name: "Timer clock" }).selectOption("own");
  await timer(page).getByRole("button", { name: "Timer run" }).click();
  await expect(timer(page).getByRole("button", { name: "Step 3", exact: true })).toHaveAttribute("data-marks", "+5 ×3");
  const want = { pattern: 1, length: 5, rate: 4, swing: true, micro: true, multi: true, own: true, on: false };
  await expect.poll(async () => {
    const p = await prog(page);
    return { pattern: p.pattern, length: p.length, rate: p.rate, swing: p.swing, micro: p.micro, multi: p.multi, own: p.own, on: p.on };
  }).toEqual(want);
  const p = await prog(page);
  expect(p.microSteps).toEqual([0, 0, 5, 0, 0, 0, 0, 0]);
  expect(p.plays).toEqual([1, 1, 3, 1, 1, 1, 1, 1]);
  // Without audio no engine runs: the program has no target yet (the state keeps it).
  expect(p.slot).toBe(-1);
  // A reload: the same program and face.
  await page.evaluate(() => window.dispatchEvent(new Event("pagehide")));
  await page.reload();
  await expect.poll(async () => {
    const q = await prog(page);
    return { pattern: q.pattern, length: q.length, rate: q.rate, swing: q.swing, micro: q.micro, multi: q.multi, own: q.own, on: q.on };
  }).toEqual(want);
  expect((await prog(page)).microSteps).toEqual([0, 0, 5, 0, 0, 0, 0, 0]);
  expect((await prog(page)).plays).toEqual([1, 1, 3, 1, 1, 1, 1, 1]);
  await expect(timer(page).getByRole("combobox", { name: "Timer plays" })).toHaveValue("0");
  await expect(timer(page).getByRole("combobox", { name: "Timer clock" })).toHaveValue("own");
  await expect(timer(page).getByRole("button", { name: "Timer run" })).toHaveAttribute("aria-pressed", "false");
});

test("SHUFFLE picked again gives a new order; CUSTOM records the steps pressed, up to 16", async ({ page }) => {
  await open(page);
  await knob(page, "Play Pattern", "Home", "ArrowUp", "ArrowUp", "ArrowUp", "ArrowUp");
  await expect.poll(async () => (await prog(page)).pattern).toBe(4);
  const s0 = (await prog(page)).shuffle;
  await knob(page, "Play Pattern", "ArrowUp", "ArrowDown");
  await expect.poll(async () => (await prog(page)).shuffle).toBe(s0 + 1);
  await expect(timer(page).getByRole("group", { name: "Custom steps" })).toBeHidden();
  await knob(page, "Play Pattern", "End");
  await expect(timer(page).getByRole("group", { name: "Custom steps" })).toBeVisible();
  await timer(page).getByRole("button", { name: "Record custom steps" }).click();
  for (const n of [3, 3, 8, 1]) await timer(page).getByRole("button", { name: `Step ${n}`, exact: true }).click();
  await expect.poll(async () => (await prog(page)).custom).toEqual([2, 2, 7, 0]);
  await expect(timer(page).locator(".timer-custom-steps")).toHaveText("3 3 8 1");
  for (let i = 0; i < 20; i++) await timer(page).getByRole("button", { name: "Step 2", exact: true }).click();
  await expect.poll(async () => (await prog(page)).custom.length).toBe(16);
  await expect(timer(page).getByRole("button", { name: "Record custom steps" })).toHaveAttribute("aria-pressed", "false");
  await timer(page).getByRole("button", { name: "Clear custom steps" }).click();
  await expect.poll(async () => (await prog(page)).custom).toEqual([]);
});

test("DK13.6: a new TIMER seeds from its slot; the PLAYS menu is not redrawn by a knob turn", async ({ page }) => {
  await open(page);
  expect(await page.evaluate((t) => ((window as unknown as W).desk.slots[t]!.program() as unknown as { seed: number }).seed, T)).toBe(T + 1);
  const plays = timer(page).getByRole("combobox", { name: "Timer plays" });
  const before = await plays.elementHandle();
  await knob(page, "Play Length", "ArrowDown");
  await knob(page, "Play Pattern", "ArrowUp");
  await timer(page).getByRole("button", { name: "Step 4", exact: true }).click();
  expect(await before!.evaluate((e) => e.isConnected)).toBe(true);
  // A change of target does redraw it, with the new value.
  await plays.selectOption({ label: "Kettle 1" });
  await expect(timer(page).getByRole("combobox", { name: "Timer plays" })).toHaveValue("0");
});

test("DK13.7: a scene keeps TIMER's face and per-step values", async ({ page }) => {
  await open(page);
  const scenes = page.getByRole("group", { name: "Scenes" });
  const openScenes = async () => {
    const t = page.getByRole("button", { name: /^Scene:/ });
    if ((await t.getAttribute("aria-expanded")) !== "true") await t.click();
  };
  await knob(page, "Play Pattern", "Home", "ArrowUp");
  await timer(page).getByRole("button", { name: "Step 3", exact: true }).click();
  await timer(page).getByRole("slider", { name: "Step 3 micro" }).fill("-12");
  await expect.poll(async () => (await prog(page)).microSteps[2]).toBe(-12);
  await openScenes();
  await scenes.getByRole("textbox", { name: "Scene name" }).fill("Backwards");
  await scenes.getByRole("button", { name: "Save as", exact: true }).click();
  await expect(page.locator(".desk-scene-msg")).toHaveText("Saved “Backwards”.");
  // Change it all, then load the scene.
  await knob(page, "Play Pattern", "End");
  await timer(page).getByRole("button", { name: "Clear every step's micro and plays" }).click();
  await expect.poll(async () => (await prog(page)).pattern).toBe(6);
  await openScenes();
  await scenes.getByRole("combobox", { name: "Scenes" }).selectOption({ label: "Backwards" });
  await scenes.getByRole("button", { name: "Load", exact: true }).click();
  await expect(page.locator(".desk-scene-msg")).toHaveText("Loaded “Backwards”.");
  await expect.poll(async () => (await prog(page)).pattern).toBe(1);
  expect((await prog(page)).microSteps[2]).toBe(-12);
});
