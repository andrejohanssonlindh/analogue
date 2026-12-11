// P10.5: the CPU meter reports from the worklet, and the WASM engine meets
// cpu.wasm_desktop_realtime_factor (tests/thresholds.toml) in desktop Chromium.
// With FIVEFOLD_WRITE_METRICS=1 the measured factor is written to
// reports/metrics/cpu_wasm.json (machine-dependent: the dev PC). Chromium only (D-045).
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { expect, test } from "@playwright/test";

const root = fileURLToPath(new URL("../../", import.meta.url));

function threshold(): number {
  const toml = readFileSync(`${root}tests/thresholds.toml`, "utf-8");
  const m = toml.match(/wasm_desktop_realtime_factor = \{ min = ([0-9.]+)/);
  if (!m) throw new Error("threshold missing");
  return Number(m[1]);
}

test("CPU meter reports load while playing", async ({ page }) => {
  await page.goto("./");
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

test("WASM engine meets the desktop real-time factor", async ({ page }) => {
  test.setTimeout(120_000);
  await page.goto("./dev/synth.html");
  await expect(page.getByText("Ready.")).toBeVisible();
  const r = await page.evaluate(() => window.fivefold.bench(5, 3));
  console.log(`wasm realtime factor ${r.realtimeFactor.toFixed(2)} (wall ${r.wallSeconds.map((w) => w.toFixed(3)).join(", ")} s)`);
  expect(r.rms).toBeGreaterThan(0.01);
  expect(r.realtimeFactor).toBeGreaterThanOrEqual(threshold());
  if (process.env.FIVEFOLD_WRITE_METRICS === "1") {
    writeFileSync(
      `${root}reports/metrics/cpu_wasm.json`,
      `${JSON.stringify({ "cpu.wasm_desktop_realtime_factor": Number(r.realtimeFactor.toFixed(2)) })}\n`,
    );
  }
});
