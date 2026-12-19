// DK2.4: desk scenes. Named snapshots of the whole desk (items and their places, every
// item's sound: its program, knobs, patch bay cables and data; desk and audio cables,
// send levels and LEVEL), kept in IndexedDB. Save, Save as, Load, Clear desk, Delete;
// Load and Clear first keep "previous desk (auto)"; Export and Import as a file.
import { expect, test, type Page } from "@playwright/test";

type Item = { slot: number; kind: string; x: number; y: number; midi: string; theme: string };
const item = (slot: number, kind: string, x: number, y: number): Item => ({ slot, kind, x, y, midi: "off", theme: "desk" });
type Snap = { program?: string; patch?: unknown; values?: unknown };
type W = {
  desk: {
    add(kind: string): number;
    view: { set(v: object): void };
    slots: ({ programs?: { snapshot(): Snap; changed(): void }; bay?: { get(): Record<string, string>; set(c: Record<string, string>): void } } | undefined)[];
  };
};
const AUTO = "previous desk (auto)";

async function open(page: Page): Promise<void> {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate(
    ([items]) => {
      localStorage.clear();
      localStorage.setItem("desk.v1", JSON.stringify({ v: 3, items, theme: "black" }));
      localStorage.setItem("desk.cables.v1", JSON.stringify([{ from: 0, out: "out_trigger", to: 1, inp: "in_run_stop" }]));
      localStorage.setItem("desk.audio.v1", JSON.stringify([{ from: 0, to: -1, gain: 0.75 }]));
      localStorage.setItem("desk.output.v1", JSON.stringify({ level: -3 }));
    },
    [[item(0, "kettle", 0, 0), item(1, "kettle", 0, 1200), item(16, "output", 1500, 0)]] as const,
  );
  await page.reload();
  await page.evaluate(() => (window as unknown as W).desk.view.set({ x: 10, y: 10, zoom: 0.4 }));
}

/** Everything a scene keeps, read from the page and storage. */
const state = (page: Page) =>
  page.evaluate(() => {
    const w = window as unknown as W;
    const ls = (k: string) => JSON.parse(localStorage.getItem(k) ?? "null") as unknown;
    return {
      desk: ls("desk.v1"),
      cables: ls("desk.cables.v1"),
      audio: ls("desk.audio.v1"),
      output: ls("desk.output.v1"),
      items: w.desk.slots.map((m) => (m?.programs ? m.programs.snapshot() : null)),
      bays: w.desk.slots.map((m) => m?.bay?.get() ?? null),
    };
  });

const scenes = (page: Page) => page.getByRole("group", { name: "Scenes" });
async function openScenes(page: Page): Promise<void> {
  const t = page.getByRole("button", { name: /^Scene:/ });
  if ((await t.getAttribute("aria-expanded")) !== "true") await t.click();
}
async function saveAs(page: Page, name: string): Promise<void> {
  await openScenes(page);
  await scenes(page).getByRole("textbox", { name: "Scene name" }).fill(name);
  await scenes(page).getByRole("button", { name: "Save as", exact: true }).click();
  await expect(page.locator(".desk-scene-msg")).toHaveText(`Saved “${name}”.`);
}
async function load(page: Page, name: string): Promise<void> {
  await openScenes(page);
  await scenes(page).getByRole("combobox", { name: "Scenes" }).selectOption({ label: name });
  await scenes(page).getByRole("button", { name: "Load", exact: true }).click();
  await expect(page.locator(".desk-scene-msg")).toHaveText(`Loaded “${name}”.`);
}

/** A desk with a knob turned, a factory program, a patch bay cable, desk and audio cables. */
async function dress(page: Page): Promise<void> {
  const tempo = page.locator('.desk-item[data-slot="0"] [data-control="tempo"]');
  await tempo.focus();
  for (let i = 0; i < 4; i++) await page.keyboard.press("ArrowUp");
  await page.locator("#program-toggle-slot2").click();
  await page.locator("#program-body-slot2 .prog-list [role=option]").nth(1).click();
  await page.evaluate(() => {
    const m = (window as unknown as W).desk.slots[1]!;
    m.bay!.set({ in_vco1_cv: "out_pitch" });
    m.programs!.changed();
  });
}
const edited = (page: Page) => page.locator(".prog-edited").evaluateAll((els) => els.map((e) => (e as HTMLElement).hidden));

