// J8: a patch-bay jack that takes no cable (the original's MIDI IN), drawn with its light;
// cables are refused by drag, tap and keyboard. Kit test page web/dev/kit.html.
import { expect, test, type Page } from "@playwright/test";

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto("./dev/kit.html");
  await expect(page.locator("#ready")).toHaveText("ready");
});

const cables = (page: Page) => page.evaluate(() => (window as unknown as { bay: { get(): object } }).bay.get());
const jack = (page: Page, id: string) => page.locator(`#kit-bay [data-jack="${id}"]`);
const midi = (page: Page) => page.locator('#kit-bay [data-fixed-jack="in_midi"]');

test("drawn with its light and announced, not a button", async ({ page }) => {
  await expect(midi(page)).toHaveAttribute("role", "img");
  await expect(midi(page)).toHaveAttribute("aria-label", /MIDI in, no cable: light off/);
  expect(await midi(page).evaluate((e) => e.tabIndex)).toBe(-1);
  await page.evaluate(() => (window as unknown as { bay: { light(id: string, on: boolean): void } }).bay.light("in_midi", true));
  await expect(midi(page)).toHaveAttribute("aria-label", /light on/);
  await expect(midi(page).locator(".pb-light")).toHaveClass(/\bon\b/);
});

test("refuses a cable by drag", async ({ page }) => {
  const a = (await jack(page, "out_a").boundingBox())!;
  const m = (await midi(page).boundingBox())!;
  await page.mouse.move(a.x + a.width / 2, a.y + a.height / 2);
  await page.mouse.down();
  for (let i = 1; i <= 8; i++) await page.mouse.move(a.x + ((m.x - a.x) * i) / 8 + m.width / 2, a.y + ((m.y - a.y) * i) / 8 + m.height / 2);
  await page.mouse.up();
  expect(await cables(page)).toEqual({});
  // A real input still takes one.
  await jack(page, "out_a").click();
  await jack(page, "in_b").click();
  expect(await cables(page)).toEqual({ in_b: "out_a" });
});

test("refuses a cable by tap and keyboard, and from a program", async ({ page }) => {
  await jack(page, "out_a").click();
  await midi(page).click({ force: true });
  expect(await cables(page)).toEqual({});
  // The keyboard never reaches it: Tab goes from the last real jack past it.
  await jack(page, "out_a").focus();
  for (let i = 0; i < 4; i++) {
    await page.keyboard.press("Tab");
    expect(await page.evaluate(() => (document.activeElement as HTMLElement | null)?.dataset.fixedJack)).toBeUndefined();
  }
  await page.evaluate(() => (window as unknown as { bay: { set(c: object): void } }).bay.set({ in_midi: "out_a", in_b: "out_a" }));
  expect(await cables(page)).toEqual({ in_b: "out_a" });
});
