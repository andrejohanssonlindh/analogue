// P11.1: the panel is generated from spec/controls.json. Every control is present with
// the role that matches its kind; sections appear in the controls.json order (the
// original's panel order); the product carries none of the original maker's names.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { expect, test } from "@playwright/test";

const spec = JSON.parse(readFileSync(fileURLToPath(new URL("../../spec/controls.json", import.meta.url)), "utf-8"));
const ROLE: Record<string, string> = { knob: "slider", wheel: "slider", switch: "button", pedal: "button", button: "button" };

test("every control in controls.json is on the panel with its role and label", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("./");
  for (const c of spec.controls) {
    const el = page.locator(`[data-control="${c.id}"]`);
    await expect(el, c.id).toHaveCount(1);
    expect(await el.getAttribute("role"), c.id).toBe(ROLE[c.kind]);
    expect(await el.getAttribute("aria-label"), c.id).toContain(c.label);
    if (c.kind === "switch" || c.kind === "pedal") {
      expect(await el.getAttribute("aria-pressed"), c.id).toBe(String(!!c.default_on));
    }
    if (c.kind === "knob" || c.kind === "wheel") {
      expect(Number(await el.getAttribute("aria-valuemin")), c.id).toBe(c.panel.min);
      expect(Number(await el.getAttribute("aria-valuemax")), c.id).toBe(c.panel.max);
      expect(Number(await el.getAttribute("aria-valuenow")), c.id).toBe(c.panel.default);
    }
    // Each control sits in its own section.
    expect(await el.evaluate((e) => e.closest("[data-section]")?.getAttribute("data-section")), c.id).toBe(c.section);
  }
  await expect(page.locator("[data-control]")).toHaveCount(spec.controls.length);
});

test("sections follow the controls.json order", async ({ page }) => {
  await page.goto("./");
  const ids = await page.locator("[data-section]").evaluateAll((els) => els.map((e) => e.getAttribute("data-section")));
  expect(ids).toEqual(spec.sections.map((s: { id: string }) => s.id));
});

test("no protected names in the UI text", async ({ page }) => {
  await page.goto("./");
  const text = (await page.locator("body").innerText()).toLowerCase();
  expect(text).not.toContain("prophet");
  expect(text).not.toContain("sequential");
  expect(await page.title()).toBe("Fivefold");
});

for (const [w, h] of [[1440, 900], [844, 390], [390, 844]]) {
  test(`panel screenshot at ${w}x${h}`, async ({ page }, info) => {
    await page.setViewportSize({ width: w, height: h });
    await page.goto("./");
    await expect(page.locator('[data-section="filter"]')).toBeVisible();
    await page.screenshot({ path: info.outputPath(`panel-${w}x${h}.png`), fullPage: true });
  });
}
