// DK5.2: SPOOL on the desk, its own face: SPEED beside LIVE and ROOT, a display, CLEAR
// and SAMPLES, a one-octave strip from ROOT, the shaping knobs, CAPTURE by BYPASS. It takes
// notes like an instrument: a MIDI channel in its header (FXboard's MIDI CH) and the
// computer keys (the Keys mark). Its sample is the face's state (D-168): a scene with a
// broken one is refused.
import { expect, test, type Page } from "@playwright/test";

type W = { desk: { view: { set(v: object): void }; slots: ({ panel: { set(id: string, v: number | boolean, notify?: boolean): void } } | undefined)[] } };

async function open(page: Page) {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate(() => {
    localStorage.clear();
    const it = (slot: number, kind: string, x: number) => ({ slot, kind, x, y: 0, midi: "off", theme: "desk" });
    localStorage.setItem("desk.v1", JSON.stringify({ items: [it(0, "spool", 0), it(1, "tangle", 500)], theme: "black" }));
  });
  await page.reload();
  await page.evaluate(() => (window as unknown as W).desk.view.set({ x: 10, y: 10, zoom: 1 }));
  return page.locator(".panel.look-pedal").filter({ hasText: "midi stretch sampler" });
}

test("SPOOL's face: plate, SPEED, LIVE, ROOT, the display, the strip, controls and footswitches", async ({ page }) => {
  const panel = await open(page);
  await expect(panel.locator(".pedal-name")).toHaveText("Spool");
  await expect(panel.locator('[data-control="speed"]')).toHaveClass(/\bbig\b/);
  await expect(panel.locator('[data-control="speed"] .ctl-value')).toHaveText("1.00 x");
  await expect(panel.locator('[data-control="root"] .ctl-value')).toHaveText("C4");
  await expect(panel.getByRole("button", { name: "Spool Live", exact: true })).toHaveAttribute("aria-pressed", "false");
  for (const h of ["Notes", "Sound", "Levels"]) await expect(panel.getByRole("heading", { name: h })).toBeVisible();
  for (const c of ["Notes Grain", "Notes Attack", "Notes Release", "Sound Length", "Sound Start", "Levels Mix", "Levels Level"]) await expect(panel.getByRole("slider", { name: c, exact: true })).toBeVisible();
  // FXboard's defaults and units.
  await expect(panel.locator('[data-control="grain"] .ctl-value')).toHaveText("80 ms");
  await expect(panel.locator('[data-control="release"] .ctl-value')).toHaveText("400 ms");
  await expect(panel.locator('[data-control="length"] .ctl-value')).toHaveText("2.00 s");
  for (const id of ["capture", "clear"]) await expect(panel.locator(`[data-control="${id}"]`)).toBeHidden();
  const display = panel.getByRole("group", { name: "Spool display" });
  await expect(display.locator(".spool-head")).toHaveText("EMPTY · CAPTURE or SAMPLES");
  await expect(display.locator(".spool-line")).toHaveText("0 voices · last --");
  for (const b of ["Clear the sound", "Samples: load one to play"]) await expect(panel.getByRole("button", { name: b })).toBeVisible();
  // The strip: 13 keys from ROOT, and they follow it.
  const keys = panel.getByRole("group", { name: "Spool keys" }).getByRole("button");
  await expect(keys).toHaveCount(13);
  await expect(keys.first()).toHaveAccessibleName("Play C4");
  await expect(keys.last()).toHaveAccessibleName("Play C5");
  await page.evaluate(() => (window as unknown as W).desk.slots[0]!.panel.set("root", 57 - 24, true));
  await expect(panel.locator('[data-control="root"] .ctl-value')).toHaveText("A3");
  await expect(keys.first()).toHaveAccessibleName("Play A3");
  await expect(keys.nth(3)).toHaveAccessibleName("Play C4");
  const foot = panel.locator(".pedal-foot");
  await expect(foot.getByRole("button", { name: "Spool Capture" })).toBeVisible();
  await expect(foot.getByRole("button", { name: "Spool Bypass" })).toBeVisible();
  await expect(foot.locator(".spool-sub")).toHaveText("last 2.0 s");
  // Nothing spills out, and the top row is no taller than its controls.
  expect(await panel.evaluate((el) => [el.scrollWidth <= el.clientWidth, el.scrollHeight <= el.clientHeight])).toEqual([true, true]);
  const [row, ctls] = await panel.locator('.panel-section[data-section="main"]').evaluate((el) => [el.getBoundingClientRect().height, el.querySelector(".panel-controls")!.getBoundingClientRect().height]);
  expect(row - ctls).toBeLessThan(12);
});

test("SPOOL takes notes like an instrument: a MIDI channel and the Keys mark; other pedals do not", async ({ page }) => {
  await open(page);
  const spool = page.locator('.desk-item[data-slot="0"]');
  const tangle = page.locator('.desk-item[data-slot="1"]');
  await expect(spool.getByRole("combobox", { name: "MIDI channel for Spool 1" })).toHaveValue("off");
  await expect(tangle.getByRole("combobox", { name: /^MIDI channel/ })).toHaveCount(0);
  // The only item that plays is marked Keys; touching TANGLE leaves it so.
  await expect(spool).toHaveAttribute("data-keys", "true");
  await tangle.locator(".pedal-name").click();
  await expect(spool).toHaveAttribute("data-keys", "true");
  await expect(page.locator(".desk-kbd-target")).toHaveText("Plays Spool 1");
  // The channel is kept with the desk.
  await spool.getByRole("combobox", { name: "MIDI channel for Spool 1" }).selectOption("3");
  await page.reload();
  await expect(page.locator('.desk-item[data-slot="0"]').getByRole("combobox", { name: "MIDI channel for Spool 1" })).toHaveValue("3");
});

test("a scene with a broken SPOOL sample is refused", async ({ page }) => {
  await open(page);
  const scenes = page.getByRole("group", { name: "Scenes" });
  await page.getByRole("button", { name: /^Scene:/ }).click();
  await scenes.getByRole("textbox", { name: "Scene name" }).fill("Spools");
  await scenes.getByRole("button", { name: "Save as", exact: true }).click();
  const [dl] = await Promise.all([page.waitForEvent("download"), scenes.getByRole("button", { name: "Export", exact: true }).click()]);
  const file = JSON.parse(await (await dl.createReadStream()).toArray().then((b) => Buffer.concat(b).toString("utf8"))) as { states: Record<string, { face?: unknown }> };
  expect(file.states["0"].face).toEqual({ sample: null });
  for (const [face, msg] of [
    [{ sample: "x" }, /^Not a desk scene: .*sample is broken/],
    [[1], /^Not a desk scene: .*not an object/],
  ] as const) {
    const bad = structuredClone(file);
    bad.states["0"].face = face;
    await page.locator("#desk-scene-import").setInputFiles({ name: "Bad.desk.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify({ ...bad, name: "Bad" })) });
    await expect(page.locator(".desk-scene-msg")).toHaveText(msg);
  }
});
