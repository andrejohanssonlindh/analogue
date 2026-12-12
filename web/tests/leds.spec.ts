// J7: kit/ui/leds.ts, rows of lights from indicator values, on the kit test page
// (web/dev/kit.html). Kettle's step lights run on it too (kettle.spec, kettle-audio.spec).
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

test.beforeEach(async ({ page }) => {
  await page.goto("./dev/kit.html");
  await expect(page.locator("#ready")).toHaveText("ready");
});

type States = string[];
const show = (page: Page, row: string, v: number) =>
  page.evaluate(([row, v]) => {
    const rows = (window as unknown as { leds: Record<string, { show(v: number): void; states(): string[] }> }).leds;
    rows[row as string].show(v as number);
    return rows[row as string].states();
  }, [row, v] as const) as Promise<States>;

// Indicator code -> the lights' states, per mode.
const TABLE: [string, number, States][] = [
  // index: one light at the value; negative or NaN: none.
  ["index", 2, ["off", "off", "on", "off"]],
  ["index", -1, ["off", "off", "off", "off"]],
  ["index", NaN, ["off", "off", "off", "off"]],
  ["index", 9, ["off", "off", "off", "off"]],
  // span: head (low byte) bright, the first `length` (next byte) lights "in".
  ["span", 1 + 3 * 256, ["in", "on", "in", "off"]],
  ["span", 3 + 2 * 256, ["in", "in", "off", "on"]],
  ["span", -1, ["off", "off", "off", "off"]],
  // bits: 3 bits a light, colour 0-3 and a blink bit; light 0 in the lowest bits.
  ["bits", 1 | (2 << 3) | ((3 | 4) << 6), ["c1", "c2", "c3 blink", "off"]],
  ["bits", 4 << 9, ["off", "off", "off", "off blink"]],
];

for (const [mode, v, want] of TABLE) {
  test(`${mode} ${v} -> ${want.join(", ")}`, async ({ page }) => {
    expect(await show(page, mode, v)).toEqual(want);
  });
}

test("each light announces its state; clickable lights toggle", async ({ page }) => {
  await show(page, "index", 1);
  const lights = page.locator('[data-leds="index"] .kit-led');
  await expect(lights).toHaveCount(4);
  await expect(lights.nth(1)).toHaveAttribute("aria-label", "Step 2: on");
  await expect(lights.nth(0)).toHaveAttribute("aria-label", "Step 1: off");
  await show(page, "bits", 2 | 4);
  await expect(page.locator('[data-leds="bits"] .kit-led').first()).toHaveAttribute("aria-label", "Light 1: green, blinking");
  // A clickable row: lights are toggle buttons that report the light clicked.
  const t = page.locator('[data-leds="toggle"] .kit-led');
  await expect(t.first()).toHaveAttribute("aria-pressed", "false");
  await t.nth(2).click();
  expect(await page.evaluate(() => (window as unknown as { ledClicks: number[] }).ledClicks)).toEqual([2]);
  const r = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"]).analyze();
  expect(r.violations.map((v) => v.id)).toEqual([]);
});

test("colours are CSS variables", async ({ page }) => {
  await show(page, "bits", 1);
  const bg = () => page.locator('[data-leds="bits"] .kit-led').first().evaluate((e) => getComputedStyle(e).backgroundColor);
  const before = await bg();
  await page.evaluate(() => document.documentElement.style.setProperty("--led-c1", "rgb(1, 2, 3)"));
  expect(await bg()).toBe("rgb(1, 2, 3)");
  expect(before).not.toBe("rgb(1, 2, 3)");
});
