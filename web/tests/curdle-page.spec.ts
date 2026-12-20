// CU1.4: the Curdle page with audio. A held note curdles: the dish's order readout for
// voice 1 climbs past 80 % and the output is above −40 dBFS; with COUPLE at zero the same
// note stays a cloud (order under 40 %). The voices setting turns the unused rings off.
import { expect, test, type Page } from "@playwright/test";

type W = {
  curdleRuntime: { level(): number };
  curdleInput: { router: { on(n: number, v: number, s: string): void; off(n: number, s: string): void } };
  curdlePanel: { set(id: string, v: number, notify?: boolean): void };
};

async function start(page: Page) {
  await page.addInitScript(() => localStorage.clear());
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("./curdle/");
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running", { timeout: 15_000 });
}

const order = async (page: Page) => {
  const t = (await page.locator('.dish-order[data-voice="1"]').textContent()) ?? "";
  return /%/.test(t) ? parseInt(t, 10) : -1;
};
const note = (page: Page, on: boolean) =>
  page.evaluate((on) => {
    const r = (window as unknown as W).curdleInput.router;
    if (on) r.on(57, 110, "test");
    else r.off(57, "test");
  }, on);

test("a held note curdles: the order readout climbs and the output sounds", async ({ page }) => {
  await start(page);
  await expect(page.locator(".dish canvas")).toBeVisible();
  await note(page, true);
  await expect.poll(() => order(page), { timeout: 10_000 }).toBeGreaterThan(80);
  const level = await page.evaluate(() => (window as unknown as W).curdleRuntime.level());
  expect(20 * Math.log10(level)).toBeGreaterThan(-40);
  await note(page, false);
});

test("with COUPLE at zero the note stays a cloud", async ({ page }) => {
  await start(page);
  await page.evaluate(() => (window as unknown as W).curdlePanel.set("couple", 0, true));
  await note(page, true);
  await page.waitForTimeout(2500);
  const seen: number[] = [];
  for (let i = 0; i < 6; i++) {
    seen.push(await order(page));
    await page.waitForTimeout(300);
  }
  expect(Math.max(...seen)).toBeGreaterThanOrEqual(0);
  expect(Math.max(...seen)).toBeLessThan(40);
});

test("the voices setting turns the unused rings off", async ({ page }) => {
  await start(page);
  await page.getByRole("button", { name: "Settings" }).click();
  await page.getByRole("dialog").getByLabel("Voices").selectOption("2");
  await page.keyboard.press("Escape");
  await note(page, true);
  for (const v of ["3", "4"]) await expect(page.locator(`.dish-order[data-voice="${v}"]`)).toHaveText("off");
  await expect.poll(() => order(page), { timeout: 10_000 }).toBeGreaterThan(80);
  await note(page, false);
});
