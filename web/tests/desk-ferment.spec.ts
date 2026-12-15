// DK11.2: FERMENT on the desk, its face without audio. Added from the Add menu; the mode
// buttons show that mode's knobs; its target and knobs reach the program it compiles; DICE
// and UNDO; kept over a reload; a RECIPE track can aim at it. (Audio: desk-ferment-audio.)
import { expect, test, type Page } from "@playwright/test";

type Program = { mode: number; slot: number; seed: number; density: number; length: number; hitsA: number };
type Ferment = { program(): Program; state: { seed: number; seeds: number[] } };
type W = { desk: { slots: (Ferment | undefined)[]; view: { set(v: object): void } } };
/** FERMENT's slot: the first sequencer slot. */
const F = 18;
const item = (slot: number, kind: string, x: number, y: number) => ({ slot, kind, x, y, midi: "off", theme: "desk" });

async function open(page: Page, extra: ReturnType<typeof item>[] = []): Promise<void> {
  await page.setViewportSize({ width: 1800, height: 1200 });
  await page.goto("./desk/");
  await page.evaluate(
    ([items]) => {
      localStorage.clear();
      localStorage.setItem("desk.v1", JSON.stringify({ v: 2, items, theme: "black" }));
    },
    [[item(0, "kettle", 0, 0), item(F, "ferment", 0, 900), ...extra]] as const,
  );
  await page.reload();
  await page.evaluate(() => (window as unknown as W).desk.view.set({ x: 10, y: -880, zoom: 1 }));
}
const ferment = (page: Page) => page.locator('[data-module="ferment"]');
const program = (page: Page) => page.evaluate((f) => (window as unknown as W).desk.slots[f]!.program(), F);

test("Add → Sequencers → Ferment; the modes show their own knobs; target and knobs reach the program", async ({ page }) => {
  await page.setViewportSize({ width: 1800, height: 1200 });
  await page.goto("./desk/");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
  await page.locator(".desk-add > summary").click();
  await page.getByRole("button", { name: "Add Kettle" }).click();
  await page.locator(".desk-add > summary").click();
  await page.getByRole("button", { name: "Add Ferment" }).click();
  await expect(ferment(page)).toHaveCount(1);
  await expect(ferment(page).getByRole("heading", { name: "Ferment 1" })).toBeVisible();
  const modes = ferment(page).getByRole("radiogroup", { name: "Mode" });
  await expect(modes.getByRole("radio")).toHaveText(["DRIFT", "WALK", "EUCLID", "CELLS", "ECHO", "CHAIN", "ARP"]);
  await expect(modes.getByRole("radio", { name: "DRIFT" })).toHaveAttribute("aria-checked", "true");
  const sec = (id: string) => ferment(page).locator(`.panel-section[data-section="${id}"]`);
  await expect(sec("euclid")).toBeHidden();
  await modes.getByRole("radio", { name: "EUCLID" }).click();
  await expect(sec("euclid")).toBeVisible();
  await expect(sec("arp")).toBeHidden();
  expect((await program(page)).mode).toBe(2);
  // Its target menu offers the instrument (not itself); not running yet, so no slot.
  const menu = ferment(page).getByRole("combobox", { name: "Ferment plays" });
  await expect(menu.locator("option")).toHaveText(["— none —", "Kettle 1"]);
  await menu.selectOption({ label: "Kettle 1" });
  expect((await program(page)).slot).toBe(-1);
  // A knob: DENSITY down with the keyboard.
  const density = ferment(page).getByRole("slider", { name: /Density/ });
  await density.focus();
  await density.press("Home");
  expect((await program(page)).density).toBe(0);
  const hits = ferment(page).getByRole("slider", { name: /Hits A/ });
  await hits.focus();
  await hits.press("ArrowUp");
  expect((await program(page)).hitsA).toBe(5);
});

test("DICE gives a new seed, UNDO the one before; kept over a reload; a RECIPE track can aim at FERMENT", async ({ page }) => {
  await open(page, [item(19, "recipe", 0, 1600)]);
  const dice = ferment(page).getByRole("button", { name: "Dice: a new seed" });
  const undo = ferment(page).getByRole("button", { name: "Undo: the seed before" });
  await expect(undo).toBeDisabled();
  const s0 = (await program(page)).seed;
  await dice.click();
  const s1 = (await program(page)).seed;
  expect(s1).not.toBe(s0);
  await dice.click();
  const s2 = (await program(page)).seed;
  expect(new Set([s0, s1, s2]).size).toBe(3);
  await undo.click();
  expect((await program(page)).seed).toBe(s1);
  await ferment(page).getByRole("radio", { name: "ARP" }).click();
  await page.reload();
  await expect(ferment(page).getByRole("radio", { name: "ARP" })).toHaveAttribute("aria-checked", "true");
  expect((await program(page)).seed).toBe(s1);
  await expect(undo).toBeEnabled();
  // RECIPE lists FERMENT among what a track plays.
  const r = page.locator('[data-module="recipe"]');
  await expect(r.getByRole("combobox", { name: "Track 1 plays" }).locator("option")).toHaveText(["— none —", "Kettle 1", "Ferment 1"]);
});
