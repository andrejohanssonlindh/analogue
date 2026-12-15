// D-075, DK1.3: instruments as desk items (they were the rack's slots): each shows every
// control and jack of its table, and several of a kind keep their own programs, panels and
// cables; computer keys follow the last one touched. (Placing, saving and fitting them:
// desk.spec.ts.)
import { expect, test, type Page } from "@playwright/test";
import * as skillet from "../src/instruments/skillet/controls.generated";
import * as colander from "../src/instruments/colander/controls.generated";
import * as whisk from "../src/instruments/whisk/controls.generated";
import { deskJson } from "./support/desk";

const PREVIEWS = { skillet, colander, whisk };

async function fillAll(page: Page, ids: (string | null)[]): Promise<void> {
  await page.goto("./desk/");
  await page.evaluate((v) => {
    localStorage.clear();
    localStorage.setItem("desk.v1", v);
  }, deskJson(ids));
  await page.reload();
}
const slot = (page: Page, i: number) => page.locator(`.slot[data-slot="${i}"]`);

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
  // Computer keys start on the first playable item.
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
  // Computer keys follow the last item touched.
  await expect(slot(page, 2)).toHaveAttribute("data-keys", "true");
  await slot(page, 1).locator(".panel").click({ position: { x: 5, y: 5 } });
  await expect(slot(page, 1)).toHaveAttribute("data-keys", "true");
  await expect(slot(page, 2)).not.toHaveAttribute("data-keys", "true");
});


test("Skillet beside Kettle (S5.1a): each item lists its own factory programs and keeps its own cables", async ({ page }) => {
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
