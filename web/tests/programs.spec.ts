// P11.3: the Programs list replaces bank/group/number and Record: search, load, save,
// save as, rename, duplicate, import/export JSON (the versioned patch format), and an
// "edited" flag against the stored version. No audio needed.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { expect, test, type Page } from "@playwright/test";

const index = JSON.parse(readFileSync(fileURLToPath(new URL("../../presets/index.json", import.meta.url)), "utf-8"));

const list = (page: Page) => page.locator("#programs [role=option]");
const select = (page: Page, name: string) => list(page).filter({ hasText: new RegExp(`^${name}`) }).first().click();
const valueOf = (page: Page, id: string) => page.locator(`[data-control="${id}"]`).getAttribute("aria-valuenow");

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("./fivefold/");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
});

test("lists every factory program and filters by search", async ({ page }) => {
  await expect(list(page)).toHaveCount(index.presets.length);
  await page.getByLabel("Search programs").fill("bass");
  const names = await list(page).allInnerTexts();
  expect(names.length).toBeGreaterThanOrEqual(3);
  for (const n of names) expect(n.toLowerCase()).toContain("bass");
  await page.getByLabel("Search programs").fill("");
  await expect(list(page)).toHaveCount(index.presets.length);
});

test("selecting a program loads it into the panel; editing sets the edited flag", async ({ page }) => {
  await select(page, "Squelch");
  await expect(page.locator("#program-name")).toHaveText("Squelch");
  expect(await valueOf(page, "filter_resonance")).toBe("5");
  await expect(page.locator("#program-edited")).toBeHidden();
  await page.locator('[data-control="filter_resonance"]').focus();
  await page.keyboard.press("ArrowUp");
  await expect(page.locator("#program-edited")).toBeVisible();
  // Factory programs are read-only: Save is disabled, Save as is not.
  await expect(page.getByRole("button", { name: "Save", exact: true })).toBeDisabled();
});

test("save as, rename and duplicate; user programs persist", async ({ page }) => {
  await select(page, "Squelch");
  await page.locator('[data-control="filter_resonance"]').focus();
  await page.keyboard.press("ArrowUp");
  await page.getByLabel("Program name").fill("My Squelch");
  await page.getByRole("button", { name: "Save as" }).click();
  await expect(page.locator("#program-name")).toHaveText("My Squelch");
  await expect(page.locator("#program-edited")).toBeHidden();
  await expect(list(page).first()).toHaveText(/^My Squelch/);
  // Save over it after another change.
  await page.locator('[data-control="filter_resonance"]').focus();
  await page.keyboard.press("ArrowUp");
  await expect(page.locator("#program-edited")).toBeVisible();
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.locator("#program-edited")).toBeHidden();
  // Rename and duplicate.
  await page.getByLabel("Program name").fill("Wet Squelch");
  await page.getByRole("button", { name: "Rename" }).click();
  await expect(page.locator("#program-name")).toHaveText("Wet Squelch");
  await page.getByRole("button", { name: "Duplicate" }).click();
  await expect(page.locator("#program-name")).toHaveText("Wet Squelch copy");
  // Persisted across a reload.
  await page.reload();
  await expect(list(page)).toHaveCount(index.presets.length + 2);
  await select(page, "Wet Squelch copy");
  expect(Number(await valueOf(page, "filter_resonance"))).toBeCloseTo(5 + 2 / 12, 4);
});

test("export writes the versioned patch format; import reads it back", async ({ page }) => {
  await select(page, "Glass Bell");
  const [download] = await Promise.all([
    page.waitForEvent("download"),
    page.getByRole("button", { name: "Export" }).click(),
  ]);
  expect(download.suggestedFilename()).toBe("Glass Bell.json");
  const data = JSON.parse(readFileSync(await download.path(), "utf-8"));
  expect(data.format).toBe("fivefold-patch");
  expect(data.version).toBe(1);
  expect(data.name).toBe("Glass Bell");
  const stored = JSON.parse(
    readFileSync(fileURLToPath(new URL("../../presets/factory/01-glass-bell.json", import.meta.url)), "utf-8"),
  );
  expect(data.params).toEqual(stored.params);

  data.name = "Imported Bell";
  data.params.filter_cutoff = 3.5;
  await page.locator("#program-import").setInputFiles({
    name: "bell.json",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify(data)),
  });
  await expect(page.locator("#program-name")).toHaveText("Imported Bell");
  expect(await valueOf(page, "filter_cutoff")).toBe("3.5");
});

test("an invalid file is refused with the reason", async ({ page }) => {
  await page.locator("#program-import").setInputFiles({
    name: "bad.json",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify({ format: "fivefold-patch", version: 1, params: { no_such_knob: 1 } })),
  });
  await expect(page.locator("#program-status")).toContainText("unknown control ids no_such_knob");
  await expect(list(page)).toHaveCount(index.presets.length);
});
