// R4, DK1.3: desk themes. One theme for the whole desk, any item may take its own; both
// kept across reloads; every theme passes axe's WCAG rules (contrast included).
import { expect, test, type Page } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";
import { deskJson } from "./support/desk";

const slot = (page: Page, i: number) => page.locator(`.slot[data-slot="${i}"]`);
const bg = (page: Page, i: number, sel: string) =>
  slot(page, i).locator(sel).first().evaluate((e) => getComputedStyle(e).getPropertyValue("--panel-bg").trim() || getComputedStyle(e).getPropertyValue("--pb-bg").trim());

async function start(page: Page): Promise<void> {
  await page.setViewportSize({ width: 3440, height: 1392 });
  await page.goto("./desk/");
  await page.evaluate((v) => {
    localStorage.clear();
    localStorage.setItem("desk.v1", v);
  }, deskJson(["kettle", "skillet", "colander", "whisk"]));
  await page.reload();
  // And Fivefold (DK1.4), whose panel is not a placed face.
  await page.evaluate(() => (window as unknown as { desk: { add(kind: string): number } }).desk.add("fivefold"));
  // And the Output with its audio IN (DK2.1).
  await page.evaluate(() => (window as unknown as { desk: { add(kind: string): number } }).desk.add("output"));
}

test("a desk theme for every item, an item's own theme over it, kept across reloads", async ({ page }) => {
  await start(page);
  const deskSel = page.getByLabel("Desk theme");
  await expect(deskSel).toHaveValue("black");
  const black = await bg(page, 0, ".panel");
  await deskSel.selectOption("silver");
  const silver = await bg(page, 0, ".panel");
  expect(silver).not.toBe(black);
  for (let i = 1; i < 4; i++) expect(await bg(page, i, ".panel")).toBe(silver);
  expect(await bg(page, 2, ".patchbay")).not.toBe(await page.evaluate(() => "#151515"));
  // Item 2 takes its own.
  const own = page.getByLabel("Theme for Skillet 2");
  await expect(own).toHaveValue("desk");
  await own.selectOption("navy");
  const navy = await bg(page, 1, ".panel");
  expect(navy).not.toBe(silver);
  expect(await bg(page, 0, ".panel")).toBe(silver);
  await page.reload();
  expect(await bg(page, 1, ".panel")).toBe(navy);
  expect(await bg(page, 3, ".panel")).toBe(silver);
  await expect(page.getByLabel("Desk theme")).toHaveValue("silver");
  // Back to the desk's.
  await page.getByLabel("Theme for Skillet 2").selectOption("desk");
  expect(await bg(page, 1, ".panel")).toBe(silver);
});

for (const theme of ["black", "silver", "navy", "cream", "graphite"]) {
  test(`theme ${theme}: axe WCAG clean`, async ({ page }) => {
    await start(page);
    await page.getByLabel("Desk theme").selectOption(theme);
    const r = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"]).include(".desk-surface").analyze();
    expect(r.violations.map((v) => `${v.id}: ${v.nodes.length} e.g. ${v.nodes[0].target}`)).toEqual([]);
  });
}
