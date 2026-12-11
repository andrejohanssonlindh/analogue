// P14.1: live play on the listening page: a preset's demo phrase through the engine.
// Needs Web Audio: Chromium locally, WebKit in CI (D-045).
import { expect, test } from "@playwright/test";

test("Play live loads the preset and plays its demo phrase through the engine", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.goto("./audition/");
  const row = page.locator(".aud-preset").filter({ has: page.locator(".aud-name", { hasText: /^Glass Bell$/ }) });
  await row.getByRole("button", { name: "Play live" }).click();
  await expect(page.locator("#aud-status")).toContainText("Glass Bell", { timeout: 15_000 });
  const peak = await page.evaluate(async () => {
    let p = 0;
    for (let i = 0; i < 40; i++) {
      p = Math.max(p, window.fivefoldAudition.runtime.level());
      await new Promise((r) => setTimeout(r, 25));
    }
    return p;
  });
  expect(peak).toBeGreaterThan(0.005);
  // The engine holds the preset's values.
  const v = await page.evaluate(async () => (await window.fivefoldAudition.runtime.synth!.debug()).values);
  expect(v.pmod_freq_a).toBe(1); // Glass Bell: poly-mod to Freq A (presets/factory/01-glass-bell.json)
  expect(errors).toEqual([]);
});
