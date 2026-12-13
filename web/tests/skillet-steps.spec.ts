// S5.3: the step view, an Extended feature. Hidden until Settings → Extended features;
// then a 32-step grid of the active pattern, axe clean and with 44 px targets on phones.
// Audio tests (an edit reaches the engine's pattern block; the engine's pattern reaches
// the grid) are in skillet-page.spec.ts.
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

async function extended(page: Page) {
  await page.getByRole("button", { name: "Settings" }).click();
  await page.getByRole("checkbox", { name: "Extended features" }).check();
  await page.getByRole("button", { name: "Done" }).click();
}

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    if (!sessionStorage.getItem("cleared")) {
      localStorage.clear();
      sessionStorage.setItem("cleared", "1");
    }
  });
});

test("the step view is hidden until Extended features is on, and stays on", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("./skillet/");
  await expect(page.locator(".step-view")).toBeHidden();
  await extended(page);
  const view = page.getByRole("region", { name: "Steps" });
  await expect(view).toBeVisible();
  await expect(view.getByRole("combobox", { name: /^Step \d+ note$/ })).toHaveCount(32);
  await expect(view.getByRole("checkbox", { name: /^Step \d+ accent$/ })).toHaveCount(32);
  // An initialized pattern: step 1 plays C3 (−1 V) at a 4/8 gate, steps 2–32 are past its end.
  await expect(view.getByRole("combobox", { name: "Step 1 note" })).toHaveValue("-12");
  await expect(view.getByRole("combobox", { name: "Step 1 gate" })).toHaveValue("4");
  await expect(view.locator("td.past-end")).toHaveCount(31 * 6);
  await page.reload();
  await expect(page.getByRole("region", { name: "Steps" })).toBeVisible();
  const r = await new AxeBuilder({ page }).include(".step-view").withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"]).analyze();
  expect(r.violations.map((v) => v.id)).toEqual([]);
});

test("phone: the grid scrolls sideways and its targets are at least 44 px", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("./skillet/");
  await extended(page);
  const scroll = page.locator(".step-scroll");
  const [sw, cw] = await scroll.evaluate((el) => [el.scrollWidth, el.clientWidth]);
  expect(sw).toBeGreaterThan(cw);
  expect(cw).toBeLessThanOrEqual(390);
  for (const name of ["Step 1 note", "Step 1 accent", "Step 1 ratchet"]) {
    const b = (await page.getByLabel(name, { exact: true }).boundingBox())!;
    expect(Math.min(b.width, b.height), name).toBeGreaterThanOrEqual(44);
  }
});
