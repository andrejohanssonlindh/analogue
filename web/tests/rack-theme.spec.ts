// R4: rack themes. One theme for the whole rack, any slot may take its own; both kept
// across reloads; every theme passes axe's WCAG rules (contrast included).
import { expect, test, type Page } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";

const slot = (page: Page, i: number) => page.locator(`.slot[data-slot="${i}"]`);
const bg = (page: Page, i: number, sel: string) =>
  slot(page, i).locator(sel).first().evaluate((e) => getComputedStyle(e).getPropertyValue("--panel-bg").trim() || getComputedStyle(e).getPropertyValue("--pb-bg").trim());

async function start(page: Page): Promise<void> {
  await page.setViewportSize({ width: 3440, height: 1392 });
  await page.goto("./rack/");
  await page.evaluate(() => {
    localStorage.clear();
    localStorage.setItem("rack.slots.v1", JSON.stringify(["kettle", "skillet", "colander", "whisk"]));
  });
  await page.reload();
}

test("a rack theme for every slot, a slot's own theme over it, kept across reloads", async ({ page }) => {
  await start(page);
  const rackSel = page.getByLabel("Rack theme");
  await expect(rackSel).toHaveValue("black");
  const black = await bg(page, 0, ".panel");
  await rackSel.selectOption("silver");
  const silver = await bg(page, 0, ".panel");
  expect(silver).not.toBe(black);
  for (let i = 1; i < 4; i++) expect(await bg(page, i, ".panel")).toBe(silver);
  expect(await bg(page, 2, ".patchbay")).not.toBe(await page.evaluate(() => "#151515"));
  // Slot 2 takes its own.
  const own = page.getByLabel("Theme for slot 2");
  await expect(own).toHaveValue("rack");
  await own.selectOption("navy");
  const navy = await bg(page, 1, ".panel");
  expect(navy).not.toBe(silver);
  expect(await bg(page, 0, ".panel")).toBe(silver);
  await page.reload();
  expect(await bg(page, 1, ".panel")).toBe(navy);
  expect(await bg(page, 3, ".panel")).toBe(silver);
  await expect(page.getByLabel("Rack theme")).toHaveValue("silver");
  // Back to the rack's.
  await page.getByLabel("Theme for slot 2").selectOption("rack");
  expect(await bg(page, 1, ".panel")).toBe(silver);
  // A refilled slot keeps its slot's choice; the theme belongs to the slot.
});

for (const theme of ["black", "silver", "navy", "cream", "graphite"]) {
  test(`theme ${theme}: axe WCAG clean`, async ({ page }) => {
    await start(page);
    await page.getByLabel("Rack theme").selectOption(theme);
    const r = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"]).include(".rack").analyze();
    expect(r.violations.map((v) => `${v.id}: ${v.nodes.length} e.g. ${v.nodes[0].target}`)).toEqual([]);
  });
}
