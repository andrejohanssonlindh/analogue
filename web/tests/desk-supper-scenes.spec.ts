// DK14.5 (D-202): SUPPER beyond one desk. A section may load a stored desk scene first:
// the desk changes with SUPPER kept (its song as it is now), then the section's other
// changes apply on the new desk. Notes (C3 = the first section) and MIDI program changes
// launch sections; a song is exported and imported as a file, a broken file refused.
import { readFileSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";

const SUPPER = 30;
type Mod = {
  panel: { get(id: string): number | boolean; set(id: string, v: number, notify?: boolean): void };
  state: unknown;
};
type W = {
  desk: {
    slots: (Mod | undefined)[];
    view: { set(v: object): void };
    items(): { kind: string; slot: number }[];
    midiIn(d: number[]): void;
    scenes: { host: { capture(name: string): unknown }; store: { put(s: unknown): Promise<void> } };
  };
};
const item = (slot: number, kind: string, x: number, y: number, midi = "off") => ({ slot, kind, x, y, midi, theme: "desk" });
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
const knob = (page: Page, slot: number, id: string) => page.evaluate(([s, id]) => (window as unknown as W).desk.slots[s as number]!.panel.get(id as string), [slot, id] as const);
const turn = (page: Page, slot: number, id: string, v: number) =>
  page.evaluate(([s, id, v]) => (window as unknown as W).desk.slots[s as number]!.panel.set(id as string, v as number, true), [slot, id, v] as const);
const kinds = (page: Page) => page.evaluate(() => (window as unknown as W).desk.items().map((i) => i.kind).sort());
const song = (page: Page) => page.evaluate((k) => JSON.stringify((window as unknown as W).desk.slots[k]!.state), SUPPER);

test("a section loads a desk scene first, SUPPER kept, then its other changes on the new desk", async ({ page }) => {
  // The scene: Kettle and Skillet, Kettle's VCO 1 at 0.7.
  await open(page, [item(0, "kettle", 0, 0), item(1, "skillet", 1900, 0)]);
  await turn(page, 0, "vco1_freq", 0.7);
  await page.evaluate(async () => {
    const d = (window as unknown as W).desk;
    await d.scenes.store.put(d.scenes.host.capture("Two"));
  });
  // The desk now: Kettle alone (VCO 1 at 0.1) and SUPPER; section B loads "Two" then sets DECAY.
  await page.evaluate(() => localStorage.setItem("desk.v1", JSON.stringify({ v: 3, theme: "black", items: [] })));
  await open(page, [item(0, "kettle", 0, 0), item(SUPPER, "supper", 0, 1000)]);
  await turn(page, 0, "vco1_freq", 0.1);
  const s = sp(page);
  await s.getByRole("button", { name: "Edit section B" }).click();
  const ed = s.getByRole("group", { name: "Section B changes" });
  await ed.getByRole("combobox", { name: "Change which item" }).selectOption("-1");
  await expect(ed.getByRole("combobox", { name: "Scene" })).toHaveValue("Two");
  await ed.getByRole("button", { name: "Add the change" }).click();
  await ed.getByRole("combobox", { name: "Change which item" }).selectOption("0");
  await ed.getByRole("combobox", { name: "Change what" }).selectOption("set");
  await ed.getByRole("combobox", { name: "Control" }).selectOption("vco_decay");
  await ed.getByRole("spinbutton", { name: "Value" }).fill("0.4");
  await ed.getByRole("button", { name: "Add the change" }).click();
  await expect(ed.locator(".supper-change").first()).toContainText("Desk scene “Two” first");
  const before = await song(page);
  await s.getByRole("button", { name: "Play section B" }).click();
  await expect.poll(() => kinds(page)).toEqual(["kettle", "skillet", "supper"]);
  expect(await knob(page, 0, "vco1_freq")).toBeCloseTo(0.7, 4);
  await expect.poll(() => knob(page, 0, "vco_decay")).toBeCloseTo(0.4, 4);
  // SUPPER kept its song (the scene had none).
  expect(await song(page)).toBe(before);
  await expect(page.locator("#program-name-slot2")).toBeVisible();
});

test("a note on SUPPER's channel launches a section (C3 the first); a program change too", async ({ page }) => {
  await open(page, [item(0, "kettle", 0, 0), item(SUPPER, "supper", 0, 1000, "all")]);
  const s = sp(page);
  await turn(page, 0, "vco1_freq", 0.25);
  await s.getByRole("button", { name: "Take section A from the desk" }).click();
  await turn(page, 0, "vco1_freq", 0.75);
  await s.getByRole("button", { name: "Take section B from the desk" }).click();
  await page.evaluate(() => (window as unknown as W).desk.midiIn([0x90, 48, 100]));
  expect(await knob(page, 0, "vco1_freq")).toBeCloseTo(0.25, 4);
  await page.evaluate(() => (window as unknown as W).desk.midiIn([0xc0, 1]));
  expect(await knob(page, 0, "vco1_freq")).toBeCloseTo(0.75, 4);
  // A note past the sections does nothing.
  await page.evaluate(() => (window as unknown as W).desk.midiIn([0x90, 60, 100]));
  expect(await knob(page, 0, "vco1_freq")).toBeCloseTo(0.75, 4);
});

test("a song is exported and imported as a file; a broken file is refused", async ({ page }, info) => {
  await open(page, [item(0, "kettle", 0, 0), item(SUPPER, "supper", 0, 1000)]);
  const s = sp(page);
  await s.getByRole("button", { name: "Take section A from the desk" }).click();
  const before = await song(page);
  const [dl] = await Promise.all([page.waitForEvent("download"), s.getByRole("button", { name: "Export the song" }).click()]);
  expect(dl.suggestedFilename()).toBe("song.supper.json");
  const path = info.outputPath("song.json");
  await dl.saveAs(path);
  const file = JSON.parse(readFileSync(path, "utf8")) as { format: string; version: number; song: { sections: { name: string }[] } };
  expect(file.format).toBe("analogue-supper-song");
  expect(JSON.stringify(file.song)).toBe(before);
  // Another song in: three sections.
  file.song.sections.push({ ...file.song.sections[0], name: "C" });
  await s.getByLabel("Song file").setInputFiles({ name: "song.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(file)) });
  await expect(s.locator(".supper-sec")).toHaveCount(3);
  await expect(s.locator(".supper-status")).toHaveText("Imported the song.");
  const three = await song(page);
  await s.getByLabel("Song file").setInputFiles({ name: "x.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify({ ...file, song: { ...file.song, beatsPerBar: 99 } })) });
  await expect(s.locator(".supper-status")).toHaveText(/A broken song: beats a bar/);
  // The host moves 32 knobs a section at most: a 33rd ramp is refused, not dropped.
  const ramp = { slot: 0, kind: "ramp", control: "vco_decay", value: 0, to: 1, bars: 0, curve: 0 };
  const many = { ...file, song: { ...file.song, sections: [{ ...file.song.sections[0], changes: Array(33).fill(ramp) }] } };
  await s.getByLabel("Song file").setInputFiles({ name: "x.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(many)) });
  await expect(s.locator(".supper-status")).toHaveText("A broken song: more than 32 ramps in a section.");
  await s.getByLabel("Song file").setInputFiles({ name: "x.json", mimeType: "application/json", buffer: Buffer.from("{}") });
  await expect(s.locator(".supper-status")).toHaveText("Not a song file.");
  expect(await song(page)).toBe(three);
});
