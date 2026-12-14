// DK5.1: TANGLE on the desk, its own face: WEAVE beside the slot buttons, a display with
// the steps and the selected slot's pattern history, BACK / FWD / CLEAR / SAMPLES, the
// capture and clock controls, CAPTURE by BYPASS. What FXboard's control thread did is the
// face's: WEAVE's detents roll new seeds (a fixed hash, as FRAY's DICE), MODE and PITCH add
// entries, BACK / FWD / a line recall one, and the selected slot's entry is on the shared
// knobs; the engine plays each slot's hidden values. The history is kept over a reload and
// in scenes (D-168); a scene with a broken history is refused.
import { expect, test, type Page } from "@playwright/test";

type Mod = { panel: { set(id: string, v: number | boolean, notify?: boolean): void; get(id: string): number | boolean } };
type W = { desk: { view: { set(v: object): void }; slots: (Mod | undefined)[] } };

async function open(page: Page) {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate(() => {
    localStorage.clear();
    localStorage.setItem("desk.v1", JSON.stringify({ items: [{ slot: 0, kind: "tangle", x: 0, y: 0, midi: "off", theme: "desk" }], theme: "black" }));
  });
  await page.reload();
  await page.evaluate(() => (window as unknown as W).desk.view.set({ x: 10, y: 10, zoom: 1 }));
  return page.locator(".panel.look-pedal");
}

/** As web/src/pedals/fray-face.ts nextSeed. */
function nextSeed(s: number): number {
  let z = (Math.round(s) + 0x9e3779b9) >>> 0;
  z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0;
  z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0;
  z = (z ^ (z >>> 16)) & 0xffffff;
  return z === Math.round(s) ? (z + 1) & 0xffffff : z;
}

/** Turn a control as by hand (the face hears it). */
const turn = (page: Page, id: string, v: number | boolean) => page.evaluate(([id, v]) => (window as unknown as W).desk.slots[0]!.panel.set(id as string, v as number, true), [id, v] as const);
const get = (page: Page, ids: string[]) => page.evaluate((ids) => ids.map((id) => Number((window as unknown as W).desk.slots[0]!.panel.get(id))), ids);
/** The history lines without their times. */
const lines = (page: Page) => page.getByRole("list", { name: "Pattern history" }).getByRole("listitem").evaluateAll((els) => els.map((e) => e.textContent!.replace(/ \d\d:\d\d:\d\d /, " ")));

test("TANGLE's face: plate, WEAVE, slots, the display, controls and footswitches", async ({ page }) => {
  const panel = await open(page);
  await expect(panel.locator(".pedal-name")).toHaveText("Tangle");
  await expect(panel.locator(".pedal-tagline")).toHaveText("chance capture looper");
  await expect(panel.locator('[data-control="weave"]')).toHaveClass(/\bbig\b/);
  const slots = panel.getByRole("group", { name: "Slots" }).getByRole("button");
  await expect(slots).toHaveText(["Slot 1", "Slot 2", "Slot 3"]);
  await expect(slots.first()).toHaveAttribute("aria-pressed", "true");
  await expect(slots.first()).toHaveAccessibleName("Slot 1 (empty)");
  for (const h of ["Capture", "Clock", "Levels"]) await expect(panel.getByRole("heading", { name: h })).toBeVisible();
  for (const c of ["Capture Length", "Clock Div", "Clock Rate", "Levels Level 1", "Levels Level 2", "Levels Level 3", "Levels Mix"]) await expect(panel.getByRole("slider", { name: c, exact: true })).toBeVisible();
  const switches = [["Tangle Rhythm", true], ["Tangle Scale", true], ["Capture Next", false], ["Capture Listen", false], ["Clock Sync", false], ["Clock Play", true], ["Tangle Bypass", false]] as const;
  for (const [c, on] of switches) await expect(panel.getByRole("button", { name: c, exact: true })).toHaveAttribute("aria-pressed", String(on));
  // FXboard's units.
  await expect(panel.locator('[data-control="length"] .ctl-value')).toHaveText("2.00 s");
  await expect(panel.locator('[data-control="rate"] .ctl-value')).toHaveText("1.00 x");
  await expect(panel.locator('[data-control="div"] .ctl-value')).toHaveText("1/16");
  // The hidden ones: SLOT is the buttons, the per-slot values the engine's, CAPTURE and
  // CLEAR the face's own.
  for (const id of ["slot", "s1_seed", "s2_weave", "s3_mode", "capture", "clear"]) await expect(panel.locator(`[data-control="${id}"]`)).toBeHidden();
  const foot = panel.locator(".pedal-foot");
  await expect(foot.getByRole("button", { name: "Tangle Capture (into slot 1)" })).toBeVisible();
  await expect(foot.getByRole("button", { name: "Tangle Bypass" })).toBeVisible();
  await expect(foot.locator(".tangle-sub")).toHaveText("last 2.0 s");
  await turn(page, "when", true);
  await expect(foot.locator(".tangle-sub")).toHaveText("next 2.0 s");
  await turn(page, "sync", true);
  await expect(foot.locator(".tangle-sub")).toHaveText("next cycle");
  const display = panel.getByRole("group", { name: "Tangle display" });
  await expect(display.locator(".tangle-head")).toHaveText("SLOT 1   PATTERN 001/001");
  await expect(display.locator(".tangle-steps")).toHaveCount(3);
  expect(await lines(page)).toEqual(["001 — W  0 RHY SCL"]);
  for (const b of ["Back: the pattern before", "Forward: the pattern after", "Clear the selected slot", "Samples: load one into the selected slot"]) await expect(panel.getByRole("button", { name: b })).toBeVisible();
  // Nothing spills out of the face, and the WEAVE row is no taller than its controls (a
  // wrapping column once stretched it by 100 px).
  expect(await panel.evaluate((el) => [el.scrollWidth <= el.clientWidth, el.scrollHeight <= el.clientHeight])).toEqual([true, true]);
  const [row, ctls] = await panel.locator('.panel-section[data-section="loop"]').evaluate((el) => [el.getBoundingClientRect().height, el.querySelector(".panel-controls")!.getBoundingClientRect().height]);
  expect(row - ctls).toBeLessThan(12);
});

