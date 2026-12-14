// DK4.1: FRAY on the desk, its own face: the pedal look with its section titles, lamps by
// CHANCE, a display (what gets in, the delay heard, GLITCH and DISSOLVE in words, the
// seed) and DICE / UNDO, which set the hidden SEED control: kept over a reload like any
// control.
import { expect, test, type Page } from "@playwright/test";

type W = { desk: { view: { set(v: object): void } } };

async function addFray(page: Page) {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
  await page.locator("details.desk-add > summary").click();
  await page.getByRole("button", { name: "Add Fray" }).click();
  await page.evaluate(() => (window as unknown as W).desk.view.set({ x: 10, y: 10, zoom: 1 }));
  return page.locator(".desk-item").filter({ has: page.getByRole("heading", { name: /^Fray \d+$/ }) }).locator(".panel.look-pedal");
}

/** DICE's next seed (web/src/pedals/fray-face.ts nextSeed), for the expected text. */
function nextSeed(s: number): number {
  let z = (Math.round(s) + 0x9e3779b9) >>> 0;
  z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0;
  z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0;
  z = (z ^ (z >>> 16)) & 0xffffff;
  return z === Math.round(s) ? (z + 1) & 0xffffff : z;
}
const seedLine = (s: number, rest = "dice keep rolling") => `seed ${String(s).padStart(8, "0")}  ${rest}`;

test("FRAY's face: plate, sections, lamps, the display, and FXboard's controls", async ({ page }) => {
  const panel = await addFray(page);
  await expect(panel.locator(".pedal-name")).toHaveText("Fray");
  await expect(panel.locator(".pedal-tagline")).toHaveText("chance glitch delay");
  expect(await panel.evaluate((el) => getComputedStyle(el).backgroundColor)).toBe("rgb(111, 95, 134)");
  await expect(panel.locator('[data-control="chance"]')).toHaveClass(/\bbig\b/);
  for (const h of ["Glitch delay", "Modulation", "Dissolve · tone · mix"]) await expect(panel.getByRole("heading", { name: h })).toBeVisible();
  const knobs: [string, string[]][] = [
    ["Fray", ["Chance"]],
    ["Glitch delay", ["Time", "Smear", "Glitch", "Div", "Repeat"]],
    ["Modulation", ["Rate", "Depth", "Width", "Rate ×", "Shape"]],
    ["Dissolve · tone · mix", ["Dissolve", "Filter", "Mix"]],
  ];
  for (const [sec, cs] of knobs) for (const c of cs) await expect(panel.getByRole("slider", { name: `${sec} ${c}`, exact: true })).toBeVisible();
  const switches = [["Glitch delay Sync", true], ["Modulation Vibrato", false], ["Dissolve · tone · mix High-pass", false], ["Dissolve · tone · mix Mix all", false], ["Fray Bypass", false]] as const;
  for (const [c, on] of switches) await expect(panel.getByRole("button", { name: c, exact: true })).toHaveAttribute("aria-pressed", String(on));
  // SEED and PREV have no control on the face.
  await expect(panel.locator('[data-control="seed"]')).toBeHidden();
  await expect(panel.locator('[data-control="prev"]')).toBeHidden();
  // Readouts in FXboard's units.
  await expect(panel.locator('[data-control="time"] .ctl-value')).toHaveText("500 ms");
  await expect(panel.locator('[data-control="div"] .ctl-value')).toHaveText("1/4");
  await expect(panel.locator('[data-control="rdiv"] .ctl-value')).toHaveText("×1");
  await expect(panel.locator('[data-control="shape"] .ctl-value')).toHaveText("Sine");
  // Lamps and the display.
  await expect(panel.locator(".fray-lamp.lfo")).toBeAttached();
  await expect(panel.locator(".fray-lamp.in")).toHaveAttribute("data-state", "off");
  const lines = panel.getByRole("group", { name: "Fray display" }).locator(".fray-line");
  await expect(lines).toHaveText([
    "○ new  ○ old  chance moments",
    "delay: start audio to see it",
    "GLITCH normal clocks · DISSOLVE clean",
    seedLine(1),
  ]);
  // GLITCH and DISSOLVE in words; REPEAT on the seed line; ENV on the first.
  await panel.locator('[data-control="glitch"]').focus();
  await page.keyboard.press("Home");
  await expect(lines.nth(2)).toHaveText("GLITCH LFO ½ · delay ½ · DISSOLVE clean");
  await panel.locator('[data-control="dissolve"]').focus();
  await page.keyboard.press("End");
  await expect(lines.nth(2)).toHaveText("GLITCH LFO ½ · delay ½ · DISSOLVE reverse ×8");
  await panel.locator('[data-control="repeat"]').focus();
  await page.keyboard.press("End");
  await expect(lines.nth(3)).toHaveText(seedLine(1, "repeats every 4 bars"));
  await panel.locator('[data-control="shape"]').focus();
  await page.keyboard.press("End");
  await expect(lines.nth(0)).toHaveText("ENV ○ waiting for a loud note");
});

test("DICE rolls a new seed, UNDO goes back; the seed is kept over a reload", async ({ page }) => {
  const panel = await addFray(page);
  const seed = panel.getByRole("group", { name: "Fray display" }).locator(".fray-line").nth(3);
  const a = nextSeed(1);
  const b = nextSeed(a);
  await panel.getByRole("button", { name: /^Dice/ }).click();
  await expect(seed).toHaveText(seedLine(a));
  await panel.getByRole("button", { name: /^Dice/ }).click();
  await expect(seed).toHaveText(seedLine(b));
  await panel.getByRole("button", { name: /^Undo/ }).click();
  await expect(seed).toHaveText(seedLine(a));
  // UNDO twice swaps back.
  await panel.getByRole("button", { name: /^Undo/ }).click();
  await expect(seed).toHaveText(seedLine(b));
  await page.reload();
  const again = page.locator(".panel.look-pedal").filter({ hasText: "Fray" });
  await expect(again.getByRole("group", { name: "Fray display" }).locator(".fray-line").nth(3)).toHaveText(seedLine(b));
  await again.getByRole("button", { name: /^Undo/ }).click();
  await expect(again.getByRole("group", { name: "Fray display" }).locator(".fray-line").nth(3)).toHaveText(seedLine(a));
});
