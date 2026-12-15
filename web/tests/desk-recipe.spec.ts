// DK10.3–DK10.6: RECIPE on the desk, its face without audio. Added from the Add menu; a
// track aimed at Kettle; steps on the grid; kept over a reload and in a scene; the step
// editor's fields and the track tools reach the program it compiles for the host; FILL;
// step recording; the clocked-target hint and its fix. (Audio: desk-recipe-audio.)
import { expect, test, type Page } from "@playwright/test";

type Step = { trig: number; notes: number[]; vel: number; gate: number; micro: number; cond: number; condA: number; condB: number; retrig: number; retrigFade: number; slide: boolean; locks: { lane: number; value: number }[] };
type Program = { patterns: { tracks: { slot: number; length: number; speed: number; transpose: number; mute: boolean; steps: (Step | null)[] }[]; swing: number }[]; pattern: number; chain: number[]; fill: boolean };
type Recipe = { program(): Program; saveState(): { tracks: { target: number | null }[]; patterns: ({ tracks: { steps: Record<string, unknown> }[] } | null)[] }; input: { noteOn(n: number, v: number): void; noteOff(n: number): void } };
type W = { desk: { slots: (Recipe | undefined)[]; items(): { slot: number; kind: string; clock?: string }[] } };

/** RECIPE's slot: the first sequencer slot (after 16 engines, Output and Input). */
const R = 18;
const item = (slot: number, kind: string, x: number, y: number, extra: object = {}) => ({ slot, kind, x, y, midi: "off", theme: "desk", ...extra });

async function open(page: Page, extra: object[] = []): Promise<void> {
  await page.setViewportSize({ width: 1800, height: 1200 });
  await page.goto("./desk/");
  await page.evaluate(
    ([items]) => {
      localStorage.clear();
      localStorage.setItem("desk.v1", JSON.stringify({ v: 2, items, theme: "black" }));
    },
    [[item(0, "kettle", 0, 0), item(R, "recipe", 0, 900), ...extra]] as const,
  );
  await page.reload();
  await page.evaluate(() => (window as unknown as { desk: { view: { set(v: object): void } } }).desk.view.set({ x: 10, y: -880, zoom: 1 }));
}

const recipe = (page: Page) => page.locator('[data-module="recipe"]');
const program = (page: Page) => page.evaluate(() => (window as unknown as W).desk.slots[18]!.program());
const cell = (page: Page, track: number, step: number) => recipe(page).locator(`.recipe-step[data-track="${track}"][data-step="${step}"]`);

async function aim(page: Page, track = 1): Promise<void> {
  await recipe(page).getByRole("combobox", { name: `Track ${track} plays` }).selectOption({ label: "Kettle 1" });
}

test("Add → Sequencers puts RECIPE on the desk; a track aimed at Kettle plays the steps entered", async ({ page }) => {
  await page.setViewportSize({ width: 1800, height: 1200 });
  await page.goto("./desk/");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
  await page.locator(".desk-add > summary").click();
  await expect(page.getByRole("group", { name: "Sequencers" })).toBeVisible();
  await page.getByRole("button", { name: "Add Kettle" }).click();
  await page.locator(".desk-add > summary").click();
  await page.getByRole("button", { name: "Add Recipe" }).click();
  await expect(recipe(page)).toHaveCount(1);
  await expect(recipe(page).locator(".recipe-row")).toHaveCount(8);
  // Its target menu offers the instrument and not itself.
  const menu = recipe(page).getByRole("combobox", { name: "Track 1 plays" });
  await expect(menu.locator("option")).toHaveText(["— none —", "Kettle 1"]);
  await menu.selectOption({ label: "Kettle 1" });
  for (const i of [0, 4, 8, 12]) await cell(page, 0, i).click();
  await expect(recipe(page).locator(".recipe-step.on")).toHaveCount(4);
  const p = await program(page);
  const t = p.patterns[0].tracks[0];
  expect(t.length).toBe(16);
  expect(t.steps.map((s, i) => (s ? i : -1)).filter((i) => i >= 0)).toEqual([0, 4, 8, 12]);
  expect(t.steps[0]!.notes).toEqual([60]);
  // The engine is not running yet: nothing to send notes to.
  expect(t.slot).toBe(-1);
  // A click on a step that is on turns it off.
  await cell(page, 0, 4).click();
  await expect(recipe(page).locator(".recipe-step.on")).toHaveCount(3);
});

