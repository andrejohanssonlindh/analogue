// Fivefold panel specifics. The generic panel checks (every control with its role, label
// and range; section order; protected names; screenshots) run for every instrument in
// instrument-ui.spec.ts (K0.3).
import { expect, test } from "@playwright/test";

// P11.8a (verifier finding): with Lo Freq on, OSC B FREQ maps linearly to about
// 0.09–46 Hz (D-017), so its readout is in Hz, not semitones.
test("Osc B Frequency reads in Hz when Lo Freq is on", async ({ page }) => {
  await page.goto("./fivefold/");
  const freq = page.locator('[data-control="osc_b_freq"]');
  const lo = page.locator('[data-control="osc_b_lo_freq"]');
  await expect(freq).toHaveAttribute("aria-valuetext", /st$/);
  await lo.click();
  await expect(freq).toHaveAttribute("aria-valuetext", /Hz$/);
  const hz = async () => {
    const t = (await freq.getAttribute("aria-valuetext"))!;
    return Number(t.replace(/[^\d.]/g, "")) * (t.includes("kHz") ? 1000 : 1);
  };
  await freq.focus();
  await page.keyboard.press("Home");
  expect(await hz()).toBeCloseTo(0.09, 2);
  await page.keyboard.press("End");
  expect(await hz()).toBeGreaterThan(45);
  expect(await hz()).toBeLessThan(47);
  await expect(freq.locator(".ctl-value")).toHaveText(/Hz$/);
  await lo.click();
  await expect(freq).toHaveAttribute("aria-valuetext", "+24 st");
  // A program with Lo Freq on loads with the Hz readout.
  await page.locator("#programs [role=option]").filter({ hasText: /^Lo Osc Vibrato/ }).click();
  await expect(lo).toHaveAttribute("aria-pressed", "true");
  await expect(freq).toHaveAttribute("aria-valuetext", /Hz$/);
});
