// DK8.12: the desk's Settings: the computer keyboard's keys (the same store as the
// instrument pages, P14.6) and knob values (a bubble while pointed at or turned, or the
// values under every instrument's knobs). DK8.13: the bubble sits on its knob at its
// own size whatever the desk's zoom.
import { expect, test, type Page } from "@playwright/test";
import { deskJson } from "./support/desk";

const sheet = (page: Page) => page.getByRole("dialog", { name: "Settings" });
const key = (page: Page, i: number) => sheet(page).locator(`.keymap-key[data-slot="${i}"]`);
const held = (page: Page) => page.evaluate(() => window.desk.keys.held());
const slot = (page: Page, i: number) => page.locator(`.slot[data-slot="${i}"]`);

async function start(page: Page, slots: (string | null)[]): Promise<void> {
  await page.setViewportSize({ width: 2400, height: 1300 });
  await page.goto("./desk/");
  await page.evaluate((v) => {
    localStorage.clear();
    localStorage.setItem("desk.v1", v);
  }, deskJson(slots));
  await page.reload();
}

async function openSheet(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Settings", exact: true }).click();
  await expect(sheet(page)).toBeVisible();
}

test("DK8.12: a learned key plays the desk's instrument at once and after a reload", async ({ page }) => {
  await start(page, ["kettle", null, null, null]);
  await openSheet(page);
  await expect(sheet(page).locator(".keymap-key")).toHaveCount(19);
  await key(page, 0).click();
  await page.keyboard.press("q");
  await expect(key(page, 0)).toContainText("Q");
  await sheet(page).getByRole("button", { name: "Done" }).click();
  await expect(sheet(page)).toBeHidden();
  await page.locator("body").click({ position: { x: 5, y: 300 } });
  await page.keyboard.down("q");
  expect(await held(page)).toEqual([48]);
  await page.keyboard.up("q");
  await page.reload();
  await openSheet(page);
  await expect(key(page, 0)).toContainText("Q");
  // The instrument pages share the keys.
  await page.goto("./kettle/");
  await page.getByRole("button", { name: "Settings", exact: true }).click();
  await expect(key(page, 0)).toContainText("Q");
});

test("DK8.12: knob values under every instrument's knobs, or in a bubble; kept; new items follow", async ({ page }) => {
  await start(page, ["kettle", "colander", null, null]);
  const off = (i: number) => slot(page, i).locator(".panel").first().evaluate((p) => p.classList.contains("values-off"));
  expect([await off(0), await off(1)]).toEqual([true, true]);
  await openSheet(page);
  const values = sheet(page).getByLabel("Knob values");
  await expect(values).toHaveValue("touch");
  await values.selectOption("always");
  expect([await off(0), await off(1)]).toEqual([false, false]);
  await sheet(page).getByRole("button", { name: "Done" }).click();
  await page.reload();
  expect([await off(0), await off(1)]).toEqual([false, false]);
  await page.evaluate(() => window.desk.add("skillet"));
  expect(await off(2)).toBe(false);
  await openSheet(page);
  await sheet(page).getByLabel("Knob values").selectOption("touch");
  expect([await off(0), await off(1), await off(2)]).toEqual([true, true, true]);
});

test("DK8.13: the value bubble sits above its knob at its own size, zoomed out or in", async ({ page }) => {
  await start(page, ["kettle", null, null, null]);
  for (const zoom of [0.5, 1.5]) {
    await page.evaluate((z) => window.desk.view.set({ x: 20, y: 120, zoom: z }), zoom);
    const knob = slot(page, 0).locator('[data-control="vco_decay"]');
    await knob.hover();
    const tip = page.locator(".ctl-tip:not([hidden])");
    await expect(tip).toHaveCount(1);
    await expect(tip).toContainText("Decay");
    const k = (await knob.boundingBox())!;
    const t = (await tip.boundingBox())!;
    expect(Math.abs(t.x + t.width / 2 - (k.x + k.width / 2)), `centred at zoom ${zoom}`).toBeLessThan(2);
    expect(t.y + t.height, `above at zoom ${zoom}`).toBeLessThanOrEqual(k.y);
    expect(k.y - (t.y + t.height), `close at zoom ${zoom}`).toBeLessThan(12);
    expect(t.height, `readable at zoom ${zoom}`).toBeGreaterThan(16);
    expect(t.height, `not blown up at zoom ${zoom}`).toBeLessThan(26);
    await page.mouse.move(2, 2);
    await expect(tip).toHaveCount(0);
  }
});
