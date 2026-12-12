// P11.4: the settings sheet. All global settings (PLAN Phase 9, D-041) on one screen,
// with their ranges and defaults; changes persist across reloads; Reset restores the
// defaults. No audio needed (the engine side is settings-audio.spec.ts).
import { expect, test } from "@playwright/test";

test.beforeEach(async ({ page }) => {
  await page.goto("./fivefold/");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
});

test("the sheet shows every setting with its default", async ({ page }) => {
  const sheet = page.getByRole("dialog", { name: "Settings" });
  await expect(sheet).toBeHidden();
  await page.getByRole("button", { name: "Settings" }).click();
  await expect(sheet).toBeVisible();
  await expect(sheet.getByLabel("Voices")).toHaveValue("5");
  await expect(sheet.getByLabel("Analog imperfection")).toHaveValue("1");
  await expect(sheet.getByLabel("Analog imperfection")).toHaveAttribute("min", "0");
  await expect(sheet.getByLabel("Analog imperfection")).toHaveAttribute("max", "2");
  await expect(sheet.getByLabel("Filter quality")).toHaveValue("4");
  await expect(sheet.getByLabel("Knob mode")).toHaveValue("smooth");
  await expect(sheet.getByLabel("Tuning reference")).toHaveValue("440");
  await expect(sheet.getByLabel("Tuning reference")).toHaveAttribute("min", "415");
  await expect(sheet.getByLabel("Tuning reference")).toHaveAttribute("max", "466");
  await expect(sheet.getByLabel("MIDI channel")).toHaveValue("0");
  await expect(sheet.getByLabel("Velocity")).not.toBeChecked();
  expect(await sheet.getByLabel("Voices").locator("option").count()).toBe(10);
  expect(await sheet.getByLabel("MIDI channel").locator("option").count()).toBe(17);
  await page.keyboard.press("Escape");
  await expect(sheet).toBeHidden();
});

test("changes persist across a reload; Reset restores the defaults", async ({ page }) => {
  await page.getByRole("button", { name: "Settings" }).click();
  const sheet = page.getByRole("dialog", { name: "Settings" });
  await sheet.getByLabel("Voices").selectOption("8");
  await sheet.getByLabel("Analog imperfection").fill("1.5");
  await sheet.getByLabel("Filter quality").selectOption("2");
  await sheet.getByLabel("Knob mode").selectOption("stepped");
  await sheet.getByLabel("Tuning reference").fill("432");
  await sheet.getByLabel("Tuning reference").blur();
  await sheet.getByLabel("MIDI channel").selectOption("3");
  await sheet.getByLabel("Velocity").check();
  const want = { voices: 8, slop: 1.5, quality: 2, stepped: true, a4Hz: 432, velocity: true, midiChannel: 3 };
  expect(await page.evaluate(() => window.fivefoldRuntime.settings)).toEqual(want);
  expect(await page.evaluate(() => window.fivefoldInput.midi.channel)).toBe(3);

  await page.reload();
  expect(await page.evaluate(() => window.fivefoldRuntime.settings)).toEqual(want);
  await page.getByRole("button", { name: "Settings" }).click();
  await expect(sheet.getByLabel("Voices")).toHaveValue("8");
  await expect(sheet.getByLabel("Tuning reference")).toHaveValue("432");

  await sheet.getByRole("button", { name: "Reset to defaults" }).click();
  await expect(sheet.getByLabel("Voices")).toHaveValue("5");
  expect(await page.evaluate(() => window.fivefoldRuntime.settings)).toEqual({
    voices: 5, slop: 1, quality: 4, stepped: false, a4Hz: 440, velocity: false, midiChannel: 0,
  });
});

test("out-of-range tuning is clamped", async ({ page }) => {
  await page.getByRole("button", { name: "Settings" }).click();
  const a4 = page.getByRole("dialog", { name: "Settings" }).getByLabel("Tuning reference");
  await a4.fill("500");
  await a4.blur();
  await expect(a4).toHaveValue("466");
  expect(await page.evaluate(() => window.fivefoldRuntime.settings.a4Hz)).toBe(466);
});

test("Retune is a single button on the panel", async ({ page }) => {
  await expect(page.getByRole("button", { name: /Retune/ })).toHaveCount(1);
});