test("RECIPE's steps and targets are kept over a reload and in a scene", async ({ page }) => {
  await open(page);
  await aim(page);
  await cell(page, 0, 2).click();
  await cell(page, 0, 3).click({ modifiers: ["Alt"] });
  await expect(cell(page, 0, 3)).toHaveClass(/lock/);
  await page.reload();
  await expect(cell(page, 0, 2)).toHaveClass(/on/);
  await expect(cell(page, 0, 3)).toHaveClass(/lock/);
  await expect(recipe(page).getByRole("combobox", { name: "Track 1 plays" })).toHaveValue("0");
  // A scene keeps it: save, change, load.
  const scenes = page.getByRole("group", { name: "Scenes" });
  const openScenes = async () => {
    const t = page.getByRole("button", { name: /^Scene:/ });
    if ((await t.getAttribute("aria-expanded")) !== "true") await t.click();
  };
  await openScenes();
  await scenes.getByRole("textbox", { name: "Scene name" }).fill("Beat");
  await scenes.getByRole("button", { name: "Save as", exact: true }).click();
  await expect(page.locator(".desk-scene-msg")).toHaveText("Saved “Beat”.");
  await cell(page, 0, 2).click();
  await cell(page, 0, 7).click();
  await expect(cell(page, 0, 2)).not.toHaveClass(/on/);
  await openScenes();
  await scenes.getByRole("combobox", { name: "Scenes" }).selectOption({ label: "Beat" });
  await scenes.getByRole("button", { name: "Load", exact: true }).click();
  await expect(page.locator(".desk-scene-msg")).toHaveText("Loaded “Beat”.");
  await expect(cell(page, 0, 2)).toHaveClass(/on/);
  await expect(cell(page, 0, 7)).not.toHaveClass(/on/);
  await expect(recipe(page).getByRole("combobox", { name: "Track 1 plays" })).toHaveValue("0");
});

test("the step editor's fields reach the program", async ({ page }) => {
  await open(page);
  await aim(page);
  await cell(page, 0, 5).click();
  const ed = recipe(page).locator(".recipe-editor");
  await expect(ed.getByRole("heading", { name: "Track 1 · step 6" })).toBeVisible();
  await ed.getByRole("textbox", { name: /Notes/ }).fill("C4 E4 G4");
  await ed.getByRole("textbox", { name: /Notes/ }).press("Enter");
  await ed.getByRole("spinbutton", { name: "Velocity" }).fill("77");
  await ed.getByRole("spinbutton", { name: "Velocity" }).press("Enter");
  await ed.getByRole("combobox", { name: "Gate (steps)" }).selectOption("2");
  await ed.getByRole("slider", { name: /Micro-timing/ }).fill("6");
  await ed.getByRole("combobox", { name: "Condition" }).selectOption("1:2");
  await ed.getByRole("combobox", { name: "Retrig hits a step" }).selectOption("3");
  await ed.getByRole("checkbox", { name: /Slide/ }).check();
  const s = (await program(page)).patterns[0].tracks[0].steps[5]!;
  expect(s.notes).toEqual([60, 64, 67]);
  expect(s.vel).toBe(77);
  expect(s.gate).toBe(2);
  expect(s.micro).toBe(6);
  expect([s.cond, s.condA, s.condB]).toEqual([2, 1, 2]);
  expect(s.retrig).toBe(3);
  expect(s.slide).toBe(true);
  await expect(cell(page, 0, 5)).toHaveAttribute("aria-label", /C4 E4 G4, velocity 77, condition 1:2, micro \+6\/24, retrig ×3, slide/);
  // The track's settings.
  await ed.getByRole("tab", { name: "Track" }).click();
  await ed.getByRole("spinbutton", { name: "Length (steps)" }).fill("12");
  await ed.getByRole("spinbutton", { name: "Length (steps)" }).press("Enter");
  await ed.getByRole("combobox", { name: "Speed" }).selectOption({ label: "2×" });
  await ed.getByRole("spinbutton", { name: /Transpose/ }).fill("-12");
  await ed.getByRole("spinbutton", { name: /Transpose/ }).press("Enter");
  await ed.getByRole("slider", { name: "Swing (pattern)" }).fill("60");
  const p = await program(page);
  const t = p.patterns[0].tracks[0];
  expect(t.length).toBe(12);
  expect(t.speed).toBe(6);
  expect(t.transpose).toBe(-12);
  expect(p.patterns[0].swing).toBe(60);
  await expect(cell(page, 0, 12)).toBeDisabled();
});

