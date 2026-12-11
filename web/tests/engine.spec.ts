// P10.2: the WASM engine plays through the AudioWorklet in both event modes.
// Offline rendering (OfflineAudioContext) so the output can be measured.
import { expect, test } from "@playwright/test";

async function ready(page: import("@playwright/test").Page, path = "./dev/synth.html") {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("console", (m) => {
    if (m.type() === "error") errors.push(m.text());
  });
  const res = await page.goto(path);
  expect(res?.status()).toBe(200);
  await expect(page.getByText("Ready.")).toBeVisible();
  return errors;
}

for (const mode of ["sab", "message"] as const) {
  test(`tone plays through the worklet in ${mode} mode`, async ({ page }) => {
    const errors = await ready(page);
    const r = await page.evaluate((m) => window.fivefold.render({ mode: m, seconds: 0.6 }), mode);
    expect(r.mode).toBe(mode);
    expect(r.finite).toBe(true);
    expect(r.rms).toBeGreaterThan(0.01);
    expect(r.peak).toBeLessThan(1.0);
    expect(errors).toEqual([]);
  });
}

test("both modes render the same audio", async ({ page }) => {
  await ready(page);
  const [a, b] = await page.evaluate(async () => [
    await window.fivefold.render({ mode: "sab", seconds: 0.3, keepSamples: true }),
    await window.fivefold.render({ mode: "message", seconds: 0.3, keepSamples: true }),
  ]);
  let d = 0;
  for (let i = 0; i < a.samples!.length; i++) d = Math.max(d, Math.abs(a.samples![i] - b.samples![i]));
  expect(d).toBe(0);
});

test("a control set through the ring changes the sound", async ({ page }) => {
  await ready(page);
  const [open, closed] = await page.evaluate(async () => [
    await window.fivefold.render({ mode: "auto", seconds: 0.5 }),
    await window.fivefold.render({ mode: "auto", seconds: 0.5, params: { volume: 0 } }),
  ]);
  expect(open.rms).toBeGreaterThan(0.01);
  expect(closed.rms).toBeLessThan(open.rms * 0.1);
});
