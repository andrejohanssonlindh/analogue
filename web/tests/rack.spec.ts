// D-075: the rack: four slots, two by two, filled from the module list and kept across
// reloads; bays face the middle; the panel-only modules show every control and jack of
// their tables; Kettle plays on the rack's audio context; it all fits a 3440 × 1392 screen.
import { expect, test, type Page } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";
import * as skillet from "../src/instruments/skillet/controls.generated";
import * as colander from "../src/instruments/colander/controls.generated";
import * as whisk from "../src/instruments/whisk/controls.generated";

const PREVIEWS = { skillet, colander, whisk };
const PROTECTED = ["prophet", "sequential", "moog", "behringer", "dfam", "mother", "subharmonicon", "labyrinth"];
const ALL = ["kettle", "skillet", "colander", "whisk"];

async function fillAll(page: Page, ids: (string | null)[]): Promise<void> {
  await page.goto("./rack/");
  await page.evaluate((v) => localStorage.setItem("rack.slots.v1", JSON.stringify(v)), ids);
  await page.reload();
}
const slot = (page: Page, i: number) => page.locator(`.slot[data-slot="${i}"]`);

test("slots fill from the picker, keep across reloads, and empty again", async ({ page }) => {
  await page.setViewportSize({ width: 3440, height: 1392 });
  await page.goto("./rack/");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
  await expect(page.locator(".slot")).toHaveCount(4);
  await expect(page.locator(".slot-pick")).toHaveCount(4);
  await page.getByRole("button", { name: "Put Kettle in slot 1" }).click();
  await expect(slot(page, 0)).toHaveAttribute("data-module", "kettle");
  // Any module in any number of slots (R3a).
  await expect(page.getByRole("button", { name: "Put Kettle in slot 2" })).toBeEnabled();
  await page.getByRole("button", { name: "Put Whisk in slot 2" }).click();
  await page.reload();
  await expect(slot(page, 0)).toHaveAttribute("data-module", "kettle");
  await expect(slot(page, 1)).toHaveAttribute("data-module", "whisk");
  await page.getByRole("button", { name: "Remove Kettle from slot 1" }).click();
  await expect(slot(page, 0).locator(".slot-pick")).toBeVisible();
  await expect(page.getByRole("button", { name: "Put Kettle in slot 3" })).toBeEnabled();
});

test("all four fit a 3440 × 1392 screen; bays face the middle; no protected names; axe clean", async ({ page }) => {
  await page.setViewportSize({ width: 3440, height: 1392 });
  await fillAll(page, ALL);
  const rack = (await page.locator(".rack").boundingBox())!;
  expect(rack.x).toBeGreaterThanOrEqual(0);
  expect(rack.x + rack.width).toBeLessThanOrEqual(3440);
  expect(rack.y + rack.height).toBeLessThanOrEqual(1392);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(3440);
  for (let i = 0; i < 4; i++) {
    const panel = (await slot(page, i).locator(".panel").boundingBox())!;
    const bay = (await slot(page, i).locator(".patchbay").boundingBox())!;
    if (i % 2 === 0) expect(bay.x).toBeGreaterThan(panel.x + panel.width - 1);
    else expect(bay.x + bay.width).toBeLessThan(panel.x + 1);
  }
  const text = (await page.locator("body").innerText()).toLowerCase();
  for (const w of PROTECTED) expect(text).not.toContain(w);
  const r = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"]).analyze();
  expect(r.violations.map((v) => `${v.id}: ${v.nodes.length} e.g. ${v.nodes[0].target}`)).toEqual([]);
});

for (const [id, t] of Object.entries(PREVIEWS)) {
  test(`${id}: every control and jack of its table, in its sections; levers flip; cables patch`, async ({ page }) => {
    await page.setViewportSize({ width: 3440, height: 1392 });
    await fillAll(page, [id, null, null, null]);
    const s = slot(page, 0);
    await expect(s.locator("[data-control]")).toHaveCount(t.CONTROLS.length);
    for (const c of t.CONTROLS) {
      const el = s.locator(`[data-control="${c.id}"]`);
      expect(await el.evaluate((e) => e.closest("[data-section]")?.getAttribute("data-section")), c.id).toBe(c.section);
    }
    // Jacks that take no cable (J8, MIDI IN) are drawn as fixed sockets.
    const fixed = t.JACKS.filter((j) => j.cable === false);
    // (Plus the kit's Dummy plug socket, S4.3.)
    await expect(s.locator('[data-jack]:not([data-jack="none"])')).toHaveCount(t.JACKS.length - fixed.length);
    await expect(s.locator('[data-jack="none"]')).toHaveCount(1);
    await expect(s.locator("[data-fixed-jack]")).toHaveCount(fixed.length);
    const lever = t.CONTROLS.find((c) => c.lever && c.kind === "switch");
    if (lever) {
      const el = s.locator(`[data-control="${lever.id}"]`);
      const before = await el.getAttribute("data-position");
      await el.click();
      await expect(el).not.toHaveAttribute("data-position", before!);
    }
    const out = t.JACKS.find((j) => j.direction === "out")!;
    const inp = t.JACKS.find((j) => j.direction === "in" && j.cable !== false)!;
    await s.locator(`[data-jack="${out.id}"]`).click();
    await s.locator(`[data-jack="${inp.id}"]`).click();
    await expect(s.locator(".pb-list li")).toHaveCount(1);
  });
}