test("WEAVE's detents roll patterns into the history; MODE adds one; BACK and a line recall them", async ({ page }) => {
  const panel = await open(page);
  const head = panel.locator(".tangle-head");
  // Within detent 0: the entry's WEAVE moves, no new pattern.
  await turn(page, "weave", 0.05);
  await expect(head).toHaveText("SLOT 1   PATTERN 001/001");
  expect(await get(page, ["s1_seed", "s1_weave"])).toEqual([1, 0.05]);
  // Across a detent: a new seed from the newest one.
  const s2 = nextSeed(1);
  await turn(page, "weave", 0.5);
  await expect(head).toHaveText("SLOT 1   PATTERN 002/002");
  expect(await get(page, ["s1_seed", "s1_weave"])).toEqual([s2, 0.5]);
  await turn(page, "weave", 0.52);
  await expect(head).toHaveText("SLOT 1   PATTERN 002/002");
  // MODE: an entry with TEXTURE, the same seed.
  await turn(page, "mode", false);
  await expect(head).toHaveText("SLOT 1   PATTERN 003/003");
  expect(await get(page, ["s1_seed", "s1_weave", "s1_mode", "s1_pitch"])).toEqual([s2, 0.52, 0, 1]);
  expect(await lines(page)).toEqual(["001 — W  5 RHY SCL", "002 — W 52 RHY SCL", "003 — W 52 TEX SCL"]);
  // Another detent, then BACK twice: seed, WEAVE and MODE come back on the knobs too.
  await turn(page, "weave", 0.9);
  const s3 = nextSeed(s2);
  expect(await get(page, ["s1_seed"])).toEqual([s3]);
  await panel.getByRole("button", { name: "Back: the pattern before" }).click();
  await panel.getByRole("button", { name: "Back: the pattern before" }).click();
  await expect(head).toHaveText("SLOT 1   PATTERN 002/004");
  expect(await get(page, ["s1_seed", "s1_weave", "s1_mode", "weave", "mode"])).toEqual([s2, 0.52, 1, 0.52, 1]);
  await expect(panel.getByRole("list", { name: "Pattern history" }).getByRole("listitem").nth(1)).toHaveAttribute("aria-current", "true");
  // FWD, then a click on the first line.
  await panel.getByRole("button", { name: "Forward: the pattern after" }).click();
  expect(await get(page, ["s1_mode"])).toEqual([0]);
  await panel.getByRole("list", { name: "Pattern history" }).getByRole("listitem").first().click();
  await expect(head).toHaveText("SLOT 1   PATTERN 001/004");
  expect(await get(page, ["s1_seed", "s1_weave", "weave"])).toEqual([1, 0.05, 0.05]);
  // Turning WEAVE again from an old entry rolls on from the newest seed (no repeats).
  await turn(page, "weave", 0.3);
  await expect(head).toHaveText("SLOT 1   PATTERN 005/005");
  expect(await get(page, ["s1_seed"])).toEqual([nextSeed(s3)]);
});

