// DK8.14: the desk clock runs the instruments that follow it. Two Kettles, the first on the
// desk clock: the desk's PLAY starts it and STOP stops it; the second keeps its own clock
// (stopped). Audio: Chromium (WebKit in CI).
import { expect, test } from "@playwright/test";

type Mod = { synth?: { indicators: readonly number[] } };
type W = { desk: { slots: Mod[] } };
const running = (page: import("@playwright/test").Page, k: number) =>
  page.evaluate((i) => (window as unknown as W).desk.slots[i].synth?.indicators[1] ?? -1, k);
const step = (page: import("@playwright/test").Page, k: number) =>
  page.evaluate((i) => (window as unknown as W).desk.slots[i].synth?.indicators[0] ?? -1, k);

test("a Kettle on the desk clock starts and stops with the desk's PLAY; the other keeps its own", async ({ page }) => {
  await page.setViewportSize({ width: 2000, height: 1200 });
  await page.goto("./");
  await page.evaluate(() => {
    localStorage.clear();
    const it = (slot: number, x: number, clock?: string) => ({ slot, kind: "kettle", x, y: 0, midi: "off", theme: "desk", ...(clock ? { clock } : {}) });
    localStorage.setItem("desk.v1", JSON.stringify({ v: 2, items: [it(0, 0, "desk"), it(1, 1000)], theme: "black" }));
    localStorage.setItem("desk.tempo.v1", JSON.stringify({ bpm: 240, source: "internal" }));
  });
  await page.goto("./desk/");
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await expect.poll(() => page.evaluate(() => [0, 1].every((k) => !!(window as unknown as W).desk.slots[k]?.synth)), { timeout: 10_000 }).toBe(true);
  await expect.poll(() => running(page, 0)).toBe(0);
  await page.getByRole("button", { name: "Play", exact: true }).click();
  await expect.poll(() => running(page, 0), { timeout: 5000 }).toBe(1);
  // It steps on the desk clock.
  const seen = new Set<number>();
  await expect.poll(async () => (seen.add(await step(page, 0)), seen.size), { timeout: 5000 }).toBeGreaterThan(2);
  // The other reports once it has (its first report may come late in WebKit), and stays stopped.
  await expect.poll(() => running(page, 1), { timeout: 5000 }).not.toBe(-1);
  expect(await running(page, 1)).toBe(0);
  await page.getByRole("button", { name: "Stop", exact: true }).click();
  await expect.poll(() => running(page, 0), { timeout: 5000 }).toBe(0);
});
