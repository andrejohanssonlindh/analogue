// P13.4a: the quality governor's overload rule, against meter reports like those seen
// in CI (D-051). A late quantum at low mean load is the host pausing the audio thread,
// not the engine's cost: lowering quality would not prevent it.
import { expect, test } from "@playwright/test";

type R = { load: number; peak: number };

async function decide(page: import("@playwright/test").Page, reports: R[]): Promise<number> {
  return page.evaluate(async (reports) => {
    const path = "/src/kit/audio/fallback.ts"; // served by the Vite dev server (the page registered Fivefold)
    const { QualityGovernor } = (await import(/* @vite-ignore */ path)) as typeof import("../src/kit/audio/fallback");
    type Settings = import("../src/instruments/fivefold/settings").Settings;
    let s = { quality: 4 } as unknown as Settings;
    const g = new QualityGovernor(
      () => s,
      async (n: Settings) => {
        s = n;
      },
    );
    for (const r of reports) {
      g.observe({ type: "meter", load: r.load, peak: r.peak, quanta: 188 });
      await new Promise((res) => setTimeout(res, 0));
    }
    return (s as { quality: number }).quality;
  }, reports);
}

test.beforeEach(async ({ page }) => {
  await page.goto("./fivefold/");
});

test("late quanta at low mean load (CI runner pauses) do not lower quality", async ({ page }) => {
  // Logged in WebKit CI (run 48839865463): steady 0.17-0.19, one report with peak 1.03.
  expect(await decide(page, [{ load: 0.19, peak: 0.34 }, { load: 0.19, peak: 1.03 }, { load: 0.18, peak: 1.4 }, { load: 0.2, peak: 2.1 }])).toBe(4);
});

test("sustained mean load over budget lowers quality", async ({ page }) => {
  expect(await decide(page, [{ load: 0.8, peak: 0.95 }, { load: 0.82, peak: 0.97 }])).toBe(2);
});

test("late quanta at high mean load lower quality", async ({ page }) => {
  expect(await decide(page, [{ load: 0.55, peak: 1.2 }, { load: 0.6, peak: 1.1 }])).toBe(2);
});

test("one report over budget is not enough", async ({ page }) => {
  expect(await decide(page, [{ load: 0.9, peak: 1.5 }, { load: 0.2, peak: 0.4 }, { load: 0.9, peak: 1.5 }])).toBe(4);
});
