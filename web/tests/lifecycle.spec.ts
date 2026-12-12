// P10.3: audio context lifecycle. Starting needs a gesture; the engine plays at 44.1,
// 48 and 96 kHz in a real (not offline) AudioContext; it resumes after a suspend and
// after the page was hidden. Chromium only: Playwright's WebKit on Windows has no Web
// Audio (D-045).
import { expect, test, type Page } from "@playwright/test";

async function startAt(page: Page, rate: number) {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.goto(`./fivefold/?rate=${rate}`);
  const status = page.locator("#audio-status");
  await expect(status).toHaveText("Audio: off");
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(status).toHaveAttribute("data-state", "running", { timeout: 15_000 });
  return { status, errors };
}

async function playAndMeasure(page: Page): Promise<number> {
  return page.evaluate(async () => {
    const rt = window.fivefoldRuntime;
    rt.synth!.noteOn(57, 100);
    await new Promise((r) => setTimeout(r, 400));
    let peak = 0;
    for (let i = 0; i < 10; i++) {
      peak = Math.max(peak, rt.level());
      await new Promise((r) => setTimeout(r, 30));
    }
    return peak;
  });
}

for (const rate of [44_100, 48_000, 96_000]) {
  test(`engine plays in a running context at ${rate / 1000} kHz`, async ({ page }) => {
    const { status, errors } = await startAt(page, rate);
    await expect(status).toContainText(`${rate / 1000} kHz`);
    expect(await page.evaluate(() => window.fivefoldRuntime.ctx!.sampleRate)).toBe(rate);
    expect(await playAndMeasure(page)).toBeGreaterThan(0.01);
    expect(errors).toEqual([]);
  });
}

test("context does not start without a gesture", async ({ page }) => {
  await page.goto("./fivefold/");
  await page.waitForTimeout(300);
  expect(await page.evaluate(() => window.fivefoldRuntime.ctx)).toBeUndefined();
  await expect(page.locator("#audio-status")).toHaveText("Audio: off");
});

test("resumes after suspend and after the page was hidden", async ({ page }) => {
  const { status } = await startAt(page, 48_000);
  await page.evaluate(() => window.fivefoldRuntime.suspend());
  await expect(status).toHaveAttribute("data-state", "suspended");
  // A later gesture resumes.
  await page.locator("h1").click();
  await expect(status).toHaveAttribute("data-state", "running");
  // Hidden, then visible again: resumes on visibilitychange.
  await page.evaluate(async () => {
    await window.fivefoldRuntime.ctx!.suspend();
    Object.defineProperty(document, "visibilityState", { value: "visible", configurable: true });
    document.dispatchEvent(new Event("visibilitychange"));
  });
  await expect(status).toHaveAttribute("data-state", "running");
  expect(await playAndMeasure(page)).toBeGreaterThan(0.01);
});
