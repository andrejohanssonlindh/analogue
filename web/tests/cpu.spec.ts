// P10.5: the CPU meter reports from the worklet. The WASM real-time factor is measured
// separately, alone, by web/bench/cpu-bench.spec.ts (check.py step web-cpu, D-055).
import { expect, test } from "@playwright/test";

test("CPU meter reports load while playing", async ({ page }) => {
  await page.goto("./fivefold/");
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running", { timeout: 15_000 });
  await page.evaluate(() => window.fivefoldInput.router.on(57, 100, "screen"));
  const meter = page.locator("#cpu-meter");
  await expect(meter).toHaveAttribute("data-load", /.+/, { timeout: 5_000 });
  const load = Number(await meter.getAttribute("data-load"));
  expect(load).toBeGreaterThan(0);
  expect(load).toBeLessThan(1);
  await expect(meter).toContainText("CPU:");
});