test("save as, clear, load: the desk comes back whole, kept in IndexedDB over a reload", async ({ page }) => {
  await open(page);
  await dress(page);
  const before = await state(page);
  expect(before.items[0]!.patch).toBeTruthy();
  expect(before.bays[1]).toEqual({ in_vco1_cv: "out_pitch" });
  const program2 = await page.locator("#program-name-slot2").textContent();
  const flags = await edited(page);
  expect(flags).toEqual([false, false]); // both edited: a turned knob; a cable added
  await saveAs(page, "Night set");
  await expect(page.getByRole("button", { name: /^Scene:/ })).toContainText("Night set");
  // Clear: an empty desk (and the desk before is kept as the automatic one).
  await scenes(page).getByRole("button", { name: "Clear desk", exact: true }).click();
  await expect(page.locator(".desk-item")).toHaveCount(0);
  expect((await state(page)).cables).toEqual([]);
  expect((await state(page)).audio).toEqual([]);
  // Over a reload, from IndexedDB.
  await page.reload();
  await expect(page.locator(".desk-item")).toHaveCount(0);
  await load(page, "Night set");
  await expect(page.locator(".desk-item")).toHaveCount(3);
  expect(await state(page)).toEqual(before);
  await expect(page.locator("#program-name-slot2")).toHaveText(program2!);
  expect(await edited(page)).toEqual(flags);
  await expect(page.getByRole("slider", { name: "Send level, Kettle 1 → Output" })).toHaveAttribute("aria-valuenow", "75");
  await expect(page.locator('.desk-item[data-slot="16"] [data-control="level"]')).toHaveAttribute("aria-valuenow", "-3");
  // Save over it, and Delete (asks first).
  await page.locator('.desk-item[data-slot="16"] [data-control="level"]').focus();
  await page.keyboard.press("ArrowDown");
  await openScenes(page);
  await scenes(page).getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.locator(".desk-scene-msg")).toHaveText("Saved “Night set”.");
  await scenes(page).getByRole("combobox", { name: "Scenes" }).selectOption({ label: "Night set" });
  await scenes(page).getByRole("button", { name: "Delete", exact: true }).click();
  await expect(page.locator(".desk-scene-msg")).toHaveText("Press Delete again to delete “Night set”.");
  await scenes(page).getByRole("button", { name: "Delete", exact: true }).click();
  await expect(page.locator(".desk-scene-msg")).toHaveText("Deleted “Night set”.");
  await expect(scenes(page).getByRole("combobox", { name: "Scenes" }).locator("option", { hasText: "Night set" })).toHaveCount(0);
});

test("DK8.9: a scene keeps each item's bay side", async ({ page }) => {
  await open(page);
  const flip = (side: string) => page.locator('.desk-item[data-slot="0"]').getByRole("button", { name: `Patch bay to the ${side}` }).click();
  await flip("left");
  await saveAs(page, "Bay left");
  await flip("right");
  await load(page, "Bay left");
  await expect(page.locator('.desk-item[data-slot="0"]').getByRole("button", { name: "Patch bay to the right" })).toBeVisible();
  await expect(page.locator('.desk-item[data-slot="0"] .slot-body')).toHaveClass(/bay-left/);
  await expect(page.locator('.desk-item[data-slot="1"] .slot-body')).toHaveClass(/bay-right/);
});

test("load, then load the previous desk (auto): the first desk comes back", async ({ page }) => {
  await open(page);
  await saveAs(page, "Plain");
  await dress(page);
  await page.evaluate(() => (window as unknown as W).desk.add("skillet"));
  const first = await state(page);
  await load(page, "Plain");
  await expect(page.locator(".desk-item")).toHaveCount(3);
  await load(page, AUTO);
  await expect(page.locator(".desk-item")).toHaveCount(4);
  expect(await state(page)).toEqual(first);
});

