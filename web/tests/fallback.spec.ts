// P13.4: automatic quality fallback. A simulated slow device (the worklet spins for a
// set time in every quantum) pushes the CPU meter over budget; the governor drops the
// filter oversampling from 4x to 2x and says so. Without overload nothing changes.
// Web Audio: Chromium locally, WebKit on Linux CI (D-045).
import { expect, test, type Page } from "@playwright/test";

async function start(page: Page) {
  await page.goto("./fivefold/");
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running", { timeout: 15_000 });
  await page.evaluate(() => window.fivefoldInput.router.on(57, 100, "screen"));
  await expect(page.locator("#cpu-meter")).toHaveAttribute("data-load", /.+/, { timeout: 5_000 });
}

const quality = (page: Page) => page.evaluate(() => window.fivefoldRuntime.settings.quality);

test("simulated overload lowers quality from 4x to 2x", async ({ page }) => {
  await start(page);
  expect(await quality(page)).toBe(4);
  // A 128-frame quantum at 48 kHz lasts 2.67 ms: 2.5 ms of extra work is ~95 % load.
  await page.evaluate(() => window.fivefoldRuntime.synth!.burn(2.5));
  await expect(page.locator("#quality-note")).toBeVisible({ timeout: 10_000 });
  await expect(page.locator("#quality-note")).toContainText("Standard");
  expect(await quality(page)).toBe(2);
  // Load recovers once the burn stops; the engine keeps playing.
  await page.evaluate(() => window.fivefoldRuntime.synth!.burn(0));
  await expect
    .poll(async () => Number(await page.locator("#cpu-meter").getAttribute("data-load")), { timeout: 5_000 })
    .toBeLessThan(0.7);
  expect(await page.evaluate(() => window.fivefoldRuntime.level())).toBeGreaterThan(0.005);
});

test("no fallback without overload", async ({ page }) => {
  await start(page);
  await page.waitForTimeout(2_500);
  // Every meter report since audio started. A shared CI runner can be genuinely
  // overloaded (then the rule applies and the governor must act): the test checks the
  // governor against what the meter said, and logs the reports.
  const meters = await page.evaluate(() => window.fivefoldRuntime.meterLog);
  const timer = await page.evaluate(() => window.fivefoldRuntime.synth!.timer);
  console.log(`meter timer: ${timer}`);
  console.log(`meter reports: ${meters.map((m) => `${m.load.toFixed(2)}/${m.peak.toFixed(2)}`).join(" ")}`);
  expect(meters.length).toBeGreaterThanOrEqual(4);
  const over = meters.map((m) => m.load > 0.7 || (m.peak > 1 && m.load >= 0.5)); // the governor's rule (D-051)
  const overloaded = over.some((o, i) => o && over[i + 1]);
  if (overloaded) {
    test.info().annotations.push({ type: "overloaded", description: "the runner itself was over budget" });
    await expect.poll(() => quality(page)).toBe(2);
  } else {
    expect(await quality(page)).toBe(4);
    await expect(page.locator("#quality-note")).toBeHidden();
  }
});
