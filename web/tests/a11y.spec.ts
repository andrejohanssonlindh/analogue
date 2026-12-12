// P11.6: accessibility. axe (WCAG 2.1 A/AA rules) finds no violations on the page at
// desktop and mobile sizes, nor with the settings sheet open; every control is reachable
// with Tab, has a role and a label, shows a focus ring, and announces its value in
// physical units (aria-valuetext) or its state (aria-pressed).
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import { CONTROLS } from "../src/instruments/fivefold/controls.generated";

const TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"];

async function violations(page: Page) {
  const r = await new AxeBuilder({ page }).withTags(TAGS).analyze();
  return r.violations.map((v) => `${v.id}: ${v.nodes.length} node(s), e.g. ${v.nodes[0]?.target.join(" ")} — ${v.help}`);
}

for (const vp of [
  { width: 1440, height: 900 },
  { width: 844, height: 390 },
  { width: 390, height: 844 },
]) {
  test(`axe: no violations at ${vp.width}x${vp.height}`, async ({ page }) => {
    await page.setViewportSize(vp);
    await page.goto("./fivefold/");
    expect(await violations(page)).toEqual([]);
  });
}

test("axe: no violations with the extended (arpeggiator) pane shown", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("./fivefold/");
  await page.evaluate(() => localStorage.setItem("fivefold.extended.v1", "true"));
  await page.reload();
  await expect(page.locator('.panel-section[data-section="arp"]')).toBeVisible();
  expect(await violations(page)).toEqual([]);
  await page.evaluate(() => localStorage.clear());
});

test("axe: no violations with the settings sheet open", async ({ page }) => {
  await page.goto("./fivefold/");
  await page.getByRole("button", { name: "Settings" }).click();
  expect(await violations(page)).toEqual([]);
});

test("Tab reaches every panel control, in panel order", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("./fivefold/");
  // Every control, the extended (post-original) pane too (P15.4).
  await page.evaluate(() => localStorage.setItem("fivefold.extended.v1", "true"));
  await page.reload();
  const order = await page.locator(".panel [data-control]").evaluateAll((els) => els.map((e) => (e as HTMLElement).dataset.control!));
  await page.locator(`[data-control="${order[0]}"]`).focus();
  const seen: string[] = [];
  for (let i = 0; i < CONTROLS.length + 5; i++) {
    const id = await page.evaluate(() => (document.activeElement as HTMLElement | null)?.dataset.control);
    if (id && !seen.includes(id)) seen.push(id);
    await page.keyboard.press("Tab");
  }
  expect(seen).toEqual(order);
  expect([...seen].sort()).toEqual(CONTROLS.map((c) => c.id).sort());
});

test("focused controls show a focus ring", async ({ page }) => {
  await page.goto("./fivefold/");
  await page.locator('[data-control="filter_cutoff"]').focus();
  await page.keyboard.press("ArrowDown"); // keyboard modality: :focus-visible applies
  const ring = await page.locator('[data-control="filter_cutoff"]').evaluate((el) => getComputedStyle(el).boxShadow);
  expect(ring).not.toBe("none");
});

test("sliders announce values in physical units; switches their state", async ({ page }) => {
  await page.goto("./fivefold/");
  const cut = page.locator('[data-control="filter_cutoff"]');
  await expect(cut).toHaveAttribute("aria-valuetext", /kHz|Hz/);
  await cut.focus();
  await page.keyboard.press("Home");
  await expect(cut).toHaveAttribute("aria-valuetext", /Hz/);
  await expect(page.locator('[data-control="amp_attack"]')).toHaveAttribute("aria-valuetext", /ms|s/);
  await expect(page.locator('[data-control="volume"]')).toHaveAttribute("aria-valuetext", "70 %");
  for (const c of CONTROLS) {
    const el = page.locator(`[data-control="${c.id}"]`);
    if (c.kind === "knob" || c.kind === "wheel") await expect(el).toHaveAttribute("aria-valuetext", /\S/);
    if (c.kind === "switch") await expect(el).toHaveAttribute("aria-pressed", /true|false/);
  }
});
