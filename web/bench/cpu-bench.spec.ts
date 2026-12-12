// P10.5: the WASM engine meets cpu.wasm_desktop_realtime_factor (tests/thresholds.toml)
// in desktop Chromium. A throughput measurement, so it runs in its own Playwright
// invocation with nothing else running (playwright.cpu.config.ts, check.py step web-cpu,
// D-055). With FIVEFOLD_WRITE_METRICS=1 the measured factor is written to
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
