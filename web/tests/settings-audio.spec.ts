// P11.4: settings and Retune reach the engine (read back through the debug hook,
// Synth.debug()). Needs Web Audio: Chromium locally, WebKit in CI (D-045).
import { expect, test, type Page } from "@playwright/test";

async function start(page: Page) {
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running", { timeout: 15_000 });
}

const engineSettings = (page: Page) => page.evaluate(async () => (await window.fivefoldRuntime.synth!.debug()).settings);

test.beforeEach(async ({ page }) => {
  await page.goto("./fivefold/");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
});

test("settings stored before starting are applied when audio starts", async ({ page }) => {
  await page.getByRole("button", { name: "Settings" }).click();
  const sheet = page.getByRole("dialog", { name: "Settings" });
  await sheet.getByLabel("Voices").selectOption("3");
  await sheet.getByLabel("Tuning reference").fill("415");
  await sheet.getByLabel("Tuning reference").blur();
  await page.keyboard.press("Escape");
  await page.reload();
  await start(page);
  const s = await engineSettings(page);
  expect(s.voices).toBe(3);
  expect(s.a4Hz).toBe(415);
});

test("every setting changed in the sheet reaches the engine", async ({ page }) => {
  await start(page);
  expect(await engineSettings(page)).toEqual({ voices: 5, slop: 1, quality: 4, stepped: false, a4Hz: 440, velocity: false, midiChannel: 0 });
  await page.getByRole("button", { name: "Settings" }).click();
  const sheet = page.getByRole("dialog", { name: "Settings" });
  await sheet.getByLabel("Voices").selectOption("10");
  await sheet.getByLabel("Analog imperfection").fill("0.25");
  await sheet.getByLabel("Filter quality").selectOption("2");
  await sheet.getByLabel("Knob mode").selectOption("stepped");
  await sheet.getByLabel("Tuning reference").fill("452.5");
  await sheet.getByLabel("Tuning reference").blur();
  await sheet.getByLabel("MIDI channel").selectOption("16");
  await sheet.getByLabel("Velocity").check();
  await expect
    .poll(() => engineSettings(page))
    .toEqual({ voices: 10, slop: 0.25, quality: 2, stepped: true, a4Hz: 452.5, velocity: true, midiChannel: 16 });
});

test("Retune reaches the engine: held notes are released while it tunes", async ({ page }) => {
  await start(page);
  const level = () =>
    page.evaluate(async () => {
      let peak = 0;
      for (let i = 0; i < 8; i++) {
        peak = Math.max(peak, window.fivefoldRuntime.level());
        await new Promise((r) => setTimeout(r, 25));
      }
      return peak;
    });
  await page.evaluate(() => window.fivefoldRuntime.synth!.noteOn(57, 100));
  await page.waitForTimeout(300);
  expect(await level()).toBeGreaterThan(0.01);
  await page.getByRole("button", { name: /Retune/ }).click();
  await page.waitForTimeout(300);
  expect(await level()).toBeLessThan(1e-3);
});
