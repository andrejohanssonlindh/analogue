// R2b: one worklet hosting two engines; a cable between them (block-rate CV, D-085).
import { expect, test } from "@playwright/test";

type Run = { rms: number; run: [number, number] };
const render = (page: import("@playwright/test").Page, cable: string) =>
  page.evaluate((c) => (window as unknown as { hostRender(c: string): Promise<Run> }).hostRender(c), cable);

test("a cable from one engine's TRIGGER out to another's TRIGGER in plays the second", async ({ page }) => {
  await page.goto("./dev/host.html");
  await expect(page.locator("#ready")).toHaveText("ready");
  const none = await render(page, "none");
  const on = await render(page, "on");
  const removed = await render(page, "removed");
  // Events and read-back are per engine: only engine 0 runs.
  expect(on.run).toEqual([1, 0]);
  expect(none.rms).toBeLessThan(1e-4);
  expect(on.rms).toBeGreaterThan(0.01);
  expect(removed.rms).toBeLessThan(1e-4);
});
