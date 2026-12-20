// DK14.4 (D-202): SUPPER on the desk, without audio. It comes from the Add menu, one a
// desk; Take sets a section to the desk's sounds; stopped, ▶ on a section puts them back
// (through each item's hook); a stored program, a control set and a RECIPE pattern as
// changes; its song is kept over a reload and in a scene; the song it compiles reaches
// items by their hooks.
import { expect, test, type Page } from "@playwright/test";

const SUPPER = 30;
type Sound = { program?: string; patch?: unknown; values?: Record<string, number | boolean> };
type Hook = { sound(): Sound | undefined; programs?(): { id: string; name: string }[] };
type Mod = {
  hook: Hook;
  panel: { get(id: string): number | boolean; set(id: string, v: number, notify?: boolean): void };
  state: { sections: { name: string; changes: { kind: string; slot: number }[] }[]; entries: unknown[]; pattern?: number };
  take(i: number): void;
  program(): { sections: { beats: number; ops: { op: number; slot: number }[] }[]; entries: unknown[] };
};
type W = {
  desk: {
    slots: (Mod | undefined)[];
    view: { set(v: object): void };
    items(): { kind: string; slot: number }[];
    applyScene(s: unknown): void;
    scenes: { host: { capture(name: string): unknown } };
  };
};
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
}
const knob = (page: Page, id: string) => page.evaluate((id) => (window as unknown as W).desk.slots[0]!.panel.get(id), id);
const turn = (page: Page, id: string, v: number) => page.evaluate(([id, v]) => (window as unknown as W).desk.slots[0]!.panel.set(id as string, v as number, true), [id, v] as const);

test("Supper comes from the Add menu, one a desk, and starts with two sections in a song", async ({ page }) => {
  await open(page, [item(0, "kettle", 0, 0)]);
  await page.locator(".desk-add > summary").click();
  await page.getByRole("button", { name: "Add Supper" }).click();
  await expect(sp(page)).toBeVisible();
  expect(await page.evaluate(() => (window as unknown as W).desk.items().map((i) => i.kind))).toContain("supper");
  await expect(sp(page).getByRole("group", { name: "Sections" }).locator(".supper-sec")).toHaveCount(2);
  await expect(sp(page).getByRole("group", { name: "Song" }).locator(".supper-entry")).toHaveCount(2);
  await page.locator(".desk-add > summary").click();
  await page.getByRole("button", { name: "Add Supper" }).click();
  await expect(page.locator('[data-module="supper"]')).toHaveCount(1);
  await expect(page.locator(".desk-help, #desk-help, .help").first()).toContainText(/Supper already/);
});

test("Take sets a section to the desk's sounds; stopped, ▶ puts them back", async ({ page }) => {
  await open(page, [item(0, "kettle", 0, 0), item(SUPPER, "supper", 0, 1000)]);
  await turn(page, "vco1_freq", 0.2);
  await sp(page).getByRole("button", { name: "Take section A from the desk" }).click();
  await turn(page, "vco1_freq", 0.8);
  await sp(page).getByRole("button", { name: "Take section B from the desk" }).click();
  await expect(sp(page).getByRole("button", { name: "Edit section A" })).toHaveText("1 change");
  await sp(page).getByRole("button", { name: "Play section A" }).click();
  expect(await knob(page, "vco1_freq")).toBeCloseTo(0.2, 4);
  await sp(page).getByRole("button", { name: "Play section B" }).click();
  expect(await knob(page, "vco1_freq")).toBeCloseTo(0.8, 4);
  // The song as the host would play it: each section's Kettle sound as values by index.
  const prog = await page.evaluate((s) => (window as unknown as W).desk.slots[s]!.program(), SUPPER);
  expect(prog.sections.map((x) => x.beats)).toEqual([16, 16]);
  expect(prog.entries.length).toBe(2);
});

