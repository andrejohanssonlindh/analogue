// K5.1: Kettle's page without audio: the step grid and its lights, stepped readouts
// named by their positions (controls.json `choices`), the transport controls.
import { expect, test } from "@playwright/test";

test.beforeEach(async ({ page }) => {
  await page.goto("./kettle/");
});

test("eight step lights sit above the step knobs, the first one lit", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const lights = page.locator(".step-light");
  await expect(lights).toHaveCount(8);
  await expect(page.locator(".step-light.on")).toHaveAttribute("data-step", "0");
  for (let i = 0; i < 8; i++) {
    const light = (await lights.nth(i).boundingBox())!;
    const pitch = (await page.locator(`[data-control="pitch_${i + 1}"]`).boundingBox())!;
    const vel = (await page.locator(`[data-control="velocity_${i + 1}"]`).boundingBox())!;
    expect(light.y + light.height).toBeLessThanOrEqual(pitch.y + 1);
    expect(pitch.y + pitch.height).toBeLessThanOrEqual(vel.y + 1);
    // One column per step: the light is centred over its knobs.
    const mid = (b: { x: number; width: number }) => b.x + b.width / 2;
    expect(Math.abs(mid(light) - mid(pitch))).toBeLessThan(4);
    expect(Math.abs(mid(vel) - mid(pitch))).toBeLessThan(4);
  }
});

test("Seq Pitch reads as its routing; Clock Scale as a note division", async ({ page }) => {
  const seq = page.locator('[data-control="seq_pitch_mod"]');
  await expect(seq).toHaveAttribute("aria-valuetext", "VCO 1 & 2");
  await seq.focus();
  await page.keyboard.press("ArrowUp");
  await expect(seq).toHaveAttribute("aria-valuetext", "Off");
  await page.keyboard.press("ArrowUp");
  await expect(seq).toHaveAttribute("aria-valuetext", "VCO 2");
  await expect(page.locator('[data-control="clock_scale"]')).toHaveAttribute("aria-valuetext", "1/16");
});

test("transport: Run latches, Trigger and Advance are buttons", async ({ page }) => {
  const run = page.locator('[data-control="run"]');
  await expect(run).toHaveAttribute("aria-pressed", "false");
  await run.click();
  await expect(run).toHaveAttribute("aria-pressed", "true");
  for (const id of ["trigger", "advance"]) {
    await expect(page.locator(`[data-control="${id}"]`)).toHaveRole("button");
    await expect(page.locator(`[data-control="${id}"]`)).not.toHaveAttribute("aria-pressed");
  }
});
