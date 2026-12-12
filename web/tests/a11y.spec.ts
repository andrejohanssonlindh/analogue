// P11.6: accessibility, Fivefold specifics. The generic checks (axe WCAG 2.1 A/AA at
// desktop and mobile sizes, with the settings sheet open and the extended pane shown;
// Tab order; every value and state announced; focus ring) run for every instrument in
// instrument-ui.spec.ts (K0.3).
import { expect, test } from "@playwright/test";

test("Fivefold sliders announce values in physical units", async ({ page }) => {
  await page.goto("./fivefold/");
  const cut = page.locator('[data-control="filter_cutoff"]');
  await expect(cut).toHaveAttribute("aria-valuetext", /kHz|Hz/);
  await cut.focus();
  await page.keyboard.press("Home");
  await expect(cut).toHaveAttribute("aria-valuetext", /Hz/);
  await expect(page.locator('[data-control="amp_attack"]')).toHaveAttribute("aria-valuetext", /ms|s/);
  await expect(page.locator('[data-control="volume"]')).toHaveAttribute("aria-valuetext", "70 %");
});
