// P15.4: Settings → Extended features (D-053). Off by default: the panel is the rev3's.
// On: the Arpeggiator pane appears (and its page in the mobile section strip); off again
// hides it and turns the arp off. No audio needed (the engine side: arp-audio.spec.ts).
import { expect, test, type Page } from "@playwright/test";

const arp = (page: Page) => page.locator('.panel-section[data-section="arp"]');
const sheet = (page: Page) => page.getByRole("dialog", { name: "Settings" });

async function setExtended(page: Page, on: boolean) {
  await page.getByRole("button", { name: "Settings" }).click();
  const box = sheet(page).getByLabel("Extended features");
  if (on) await box.check();
  else await box.uncheck();
  await sheet(page).getByRole("button", { name: "Done" }).click();
}

test.beforeEach(async ({ page }) => {
  await page.goto("./fivefold/");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
});

test("the arpeggiator is hidden until Extended features is on, and stays on after a reload", async ({ page }) => {
  await expect(arp(page)).toBeHidden();
  await page.getByRole("button", { name: "Settings" }).click();
  await expect(sheet(page).getByLabel("Extended features")).not.toBeChecked();
  await sheet(page).getByRole("button", { name: "Done" }).click();
  await setExtended(page, true);
  await expect(arp(page)).toBeVisible();
  await expect(arp(page).getByRole("heading")).toHaveText("Arpeggiator");
  for (const id of ["arp_on", "arp_pattern", "arp_octaves", "arp_tempo", "arp_division", "arp_gate", "arp_swing", "arp_latch"]) {
    await expect(page.locator(`[data-control="${id}"]`)).toBeVisible();
  }
  await page.reload();
  await expect(arp(page)).toBeVisible();
});

test("turning Extended features off hides the pane and turns the arp off", async ({ page }) => {
  await setExtended(page, true);
  await page.locator('[data-control="arp_on"]').click();
  expect(await page.evaluate(() => window.fivefoldPanel.get("arp_on"))).toBe(true);
  await setExtended(page, false);
  await expect(arp(page)).toBeHidden();
  expect(await page.evaluate(() => window.fivefoldPanel.get("arp_on"))).toBe(false);
});

test("arp readouts name the pattern, division, tempo and range", async ({ page }) => {
  await setExtended(page, true);
  const pattern = page.locator('[data-control="arp_pattern"]');
  await expect(pattern).toHaveAttribute("aria-valuetext", "Up");
  const names = [];
  await pattern.focus();
  for (let i = 0; i < 13; i++) {
    names.push(await pattern.getAttribute("aria-valuetext"));
    await page.keyboard.press("ArrowUp");
  }
  expect(names).toEqual([
    "Up", "Down", "Up-Down", "Up-Down incl.", "Down-Up", "As played", "Random", "Random walk",
    "Converge", "Diverge", "Thumb", "Pinky", "Chord",
  ]);
  const div = page.locator('[data-control="arp_division"]');
  await expect(div).toHaveAttribute("aria-valuetext", "1/16");
  await div.focus();
  await page.keyboard.press("ArrowDown");
  await expect(div).toHaveAttribute("aria-valuetext", "1/8T");
  await expect(page.locator('[data-control="arp_tempo"]')).toHaveAttribute("aria-valuetext", "120 BPM");
  await expect(page.locator('[data-control="arp_octaves"]')).toHaveAttribute("aria-valuetext", "1 oct");
  await expect(page.locator('[data-control="arp_gate"]')).toHaveAttribute("aria-valuetext", "50 %");
  await expect(page.locator('[data-control="arp_swing"]')).toHaveAttribute("aria-valuetext", "50 %");
});

test("mobile: the section strip gets an Arpeggiator page only when unlocked", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  const tab = page.locator(".panel-nav").getByRole("button", { name: "Arpeggiator" });
  await expect(tab).toBeHidden();
  await setExtended(page, true);
  await expect(tab).toBeVisible();
  await tab.click();
  await expect(page.locator('[data-control="arp_on"]')).toBeInViewport();
});