test("slots keep their own patterns; the knobs show the selected slot's", async ({ page }) => {
  const panel = await open(page);
  await turn(page, "weave", 0.7);
  await panel.getByRole("button", { name: /^Slot 2/ }).click();
  await expect(panel.locator(".tangle-head")).toHaveText("SLOT 2   PATTERN 001/001");
  expect(await get(page, ["slot", "weave", "s2_seed", "s2_weave", "s1_weave"])).toEqual([1, 0, 2, 0, 0.7]);
  await expect(panel.getByRole("button", { name: /^Slot 2/ })).toHaveAttribute("aria-pressed", "true");
  await expect(panel.getByRole("button", { name: "Tangle Capture (into slot 2)" })).toBeVisible();
  await turn(page, "pitch", false);
  expect(await get(page, ["s2_pitch", "s1_pitch"])).toEqual([0, 1]);
  await panel.getByRole("button", { name: /^Slot 1/ }).click();
  expect(await get(page, ["weave", "pitch"])).toEqual([0.7, 1]);
  await expect(panel.locator(".tangle-head")).toHaveText("SLOT 1   PATTERN 002/002");
});

test("the history is kept over a reload and in scenes; a broken one is refused", async ({ page }) => {
  const panel = await open(page);
  await turn(page, "weave", 0.5);
  await turn(page, "mode", false);
  await panel.getByRole("button", { name: "Back: the pattern before" }).click();
  const want = await lines(page);
  await page.reload();
  await expect(panel.locator(".tangle-head")).toHaveText("SLOT 1   PATTERN 002/003");
  expect(await lines(page)).toEqual(want);
  expect(await get(page, ["s1_seed", "s1_weave", "s1_mode", "weave", "mode"])).toEqual([nextSeed(1), 0.5, 1, 0.5, 1]);

  // A scene keeps it; loading the scene brings it back after more turns.
  const scenes = page.getByRole("group", { name: "Scenes" });
  await page.getByRole("button", { name: /^Scene:/ }).click();
  await scenes.getByRole("textbox", { name: "Scene name" }).fill("Loops");
  await scenes.getByRole("button", { name: "Save as", exact: true }).click();
  await turn(page, "weave", 0.95);
  await expect(panel.locator(".tangle-head")).toHaveText("SLOT 1   PATTERN 004/004");
  await scenes.getByRole("combobox", { name: "Scenes" }).selectOption({ label: "Loops" });
  await scenes.getByRole("button", { name: "Load", exact: true }).click();
  await expect(page.locator(".desk-scene-msg")).toHaveText("Loaded “Loops”.");
  await expect(page.locator(".panel.look-pedal .tangle-head")).toHaveText("SLOT 1   PATTERN 002/003");
  expect(await lines(page)).toEqual(want);

  // Exported, then imported with a broken history: refused, naming it.
  const [dl] = await Promise.all([page.waitForEvent("download"), scenes.getByRole("button", { name: "Export", exact: true }).click()]);
  const file = JSON.parse(await (await dl.createReadStream()).toArray().then((b) => Buffer.concat(b).toString("utf8"))) as { states: Record<string, { face: { idx: number[] } }> };
  expect(file.states["0"].face.idx).toEqual([1, 0, 0]);
  const bad = structuredClone(file);
  bad.states["0"].face.idx = [7, 0, 0];
  await page.locator("#desk-scene-import").setInputFiles({ name: "Bad.desk.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify({ ...bad, name: "Bad" })) });
  await expect(page.locator(".desk-scene-msg")).toHaveText(/^Not a desk scene: .*slot 1's history position is out of range/);
  const other = structuredClone(file) as unknown as { states: Record<string, { face?: unknown }>; desk: { items: { slot: number; kind: string }[] } };
  other.desk.items.push({ ...other.desk.items[0], slot: 1, kind: "fray" } as never);
  other.states["1"] = { face: file.states["0"].face };
  await page.locator("#desk-scene-import").setInputFiles({ name: "Bad2.desk.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify({ ...other, name: "Bad2" })) });
  await expect(page.locator(".desk-scene-msg")).toHaveText(/^Not a desk scene: .*face state for an item without one/);
});