test("export and import as a file; a bad file is refused", async ({ page }) => {
  await open(page);
  await dress(page);
  const before = await state(page);
  await saveAs(page, "Trip");
  const [dl] = await Promise.all([page.waitForEvent("download"), scenes(page).getByRole("button", { name: "Export", exact: true }).click()]);
  expect(dl.suggestedFilename()).toBe("Trip.desk.json");
  const text = await (await dl.createReadStream()).toArray().then((b) => Buffer.concat(b).toString("utf8"));
  const file = JSON.parse(text) as { format: string; version: number; name: string };
  expect(file.format).toBe("desk-scene");
  expect(file.version).toBe(2);
  expect(file.name).toBe("Trip");
  await scenes(page).getByRole("button", { name: "Clear desk", exact: true }).click();
  await scenes(page).getByRole("combobox", { name: "Scenes" }).selectOption({ label: "Trip" });
  await scenes(page).getByRole("button", { name: "Delete", exact: true }).click();
  await scenes(page).getByRole("button", { name: "Delete", exact: true }).click();
  const input = page.locator("#desk-scene-import");
  await input.setInputFiles({ name: "Trip.desk.json", mimeType: "application/json", buffer: Buffer.from(text) });
  await expect(page.locator(".desk-scene-msg")).toHaveText("Imported “Trip”.");
  expect(await state(page)).toEqual(before);
  await expect(scenes(page).getByRole("combobox", { name: "Scenes" }).locator("option", { hasText: "Trip" })).toHaveCount(1);
  // Bad files: not JSON, not a scene, an unknown item, a broken patch. Nothing changes.
  const bad: [string, RegExp][] = [
    ["{not json", /^Not a desk scene: /],
    [JSON.stringify({ format: "something", version: 1 }), /^Not a desk scene: /],
    [JSON.stringify({ ...file, desk: { items: [item(0, "toaster", 0, 0)], theme: "black" } }), /^Not a desk scene: .*toaster/],
    [JSON.stringify({ ...file, version: 99 }), /^Not a desk scene: .*version/],
    [JSON.stringify({ ...file, states: { 0: { patch: { format: "nope" } } } }), /^Not a desk scene: /],
    // Verifier DK2.5: values for a control the item lacks; a sound for Output.
    [JSON.stringify({ ...file, states: { ...(file as unknown as { states: object }).states, 1: { values: { bogus: 1 } } } }), /^Not a desk scene: .*bogus/],
    [JSON.stringify({ ...file, states: { ...(file as unknown as { states: object }).states, 16: { values: { level: 0 } } } }), /^Not a desk scene: .*Output/],
    // Cable ends the items do not have: an audio cable into Kettle (no audio in), one from
    // an empty slot, a desk cable between unknown jacks, two desk cables into one input.
    [JSON.stringify({ ...file, audio: [{ from: 0, to: 1, gain: 1 }] }), /^Not a desk scene: .*audio/],
    [JSON.stringify({ ...file, audio: [{ from: 7, to: -1, gain: 1 }] }), /^Not a desk scene: .*audio/],
    [JSON.stringify({ ...file, cables: [{ from: 0, out: "zzz", to: 1, inp: "yyy" }] }), /^Not a desk scene: .*desk cable/],
    [
      JSON.stringify({ ...file, cables: [{ from: 0, out: "out_trigger", to: 1, inp: "in_run_stop" }, { from: 0, out: "out_pitch", to: 1, inp: "in_run_stop" }] }),
      /^Not a desk scene: .*desk cable/,
    ],
    // DK2.5a: a value of the wrong type for its control (a boolean on a knob).
    [
      JSON.stringify({
        ...file,
        desk: { items: [...(file as unknown as { desk: { items: Item[] } }).desk.items, item(2, "probe", 0, 2400)], theme: "black" },
        states: { ...(file as unknown as { states: object }).states, 2: { values: { gain: true } } },
      }),
      /^Not a desk scene: .*gain/,
    ],
    // A sound under a slot key that is not plain ("02"); an item out of reach.
    [JSON.stringify({ ...file, states: { "02": { values: {} } } }), /^Not a desk scene: .*02/],
    [JSON.stringify({ ...file, desk: { items: [item(0, "kettle", 1e300, 0)], theme: "black" }, cables: [], audio: [], states: {} }), /^Not a desk scene: .*place/],
  ];
  for (const [b, msg] of bad) {
    await page.evaluate(() => (document.querySelector(".desk-scene-msg")!.textContent = ""));
    // A different name each time: a broken scene must not reach the list either.
    const named = b.startsWith("{not") ? b : JSON.stringify({ ...JSON.parse(b), name: "Bad" });
    await input.setInputFiles({ name: "Bad.desk.json", mimeType: "application/json", buffer: Buffer.from(named) });
    await expect(page.locator(".desk-scene-msg")).toHaveText(msg);
    expect(await state(page)).toEqual(before);
  }
  expect(await state(page)).toEqual(before);
  await expect(page.locator(".desk-item")).toHaveCount(3);
  await expect(scenes(page).getByRole("combobox", { name: "Scenes" }).locator("option")).toHaveText([AUTO, "Trip"]);
});

