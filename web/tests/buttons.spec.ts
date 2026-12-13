// J6: panel buttons that are parameters: momentary (1 while held, several at once,
// Space/Enter down/up, release on blur, latching on touch when asked), cycling with a
// light row, tri-state (long press → the blinking third state), long-press second
// functions with a keyboard path (Shift+Enter). Test page: web/dev/kit.html (kit only).
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

type Log = [string, number | boolean][];
const log = (page: Page) => page.evaluate(() => (window as unknown as { changes: Log }).changes.splice(0));
const ctl = (page: Page, id: string) => page.locator(`[data-control="${id}"]`);

for (const vp of [
  { name: "desktop", width: 1280, height: 800 },
  { name: "phone", width: 390, height: 844 },
]) {
  test.describe(vp.name, () => {
    test.beforeEach(async ({ page }) => {
      await page.setViewportSize(vp);
      await page.goto("./dev/kit.html");
      await expect(page.locator("#ready")).toHaveText("ready");
    });

    test("momentary: 1 while held by mouse or keys; blur releases", async ({ page }) => {
      const a = ctl(page, "mom_a");
      await a.scrollIntoViewIfNeeded();
      const b = (await a.boundingBox())!;
      await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2);
      await page.mouse.down();
      await expect(a).toHaveAttribute("aria-pressed", "true");
      await page.mouse.up();
      await expect(a).toHaveAttribute("aria-pressed", "false");
      expect(await log(page)).toEqual([["mom_a", 1], ["mom_a", 0]]);
      await a.focus();
      await page.keyboard.down("Space");
      await page.keyboard.down("Space"); // auto-repeat is ignored
      await expect(a).toHaveAttribute("aria-pressed", "true");
      await page.keyboard.up("Space");
      await page.keyboard.down("Enter");
      await ctl(page, "mom_b").focus(); // blur while held
      expect(await log(page)).toEqual([["mom_a", 1], ["mom_a", 0], ["mom_a", 1], ["mom_a", 0]]);
      await page.keyboard.up("Enter");
      expect(await log(page)).toEqual([]);
    });

    test("cycling button steps through its lights; the long press flips its second function", async ({ page }) => {
      const c = ctl(page, "cyc");
      await expect(c.locator(".led-row .led")).toHaveCount(4);
      await expect(c).toHaveAttribute("aria-label", /position 1 of 4/);
      for (const want of [1, 2, 3, 0]) {
        await c.click();
        await expect(c.locator(".led-row .led.on")).toHaveCount(1);
        await expect(c.locator(".led-row .led").nth(want)).toHaveClass(/\bon\b/);
      }
      await expect(c).toHaveAttribute("aria-label", /position 1 of 4/);
      expect(await log(page)).toEqual([["cyc", 1], ["cyc", 2], ["cyc", 3], ["cyc", 0]]);
      // Long press: the second function toggles, the position stays.
      await c.scrollIntoViewIfNeeded();
      const b = (await c.boundingBox())!;
      await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2);
      await page.mouse.down();
      await page.waitForTimeout(800);
      await page.mouse.up();
      expect(await log(page)).toEqual([["cyc_alt", true]]);
      await expect(c).toHaveAttribute("data-hold", "on");
      await expect(c).toHaveAttribute("aria-label", /Alt mode on/);
      // Keyboard path: Shift+Enter.
      await c.focus();
      await page.keyboard.press("Shift+Enter");
      expect(await log(page)).toEqual([["cyc_alt", false]]);
      await expect(c).toHaveAttribute("data-hold", "off");
    });

    test("tri-state: press toggles; long press or Shift+Enter gives the blinking third state", async ({ page }) => {
      const t = ctl(page, "tri");
      await t.click();
      await expect(t).toHaveAttribute("aria-pressed", "true");
      await t.click();
      await expect(t).toHaveAttribute("aria-pressed", "false");
      await t.focus();
      await page.keyboard.press("Shift+Enter");
      await expect(t).toHaveAttribute("aria-pressed", "mixed");
      await expect(t.locator(".led")).toHaveClass(/blink/);
      await t.click(); // from the third state a press turns it off
      await expect(t).toHaveAttribute("aria-pressed", "false");
      const b = (await t.boundingBox())!;
      await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2);
      await page.mouse.down();
      await page.waitForTimeout(800);
      await page.mouse.up(); // the release after a long press is not also a click
      await expect(t).toHaveAttribute("aria-pressed", "mixed");
      expect(await log(page)).toEqual([["tri", 1], ["tri", 0], ["tri", 2], ["tri", 0], ["tri", 2]]);
    });

    test("axe: no violations", async ({ page }) => {
      const r = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"]).analyze();
      expect(r.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(" ")}`)).toEqual([]);
    });
  });
}

test("two pointers hold two momentary buttons at once; a touch latch stays down", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("./dev/kit.html");
  await expect(page.locator("#ready")).toHaveText("ready");
  // Touch pointers as the browser sends them (one id per finger); a real second finger
  // cannot be lifted alone through CDP.
  const touch = (id: string, type: string, pointerId: number) =>
    ctl(page, id).evaluate(
      (el, [type, pointerId]) =>
        el.dispatchEvent(new PointerEvent(type as string, { pointerId: pointerId as number, pointerType: "touch", isPrimary: pointerId === 11, bubbles: true })),
      [type, pointerId],
    );
  await touch("mom_a", "pointerdown", 11);
  await touch("mom_b", "pointerdown", 12);
  await expect(ctl(page, "mom_a")).toHaveAttribute("aria-pressed", "true");
  await expect(ctl(page, "mom_b")).toHaveAttribute("aria-pressed", "true");
  await touch("mom_a", "pointerup", 11);
  await expect(ctl(page, "mom_a")).toHaveAttribute("aria-pressed", "false");
  await expect(ctl(page, "mom_b")).toHaveAttribute("aria-pressed", "true");
  await touch("mom_b", "pointercancel", 12);
  await expect(ctl(page, "mom_b")).toHaveAttribute("aria-pressed", "false");
  // Two fingers on one button: it lets go with the last.
  await touch("mom_a", "pointerdown", 13);
  await touch("mom_a", "pointerdown", 14);
  await touch("mom_a", "pointerup", 13);
  await expect(ctl(page, "mom_a")).toHaveAttribute("aria-pressed", "true");
  await touch("mom_a", "pointerup", 14);
  await expect(ctl(page, "mom_a")).toHaveAttribute("aria-pressed", "false");
  expect(await log(page)).toEqual([["mom_a", 1], ["mom_b", 1], ["mom_a", 0], ["mom_b", 0], ["mom_a", 1], ["mom_a", 0]]);
  // The latching one (SHIFT on touch screens): a tap holds it, the next tap lets go.
  for (const want of ["true", "false"]) {
    await touch("shift", "pointerdown", 15);
    await touch("shift", "pointerup", 15);
    await expect(ctl(page, "shift")).toHaveAttribute("aria-pressed", want);
  }
  expect(await log(page)).toEqual([["shift", 1], ["shift", 0]]);
  // With a mouse it is momentary as usual.
  await ctl(page, "shift").click();
  expect(await log(page)).toEqual([["shift", 1], ["shift", 0]]);
});

// J15: combinations with one mouse. Alt-click holds a button down until the next button
// press ends; right-click holds it until it is clicked again or Escape is pressed.
test("mouse latches: Alt-click holds for the next press, right-click until released", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("./dev/kit.html");
  await expect(page.locator("#ready")).toHaveText("ready");
  const a = ctl(page, "mom_a");
  const b = ctl(page, "mom_b");
  // Alt-click: A stays down while B is pressed, and lets go when B does.
  await a.click({ modifiers: ["Alt"] });
  await expect(a).toHaveAttribute("aria-pressed", "true");
  await expect(a).toHaveAttribute("data-latch", "once");
  await b.click();
  await expect(a).toHaveAttribute("aria-pressed", "false");
  await expect(a).not.toHaveAttribute("data-latch");
  expect(await log(page)).toEqual([["mom_a", 1], ["mom_b", 1], ["mom_b", 0], ["mom_a", 0]]);
  // A second Alt-click lets go without a press of another button.
  await a.click({ modifiers: ["Alt"] });
  await a.click({ modifiers: ["Alt"] });
  expect(await log(page)).toEqual([["mom_a", 1], ["mom_a", 0]]);
  // A cycling button's press ends it too, as does a button pressed from outside the panel.
  await a.click({ modifiers: ["Alt"] });
  await ctl(page, "cyc").click();
  expect(await log(page)).toEqual([["mom_a", 1], ["cyc", 1], ["mom_a", 0]]);
  await a.click({ modifiers: ["Alt"] });
  await page.evaluate(() => {
    const p = (window as unknown as { kitPanel: { set(id: string, v: number, n: boolean): void } }).kitPanel;
    p.set("mom_b", 1, true);
    p.set("mom_b", 0, true);
  });
  expect(await log(page)).toEqual([["mom_a", 1], ["mom_b", 1], ["mom_b", 0], ["mom_a", 0]]);
  // Right-click: A stays down through several presses of B, until right-clicked again.
  await a.click({ button: "right" });
  await expect(a).toHaveAttribute("data-latch", "hold");
  await b.click();
  await b.click();
  await expect(a).toHaveAttribute("aria-pressed", "true");
  await a.click({ button: "right" });
  await expect(a).toHaveAttribute("aria-pressed", "false");
  expect(await log(page)).toEqual([["mom_a", 1], ["mom_b", 1], ["mom_b", 0], ["mom_b", 1], ["mom_b", 0], ["mom_a", 0]]);
  // A plain click on a held button lets it go at the end of that click; Escape lets all go.
  await a.click({ button: "right" });
  await a.click();
  expect(await log(page)).toEqual([["mom_a", 1], ["mom_a", 0]]);
  await a.click({ button: "right" });
  await b.click({ modifiers: ["Alt"] });
  await page.keyboard.press("Escape");
  await expect(a).toHaveAttribute("aria-pressed", "false");
  await expect(b).toHaveAttribute("aria-pressed", "false");
  expect((await log(page)).sort()).toEqual([["mom_a", 0], ["mom_a", 1], ["mom_b", 0], ["mom_b", 1]]);
  // No browser menu over a button that a right-click holds.
  const shown = await a.evaluate((el) => el.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true })));
  expect(shown).toBe(false);
});
