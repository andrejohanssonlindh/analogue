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

// D-075: the desktop look: scale knobs, toggle levers in the original's directions, the
// values under the knobs as a setting, the tempo in BPM, the bay in the original's grid.
test("levers: switches flip by click with their printed legends; Seq Pitch is a 3-way lever", async ({ page }) => {
  const wave = page.locator('[data-control="vco1_square"]');
  const lever = page.locator('.lever:has([data-control="vco1_square"])');
  await expect(wave).toHaveAttribute("data-position", "down");
  await expect(lever.locator(".lever-top")).toHaveText("Sqr");
  await expect(lever.locator(".lever-bottom")).toHaveText("Tri");
  await wave.click();
  await expect(wave).toHaveAttribute("aria-pressed", "true");
  await expect(wave).toHaveAttribute("data-position", "up");
  // FAST is up on the original: the slow-attack switch is down when on.
  const slow = page.locator('[data-control="vca_slow_attack"]');
  await expect(slow).toHaveAttribute("data-position", "up");
  await slow.click();
  await expect(slow).toHaveAttribute("data-position", "down");

  const seq = page.locator('[data-control="seq_pitch_mod"]');
  await expect(seq).toHaveAttribute("data-position", "up");
  const body = (await seq.boundingBox())!;
  await page.mouse.click(body.x + body.width / 2, body.y + body.height - 3);
  await expect(seq).toHaveAttribute("aria-valuetext", "Off");
  await expect(seq).toHaveAttribute("data-position", "middle");
  await page.mouse.click(body.x + body.width / 2, body.y + body.height - 3);
  await expect(seq).toHaveAttribute("aria-valuetext", "VCO 2");
  await expect(seq).toHaveAttribute("data-position", "down");
  await page.mouse.click(body.x + body.width / 2, body.y + 3);
  await expect(seq).toHaveAttribute("aria-valuetext", "Off");
});

test("knobs have a fixed scale and no value arc; values hidden until the setting is on; tempo in BPM", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.evaluate(() => localStorage.clear());
  await page.reload();
  const knob = page.locator('[data-control="vcf_cutoff"]');
  await expect(knob.locator(".knob-mark")).toHaveCount(11);
  await expect(knob.locator(".knob-arc")).toHaveCount(0);
  await expect(knob.locator(".ctl-value")).toBeHidden();
  const tempo = page.locator('[data-control="tempo"]');
  await expect(tempo).toHaveAttribute("aria-valuetext", /^\d+ BPM$/);
  await page.getByRole("button", { name: "Settings" }).click();
  await page.getByLabel("Values under the knobs").check();
  await page.getByLabel("Tempo in BPM").uncheck();
  await page.getByRole("button", { name: "Done" }).click();
  await expect(knob.locator(".ctl-value")).toBeVisible();
  await expect(tempo).toHaveAttribute("aria-valuetext", /Hz$/);
  await page.reload();
  await expect(page.locator('[data-control="vcf_cutoff"] .ctl-value')).toBeVisible();
});

test("the patch bay is the original's 3 × 8 grid, outputs marked", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const box = async (id: string) => (await page.locator(`[data-jack="${id}"]`).boundingBox())!;
  const [a, b, c] = [await box("in_trigger"), await box("in_vca_cv"), await box("out_vca")];
  expect(Math.abs(a.y - c.y)).toBeLessThan(2);
  expect(a.x).toBeLessThan(b.x);
  expect(b.x).toBeLessThan(c.x);
  const last = await box("out_pitch");
  expect(last.y).toBeGreaterThan(a.y + 100);
  expect(Math.abs(last.x - c.x)).toBeLessThan(2);
  await expect(page.locator(".pb-name.out")).toHaveCount(9);
});

test("Run, Trigger and Advance are one push-button style; only Run has a light", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const caps: { w: number; h: number }[] = [];
  for (const id of ["run", "trigger", "advance"]) {
    const b = page.locator(`[data-control="${id}"]`);
    await expect(b).toHaveClass(/push/);
    const cap = (await b.locator(".push-cap").boundingBox())!;
    const label = (await b.locator(".ctl-label").boundingBox())!;
    expect(label.y).toBeGreaterThan(cap.y + cap.height - 1); // label below the cap
    caps.push({ w: cap.width, h: cap.height });
    await expect(b.locator(".led")).toHaveCount(id === "run" ? 1 : 0);
  }
  for (const c of caps) expect(c).toEqual(caps[0]);
});
