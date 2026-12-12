// P15.4: the arpeggiator in the browser (D-053). With the arp on, held keys play one
// note at a time on the step grid; switching it off plays the held keys again. Needs Web
// Audio: Chromium locally, WebKit in CI (D-045).
import { expect, test, type Page } from "@playwright/test";

async function start(page: Page) {
  await page.goto("./fivefold/");
  await page.evaluate(() => {
    localStorage.clear();
    localStorage.setItem("fivefold.extended.v1", "true");
  });
  await page.reload();
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running", { timeout: 15_000 });
}

const engine = (page: Page) => page.evaluate(async () => (await window.fivefoldRuntime.synth!.debug()).values);

/** Output level every 20 ms for `ms`. */
const levels = (page: Page, ms: number) =>
  page.evaluate(async (ms) => {
    const out: number[] = [];
    const t0 = performance.now();
    while (performance.now() - t0 < ms) {
      out.push(window.fivefoldRuntime.level());
      await new Promise((r) => setTimeout(r, 20));
    }
    return out;
  }, ms);

test("the arp plays held keys in steps and hands them back when switched off", async ({ page }) => {
  await start(page);
  // Slow and short: 60 BPM quarter notes, 25 % gate, so the level drops between steps.
  await page.evaluate(() => {
    const p = window.fivefoldPanel;
    p.set("arp_tempo", 60, true);
    p.set("arp_division", 0, true);
    p.set("arp_gate", 25, true);
    p.set("arp_on", true, true);
  });
  await expect.poll(async () => (await engine(page)).arp_on).toBe(1);
  expect((await engine(page)).arp_tempo).toBe(60);
  await page.locator("body").click({ position: { x: 1, y: 1 } });
  await page.keyboard.down("a");
  await page.keyboard.down("g");
  const on = await levels(page, 2600);
  const peak = Math.max(...on);
  expect(peak).toBeGreaterThan(0.01);
  // Gaps between the steps: the level falls well below the peak at times.
  expect(Math.min(...on.slice(5))).toBeLessThan(peak * 0.2);
  await page.evaluate(() => window.fivefoldPanel.set("arp_on", false, true));
  await expect.poll(async () => (await engine(page)).arp_on).toBe(0);
  const held = await levels(page, 1200);
  // Held keys sound continuously again (the init patch sustains).
  expect(Math.min(...held.slice(10))).toBeGreaterThan(0.005);
  await page.keyboard.up("a");
  await page.keyboard.up("g");
});