test("DK2.5a: a scene that throws part way leaves the desk exactly as it was, and the automatic scene too", async ({ page }) => {
  await open(page);
  await dress(page);
  await saveAs(page, "Good");
  await load(page, "Good"); // the automatic scene now holds this desk
  // A key the desk never wrote stays unwritten.
  await page.evaluate(() => localStorage.removeItem("desk.output.v1"));
  const raw = () =>
    page.evaluate(() => Object.fromEntries(["desk.v1", "desk.cables.v1", "desk.audio.v1", "desk.output.v1"].map((k) => [k, localStorage.getItem(k)])));
  const before = await state(page);
  const keys = await raw();
  // Straight to the desk, past the checks: a sound for a control the item lacks throws
  // once the items are rebuilt.
  type A = { desk: { applyScene(s: unknown): void } };
  const err = await page.evaluate(() => {
    const ls = (k: string) => JSON.parse(localStorage.getItem(k) ?? "null") as unknown;
    const s = {
      format: "desk-scene",
      version: 1,
      name: "Throws",
      desk: { items: [{ slot: 0, kind: "probe", x: 0, y: 0, midi: "off", theme: "desk" }], theme: "black" },
      cables: [],
      audio: [],
      output: { level: -20 },
      states: { 0: { values: { bogus: 1 } } },
    };
    void ls;
    try {
      (window as unknown as A).desk.applyScene(s);
      return "applied";
    } catch (e) {
      return String(e);
    }
  });
  expect(err).toContain("bogus");
  expect(await state(page)).toEqual(before);
  expect(await raw()).toEqual(keys);
  await expect(page.locator(".desk-item")).toHaveCount(3);
  // Through the Scenes control: a load whose apply fails keeps the old automatic scene.
  type V = { desk: { scenes: { host: { apply(s: unknown): void } } } };
  const auto = await page.evaluate(async () => {
    const db = await new Promise<IDBDatabase>((r) => {
      const q = indexedDB.open("desk");
      q.onsuccess = () => r(q.result);
    });
    return new Promise<unknown>((r) => {
      const q = db.transaction("scenes").objectStore("scenes").get("previous desk (auto)");
      q.onsuccess = () => r(q.result);
    });
  });
  await page.evaluate(() => {
    (window as unknown as V).desk.scenes.host.apply = () => {
      throw new Error("apply failed on purpose");
    };
  });
  await openScenes(page);
  await scenes(page).getByRole("combobox", { name: "Scenes" }).selectOption({ label: "Good" });
  await scenes(page).getByRole("button", { name: "Load", exact: true }).click();
  await expect(page.locator(".desk-scene-msg")).toHaveText("apply failed on purpose");
  const after = await page.evaluate(async () => {
    const db = await new Promise<IDBDatabase>((r) => {
      const q = indexedDB.open("desk");
      q.onsuccess = () => r(q.result);
    });
    return new Promise<unknown>((r) => {
      const q = db.transaction("scenes").objectStore("scenes").get("previous desk (auto)");
      q.onsuccess = () => r(q.result);
    });
  });
  expect(after).toEqual(auto);
});