test("the track tools give the expected steps", async ({ page }) => {
  await open(page);
  await aim(page);
  const ed = recipe(page).locator(".recipe-editor");
  await ed.getByRole("tab", { name: "Track" }).click();
  const on = async () => (await program(page)).patterns[0].tracks[0].steps.map((s, i) => (s ? i : -1)).filter((i) => i >= 0);
  await ed.getByRole("spinbutton", { name: "Euclid hits" }).fill("5");
  await ed.getByRole("button", { name: /Euclidean rhythm/ }).click();
  // 5 over 16: as even as can be, starting on the first step.
  const e = await on();
  expect(e.length).toBe(5);
  expect(e[0]).toBe(0);
  for (let k = 1; k < e.length; k++) expect([3, 4]).toContain(e[k] - e[k - 1]);
  await ed.getByRole("button", { name: "Shift the track one step later" }).click();
  expect(await on()).toEqual(e.map((i) => (i + 1) % 16).sort((a, b) => a - b));
  await ed.getByRole("button", { name: "Shift the track one step earlier" }).click();
  expect(await on()).toEqual(e);
  await ed.getByRole("button", { name: "Reverse the track" }).click();
  expect(await on()).toEqual(e.map((i) => 15 - i).sort((a, b) => a - b));
  // Copy track 1, paste it on track 2.
  await ed.getByRole("button", { name: "Copy track" }).click();
  await recipe(page).getByRole("button", { name: /^Track 2/ }).click();
  await ed.getByRole("button", { name: "Paste track" }).click();
  const p = await program(page);
  expect(p.patterns[0].tracks[1].steps.map((s, i) => (s ? i : -1)).filter((i) => i >= 0)).toEqual(e.map((i) => 15 - i).sort((a, b) => a - b));
  await ed.getByRole("button", { name: /Remove every step of this track/ }).click();
  expect((await program(page)).patterns[0].tracks[1].steps.every((s) => s === null)).toBe(true);
  // Shift-click a pattern copies the chosen one there, then chooses it.
  await recipe(page).getByRole("button", { name: "Pattern 3", exact: true }).click({ modifiers: ["Shift"] });
  const q = await program(page);
  expect(q.pattern).toBe(2);
  expect(q.patterns[2].tracks[0].steps.filter(Boolean).length).toBe(5);
  // A chain.
  await recipe(page).getByRole("textbox", { name: /Chain/ }).fill("1 1 3");
  await recipe(page).getByRole("textbox", { name: /Chain/ }).press("Enter");
  expect((await program(page)).chain).toEqual([0, 0, 2]);
});

