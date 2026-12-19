// DK2.4a: the desk keeps each item's sound over a reload (desk.sounds.v1): its program,
// knobs, patch bay cables and data, through ProgramsView.snapshot() / restore() as
// scenes do; plain items (the test pass-through) keep their control values.
import { expect, test, type Page } from "@playwright/test";

type Item = { slot: number; kind: string; x: number; y: number; midi: string; theme: string };
const item = (slot: number, kind: string, x: number, y: number): Item => ({ slot, kind, x, y, midi: "off", theme: "desk" });
type W = {
  desk: {
    add(kind: string): number;
    remove(slot: number): void;
    view: { set(v: object): void };
    slots: ({ programs?: { snapshot(): unknown; changed(): void }; bay?: { get(): Record<string, string>; set(c: Record<string, string>): void } } | undefined)[];
  };
};

async function open(page: Page, items: Item[]): Promise<void> {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate((items) => {
    localStorage.clear();
    localStorage.setItem("desk.v1", JSON.stringify({ v: 3, items, theme: "black" }));
  }, items);
  await page.reload();
  await page.evaluate(() => (window as unknown as W).desk.view.set({ x: 10, y: 10, zoom: 0.4 }));
}
const sounds = (page: Page) =>
  page.evaluate(() => (window as unknown as W).desk.slots.map((m) => (m?.programs ? m.programs.snapshot() : null)));
const edited = (page: Page) => page.locator(".prog-edited").evaluateAll((els) => els.map((e) => (e as HTMLElement).hidden));

test("a turned knob, a chosen program and a patch bay cable come back after a reload", async ({ page }) => {
  await open(page, [item(0, "kettle", 0, 0), item(1, "skillet", 0, 1200)]);
  const tempo = page.locator('.desk-item[data-slot="0"] [data-control="tempo"]');
  const start = await tempo.getAttribute("aria-valuenow");
  await tempo.focus();
  for (let i = 0; i < 3; i++) await page.keyboard.press("ArrowUp");
  const value = await tempo.getAttribute("aria-valuenow");
  expect(Number(value)).toBeGreaterThan(Number(start) + 0.1);
  await page.locator("#program-toggle-slot2").click();
  await page.locator("#program-body-slot2 .prog-list [role=option]").nth(2).click();
  const program = await page.locator("#program-name-slot2").textContent();
  await page.evaluate(() => {
    const m = (window as unknown as W).desk.slots[0]!;
    m.bay!.set({ in_vco1_cv: "out_pitch" });
    m.programs!.changed();
  });
  const before = await sounds(page);
  const flags = await edited(page);
  await page.reload();
  // The patch file rounds as program files do (4.4999… is kept as 4.5).
  await expect(page.locator('.desk-item[data-slot="0"] [data-control="tempo"]')).toHaveAttribute("aria-valuenow", /./);
  expect(Number(await page.locator('.desk-item[data-slot="0"] [data-control="tempo"]').getAttribute("aria-valuenow"))).toBeCloseTo(Number(value), 6);
  await expect(page.locator("#program-name-slot2")).toHaveText(program!);
  expect(await sounds(page)).toEqual(before);
  expect(await edited(page)).toEqual(flags);
  expect(await page.evaluate(() => (window as unknown as W).desk.slots[0]!.bay!.get())).toEqual({ in_vco1_cv: "out_pitch" });
});

test("the pass-through keeps its knob; a removed item's sound is forgotten; a broken entry is ignored", async ({ page }) => {
  await open(page, [item(0, "probe", 0, 0), item(1, "kettle", 0, 1200)]);
  const gain = page.locator('.desk-item[data-slot="0"] [data-control="gain"]');
  await gain.focus();
  await page.keyboard.press("End");
  const top = await gain.getAttribute("aria-valuenow");
  await page.locator('.desk-item[data-slot="1"] [data-control="tempo"]').focus();
  await page.keyboard.press("ArrowUp");
  await page.reload();
  await expect(page.locator('.desk-item[data-slot="0"] [data-control="gain"]')).toHaveAttribute("aria-valuenow", top!);
  await expect(page.locator("#program-edited-slot2")).toBeVisible();
  // Removed, then a new Kettle in its slot: it starts from Init.
  await page.evaluate(() => (window as unknown as W).desk.remove(1));
  const slot = await page.evaluate(() => (window as unknown as W).desk.add("kettle"));
  expect(slot).toBe(1);
  await expect(page.locator("#program-edited-slot2")).toBeHidden();
  await page.reload();
  await expect(page.locator("#program-edited-slot2")).toBeHidden();
  // A broken saved sound: that item starts from Init, the others keep theirs. (Edited
  // from another page of the site: leaving the desk saves its sounds.)
  await page.locator('.desk-item[data-slot="1"] [data-control="tempo"]').focus();
  await page.keyboard.press("ArrowUp");
  await page.goto("./dev/host.html");
  const saved = await page.evaluate(() => JSON.parse(localStorage.getItem("desk.sounds.v1") ?? "{}") as Record<string, unknown>);
  expect(Object.keys(saved).sort()).toEqual(["0", "1"]);
  await page.evaluate(() => {
    const s = JSON.parse(localStorage.getItem("desk.sounds.v1") ?? "{}") as Record<string, unknown>;
    s["1"] = { patch: { format: "nope" } };
    localStorage.setItem("desk.sounds.v1", JSON.stringify(s));
  });
  await page.goto("./desk/");
  await expect(page.locator(".desk-item")).toHaveCount(2);
  await expect(page.locator("#program-edited-slot2")).toBeHidden();
  await expect(page.locator('.desk-item[data-slot="0"] [data-control="gain"]')).toHaveAttribute("aria-valuenow", top!);
  // Not JSON at all: every item starts from Init, and the desk still opens.
  await page.goto("./dev/host.html");
  await page.evaluate(() => localStorage.setItem("desk.sounds.v1", "{oops"));
  await page.goto("./desk/");
  await expect(page.locator(".desk-item")).toHaveCount(2);
  await expect(page.locator('.desk-item[data-slot="0"] [data-control="gain"]')).toHaveAttribute("aria-valuenow", "1");
});
