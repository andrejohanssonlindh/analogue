// P11.2: knob (and wheel) interaction: vertical drag, fine mode (Shift or two fingers),
// double-click / double-tap for the default, mouse wheel, keyboard, and a value readout
// in physical units on hover or touch. No audio needed.
import { expect, test, type Locator, type Page } from "@playwright/test";

const now = async (l: Locator) => Number(await l.getAttribute("aria-valuenow"));

async function drag(page: Page, l: Locator, dy: number, shift = false) {
  await l.scrollIntoViewIfNeeded();
  const b = (await l.boundingBox())!;
  const x = b.x + b.width / 2;
  const y = b.y + 20;
  await page.mouse.move(x, y);
  if (shift) await page.keyboard.down("Shift");
  await page.mouse.down();
  for (let i = 1; i <= 10; i++) await page.mouse.move(x, y + (dy * i) / 10);
  await page.mouse.up();
  if (shift) await page.keyboard.up("Shift");
}

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("./fivefold/");
});

test("vertical drag: 200 px up covers the full range; Shift drags 10x finer", async ({ page }) => {
  const res = page.locator('[data-control="filter_resonance"]'); // 0..10, default 0
  await drag(page, res, -100);
  expect(await now(res)).toBeCloseTo(5, 1);
  await drag(page, res, 50);
  expect(await now(res)).toBeCloseTo(2.5, 1);
  await drag(page, res, -100, true);
  expect(await now(res)).toBeCloseTo(3.0, 1);
  // Clamped at the ends.
  await drag(page, res, -600);
  expect(await now(res)).toBe(10);
});

test("double-click restores the default", async ({ page }) => {
  const vol = page.locator('[data-control="volume"]'); // default 7
  await drag(page, vol, 60);
  expect(await now(vol)).toBeLessThan(7);
  await vol.dblclick();
  expect(await now(vol)).toBe(7);
});

test("mouse wheel and keyboard adjust in stored steps", async ({ page }) => {
  const cut = page.locator('[data-control="filter_cutoff"]'); // 0..10, 121 levels, default 10
  const step = 10 / 120;
  await cut.hover();
  await page.mouse.wheel(0, 100); // scroll down: lower
  expect(await now(cut)).toBeCloseTo(10 - 2 * step, 4);
  await cut.focus();
  await page.keyboard.press("ArrowDown");
  expect(await now(cut)).toBeCloseTo(10 - 3 * step, 4);
  await page.keyboard.press("PageDown");
  expect(await now(cut)).toBeCloseTo(10 - 13 * step, 4);
  await page.keyboard.press("Home");
  expect(await now(cut)).toBe(0);
  await page.keyboard.press("End");
  expect(await now(cut)).toBe(10);
});

test("hover shows the value in physical units", async ({ page }) => {
  const cut = page.locator('[data-control="filter_cutoff"]');
  const tip = page.locator(".ctl-tip");
  await expect(tip).toBeHidden();
  await cut.hover();
  await expect(tip).toBeVisible();
  await expect(tip).toContainText("Cutoff");
  await expect(tip).toContainText("kHz");
  await page.mouse.move(5, 5);
  await expect(tip).toBeHidden();
});

test("pitch wheel springs back to centre on release; mod wheel stays", async ({ page }) => {
  const pitch = page.locator('[data-control="pitch_wheel"]');
  const mod = page.locator('[data-control="mod_wheel"]');
  await drag(page, pitch, -60);
  expect(await now(pitch)).toBe(0);
  await drag(page, mod, -120);
  expect(await now(mod)).toBeGreaterThan(0.5);
});

test("two-finger drag is fine adjustment (touch)", async ({ page }) => {
  const res = page.locator('[data-control="filter_resonance"]');
  await res.scrollIntoViewIfNeeded();
  const v = await res.evaluate((el) => {
    const b = el.getBoundingClientRect();
    const at = (id: number, type: string, y: number) =>
      el.dispatchEvent(new PointerEvent(type, { pointerId: id, pointerType: "touch", clientX: b.x + 20, clientY: y, bubbles: true, isPrimary: id === 1 }));
    const y = b.y + 20;
    at(1, "pointerdown", y);
    at(2, "pointerdown", y);
    for (let i = 1; i <= 10; i++) {
      at(1, "pointermove", y - i * 10);
      at(2, "pointermove", y - i * 10);
    }
    at(1, "pointerup", y - 100);
    at(2, "pointerup", y - 100);
    return Number(el.getAttribute("aria-valuenow"));
  });
  expect(v).toBeCloseTo(0.5, 1); // 100 px with two fingers: a tenth of 5
});

test.describe("touch", () => {
  test.use({ hasTouch: true });
  test("double-tap restores the default and touch shows the value", async ({ page }) => {
    const vol = page.locator('[data-control="volume"]');
    await page.keyboard.press("Tab"); // no-op focus; keeps the page active
    await vol.focus();
    await page.keyboard.press("Home");
    expect(await now(vol)).toBe(0);
    await vol.scrollIntoViewIfNeeded();
    const b = (await vol.boundingBox())!;
    await page.touchscreen.tap(b.x + b.width / 2, b.y + 20);
    await expect(page.locator(".ctl-tip")).toContainText("Volume");
    await page.touchscreen.tap(b.x + b.width / 2, b.y + 20);
    expect(await now(vol)).toBe(7);
  });
});