test("FILL: held while pressed, latched with a double-click", async ({ page }) => {
  await open(page);
  const fill = recipe(page).getByRole("button", { name: "Fill", exact: true });
  const box = (await fill.boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.down();
  await expect(fill).toHaveAttribute("aria-pressed", "true");
  expect((await program(page)).fill).toBe(true);
  await page.mouse.up();
  await expect(fill).toHaveAttribute("aria-pressed", "false");
  expect((await program(page)).fill).toBe(false);
  await fill.dblclick();
  await expect(fill).toHaveAttribute("aria-pressed", "true");
  await expect(fill).toHaveClass(/latched/);
  expect((await program(page)).fill).toBe(true);
});

test("step recording: notes played while stopped fill the selected step and move on; a chord goes in one step", async ({ page }) => {
  await open(page);
  await aim(page);
  await recipe(page).getByRole("button", { name: "Record" }).click();
  await page.evaluate(() => {
    const r = (window as unknown as W).desk.slots[18]!;
    r.input.noteOn(62, 90);
    r.input.noteOff(62);
    r.input.noteOn(60, 100);
    r.input.noteOn(64, 100);
    r.input.noteOff(60);
    r.input.noteOff(64);
  });
  const t = (await program(page)).patterns[0].tracks[0];
  expect(t.steps[0]!.notes).toEqual([62]);
  expect(t.steps[0]!.vel).toBe(90);
  expect(t.steps[1]!.notes).toEqual([60, 64]);
  await expect(cell(page, 0, 2)).toHaveClass(/sel/);
});

test("a target on the desk clock shows a hint; one click takes it off", async ({ page }) => {
  await page.setViewportSize({ width: 1800, height: 1200 });
  await page.goto("./desk/");
  await page.evaluate(() => {
    localStorage.clear();
    const it = (slot: number, kind: string, y: number, extra = {}) => ({ slot, kind, x: 0, y, midi: "off", theme: "desk", ...extra });
    localStorage.setItem("desk.v1", JSON.stringify({ v: 2, items: [it(0, "kettle", 0, { clock: "desk" }), it(18, "recipe", 900)], theme: "black" }));
  });
  await page.reload();
  await page.evaluate(() => (window as unknown as { desk: { view: { set(v: object): void } } }).desk.view.set({ x: 10, y: -880, zoom: 1 }));
  await aim(page);
  const warn = recipe(page).getByRole("button", { name: "Kettle 1 runs its own sequencer" });
  await expect(warn).toBeVisible();
  await warn.click();
  await expect(warn).toHaveCount(0);
  expect((await page.evaluate(() => (window as unknown as W).desk.items()))[0].clock).toBeUndefined();
});

test("DK10.13: the track defaults, retrig fade, copy/paste page, vary velocity, clear pattern", async ({ page }) => {
  await open(page);
  await aim(page);
  const ed = recipe(page).locator(".recipe-editor");
  // The track's defaults: a step entered after them takes them.
  await ed.getByRole("tab", { name: "Track" }).click();
  await ed.getByRole("textbox", { name: "Track note" }).fill("D3");
  await ed.getByRole("textbox", { name: "Track note" }).press("Enter");
  await ed.getByRole("spinbutton", { name: "Track velocity" }).fill("90");
  await ed.getByRole("spinbutton", { name: "Track velocity" }).press("Enter");
  await ed.getByRole("combobox", { name: "Track gate" }).selectOption("2");
  await cell(page, 0, 2).click();
  let s = (await program(page)).patterns[0].tracks[0].steps[2]!;
  expect(s.notes).toEqual([50]);
  expect(s.vel).toBe(90);
  expect(s.gate).toBe(2);
  // Retrig fade on a step with retrigs.
  await cell(page, 0, 2).click({ modifiers: ["Control"] });
  await ed.getByRole("combobox", { name: "Retrig hits a step" }).selectOption("3");
  await ed.getByRole("slider", { name: "Retrig velocity fade (%)" }).fill("-50");
  s = (await program(page)).patterns[0].tracks[0].steps[2]!;
  expect(s.retrig).toBe(3);
  expect(s.retrigFade).toBe(-0.5);
  // Vary velocity: every step gets its own, around the track's 90, within ±25.
  await ed.getByRole("tab", { name: "Track" }).click();
  for (const i of [6, 10, 14]) await cell(page, 0, i).click();
  await ed.getByRole("button", { name: /random velocity around/ }).click();
  const vels = (await program(page)).patterns[0].tracks[0].steps.filter(Boolean).map((x) => x!.vel);
  expect(vels.length).toBe(4);
  for (const v of vels) expect(Math.abs(v - 90)).toBeLessThanOrEqual(25);
  expect(new Set(vels).size).toBeGreaterThan(1);
  // Copy page 1, paste on page 2 (the track 32 steps long).
  await ed.getByRole("spinbutton", { name: "Length (steps)" }).fill("32");
  await ed.getByRole("spinbutton", { name: "Length (steps)" }).press("Enter");
  await ed.getByRole("button", { name: /Copy this page/ }).click();
  await recipe(page).getByRole("button", { name: "Steps 17 to 32" }).click();
  await ed.getByRole("button", { name: /Paste 16 steps/ }).click();
  const on = (await program(page)).patterns[0].tracks[0].steps.map((x, i) => (x ? i : -1)).filter((i) => i >= 0);
  expect(on).toEqual([2, 6, 10, 14, 18, 22, 26, 30]);
  // Clear pattern: every track of it.
  await recipe(page).getByRole("button", { name: /^Track 2/ }).click();
  await recipe(page).getByRole("button", { name: "Steps 1 to 16" }).click();
  await cell(page, 1, 3).click();
  await ed.getByRole("button", { name: /Empty the whole pattern/ }).click();
  const p = await program(page);
  expect(p.patterns[0].tracks.every((t) => t.steps.every((x) => x === null))).toBe(true);
});

test("DK10.13: mute and solo reach the program", async ({ page }) => {
  await open(page);
  await aim(page);
  await aim(page, 2);
  const mute = (k: number) => recipe(page).getByRole("button", { name: `Mute track ${k}` });
  const solo = (k: number) => recipe(page).getByRole("button", { name: `Solo track ${k}` });
  const mutes = async () => (await program(page)).patterns[0].tracks.slice(0, 3).map((t) => t.mute);
  expect((await mutes()).slice(0, 2)).toEqual([false, false]);
  await mute(1).click();
  await expect(mute(1)).toHaveAttribute("aria-pressed", "true");
  expect((await mutes()).slice(0, 2)).toEqual([true, false]);
  await mute(1).click();
  // Solo track 2: every other track is muted.
  await solo(2).click();
  expect((await mutes()).slice(0, 2)).toEqual([true, false]);
  await solo(1).click();
  expect((await mutes()).slice(0, 2)).toEqual([false, false]);
});