test("a stored program and a control set as changes; the song comes back after a reload and in a scene", async ({ page }) => {
  await open(page, [item(0, "kettle", 0, 0), item(SUPPER, "supper", 0, 1000)]);
  const s = sp(page);
  await s.getByRole("button", { name: "Edit section A" }).click();
  const ed = s.getByRole("group", { name: "Section A changes" });
  await ed.getByRole("combobox", { name: "Change what" }).selectOption("program");
  const progs = await page.evaluate(() => (window as unknown as W).desk.slots[0]!.hook.programs!());
  await ed.getByRole("combobox", { name: "Program" }).selectOption(progs[2].id);
  await ed.getByRole("button", { name: "Add the change" }).click();
  await ed.getByRole("combobox", { name: "Change what" }).selectOption("set");
  await ed.getByRole("combobox", { name: "Control" }).selectOption("vco_decay");
  await ed.getByRole("spinbutton", { name: "Value" }).fill("0.33");
  await ed.getByRole("button", { name: "Add the change" }).click();
  await expect(ed.locator(".supper-change")).toHaveCount(2);
  await expect(ed.locator(".supper-change").first()).toContainText(`program ${progs[2].name}`);
  await s.getByRole("button", { name: "Play section A" }).click();
  await expect(page.locator("#program-name-slot1")).toHaveText(progs[2].name);
  expect(await knob(page, "vco_decay")).toBeCloseTo(0.33, 4);
  // Kept over a reload (with the other items' sounds) and in a scene.
  const saved = await page.evaluate((k) => JSON.stringify((window as unknown as W).desk.slots[k]!.state), SUPPER);
  await page.evaluate(() => window.dispatchEvent(new Event("pagehide")));
  await page.reload();
  await expect(sp(page)).toBeVisible();
  expect(await page.evaluate((k) => JSON.stringify((window as unknown as W).desk.slots[k]!.state), SUPPER)).toBe(saved);
  const scene = await page.evaluate(() => (window as unknown as W).desk.scenes.host.capture("song"));
  await page.evaluate((k) => {
    const m = (window as unknown as W).desk.slots[k]!;
    m.state.sections[0].changes = [];
  }, SUPPER);
  await page.evaluate((sc) => (window as unknown as W).desk.applyScene(sc), scene);
  expect(await page.evaluate((k) => JSON.stringify((window as unknown as W).desk.slots[k]!.state), SUPPER)).toBe(saved);
});

test("a section cues a RECIPE pattern on its face; a broken song is refused", async ({ page }) => {
  await open(page, [item(0, "kettle", 0, 0), item(18, "recipe", 1900, 0), item(SUPPER, "supper", 0, 1000)]);
  const s = sp(page);
  await s.getByRole("button", { name: "Edit section B" }).click();
  const ed = s.getByRole("group", { name: "Section B changes" });
  await ed.getByRole("combobox", { name: "Change which item" }).selectOption("18");
  await ed.getByRole("combobox", { name: "Change what" }).selectOption("cue");
  await ed.getByRole("combobox", { name: "Pattern" }).selectOption("2");
  await ed.getByRole("button", { name: "Add the change" }).click();
  await s.getByRole("button", { name: "Play section B" }).click();
  await expect(page.getByRole("button", { name: "Pattern 3", exact: true })).toHaveAttribute("aria-pressed", "true");
  // A song with an entry that goes nowhere is refused: the song stays as it was.
  const before = await page.evaluate((k) => JSON.stringify((window as unknown as W).desk.slots[k]!.state), SUPPER);
  await page.evaluate((k) => {
    const m = (window as unknown as W).desk.slots[k]! as unknown as { restoreState(x: unknown): void; saveState(): { entries: { next: number }[] } };
    const bad = m.saveState();
    bad.entries[0].next = 99;
    m.restoreState(bad);
  }, SUPPER);
  expect(await page.evaluate((k) => JSON.stringify((window as unknown as W).desk.slots[k]!.state), SUPPER)).toBe(before);
});

test("DK14.9 a go-to follows its entry when entries are removed or moved", async ({ page }) => {
  await open(page, [item(0, "kettle", 0, 0), item(SUPPER, "supper", 0, 1000)]);
  const s = sp(page);
  await s.getByRole("button", { name: "Add a section" }).click();
  await s.getByRole("button", { name: "Add an entry" }).click();
  await s.getByRole("combobox", { name: "Entry 3 section" }).selectOption("2");
  await s.getByRole("combobox", { name: "Entry 1 then" }).selectOption("2");
  // B's entry goes with B: entry 1 now goes to C's entry, which is entry 2.
  await s.getByRole("button", { name: "Remove section B" }).click();
  await expect(s.getByRole("combobox", { name: "Entry 1 then" })).toHaveValue("1");
  // Moved up, C's entry is entry 1, and the go-to (now entry 2's) still points at it.
  await s.getByRole("button", { name: "Move entry 2 up" }).click();
  await expect(s.getByRole("combobox", { name: "Entry 2 then" })).toHaveValue("0");
  // Its target removed, a go-to becomes "then next".
  await s.getByRole("button", { name: "Remove entry 1" }).click();
  await expect(s.getByRole("combobox", { name: "Entry 1 then" })).toHaveValue("-1");
});