test("several Kettles: each has its own programs and panel; computer keys follow the last one touched", async ({ page }) => {
  await page.setViewportSize({ width: 3440, height: 1392 });
  await fillAll(page, ["kettle", "kettle", "kettle", null]);
  await page.reload();
  for (let i = 0; i < 3; i++) await expect(slot(page, i)).toHaveAttribute("data-module", "kettle");
  // Computer keys start on the first playable slot.
  await expect(slot(page, 0)).toHaveAttribute("data-keys", "true");
  // Page-unique ids: no duplicates anywhere.
  const dupes = await page.evaluate(() => {
    const ids = [...document.querySelectorAll("[id]")].map((e) => e.id);
    return ids.filter((id, i) => ids.indexOf(id) !== i);
  });
  expect(dupes).toEqual([]);
  // Their panels are independent.
  const cutoff = (i: number) => slot(page, i).locator('[data-control="vcf_cutoff"]');
  const before = await cutoff(1).getAttribute("aria-valuenow");
  await cutoff(0).focus();
  await page.keyboard.press("End");
  await expect(cutoff(0)).toHaveAttribute("aria-valuenow", (await cutoff(0).getAttribute("aria-valuemax"))!);
  await expect(cutoff(1)).toHaveAttribute("aria-valuenow", before!);
  // Each programs dropdown opens its own list.
  await slot(page, 2).locator(".prog-head").click();
  await expect(slot(page, 2).locator(".prog-body")).toBeVisible();
  await expect(slot(page, 0).locator(".prog-body")).toBeHidden();
  // Computer keys follow the last slot touched.
  await expect(slot(page, 2)).toHaveAttribute("data-keys", "true");
  await slot(page, 1).locator(".panel").click({ position: { x: 5, y: 5 } });
  await expect(slot(page, 1)).toHaveAttribute("data-keys", "true");
  await expect(slot(page, 2)).not.toHaveAttribute("data-keys", "true");
});


test("Skillet beside Kettle (S5.1a): each slot lists its own factory programs and keeps its own cables", async ({ page }) => {
  await page.setViewportSize({ width: 3440, height: 1392 });
  await fillAll(page, ["kettle", "skillet", null, null]);
  const k = slot(page, 0);
  const s = slot(page, 1);
  await expect(s).toHaveAttribute("data-module", "skillet");
  await expect(s.locator(".slot-note")).toHaveCount(0); // playable: no "panel only" note
  await k.locator(".prog-head").click();
  await expect(k.locator(".prog-list")).toContainText("Deep Kick");
  await expect(k.locator(".prog-list")).not.toContainText("Bouncing Octaves");
  await s.locator(".prog-head").click();
  await expect(s.locator(".prog-list")).toContainText("Bouncing Octaves");
  await expect(s.locator(".prog-list")).not.toContainText("Deep Kick");
  // Loading a Skillet program sets Skillet's panel only.
  await s.locator(".prog-list").getByText("Bouncing Octaves", { exact: true }).click();
  await expect(s.locator(".program-name")).toHaveText("Bouncing Octaves");
  await expect(k.locator(".program-name")).toHaveText("Init");
  // A cable in Skillet's bay stays in Skillet's bay (the program brought its own).
  const before = await s.locator(".pb-list li").count();
  const kBefore = await k.locator(".pb-list li").count();
  await s.locator('[data-jack="out_vca"]').click();
  await s.locator('[data-jack="in_vca_cv"]').click();
  await expect(s.locator(".pb-list li")).toHaveCount(before + 1);
  await expect(k.locator(".pb-list li")).toHaveCount(kBefore);
});
