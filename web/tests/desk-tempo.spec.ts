// DK4.3a: the desk's transport. PLAY starts the host's clock from bar 1 and STOP stops
// it; the tempo (20–10 000 BPM) and the clock source reach the host and are kept over a
// reload and in scenes; MIDI START / STOP from the desk's MIDI input run it too.
// Audio: Chromium (WebKit in CI).
import { expect, test, type Page } from "@playwright/test";

type S = { bpm: number; beat: number; running: boolean };
type W = { desk: { midiIn(d: number[]): void; tempo: { tempo: { bpm: number; source: string } } } };

async function open(page: Page) {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
}
/** The host's transport now. */
async function state(page: Page): Promise<S> {
  return page.evaluate(() => (window as unknown as { desk: { transportState(): Promise<S> } }).desk.transportState());
}

test("PLAY, STOP, tempo and source reach the host; kept over a reload", async ({ page }) => {
  await open(page);
  const bar = page.getByRole("group", { name: "Transport" });
  const play = bar.getByRole("button", { name: /^(Play|Stop)$/ });
  const bpm = bar.getByRole("spinbutton", { name: "Tempo (BPM)" });
  await expect(bpm).toHaveValue("120");
  await expect(play).toHaveAttribute("aria-pressed", "false");
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  expect(await state(page)).toMatchObject({ bpm: 120, running: false });
  // The tempo: typed, clamped to the range, one decimal.
  await bpm.fill("97.54");
  await bpm.press("Enter");
  await expect(bpm).toHaveValue("97.5");
  await expect.poll(async () => (await state(page)).bpm).toBe(97.5);
  // Up to the instruments' own clock ranges (D-167): 3000 is kept, 20 000 clamps.
  await bpm.fill("3000");
  await bpm.press("Enter");
  await expect(bpm).toHaveValue("3000");
  await expect.poll(async () => (await state(page)).bpm).toBe(3000);
  await bpm.fill("20000");
  await bpm.press("Enter");
  await expect(bpm).toHaveValue("10000");
  await bpm.fill("90");
  await bpm.press("Enter");
  // PLAY: running from the start, the position moves on.
  await play.click();
  await expect(play).toHaveAttribute("aria-pressed", "true");
  await expect(play).toHaveText("■");
  await expect(play).toHaveAccessibleName("Stop");
  await expect.poll(async () => (await state(page)).running).toBe(true);
  await expect.poll(async () => (await state(page)).beat, { timeout: 5000 }).toBeGreaterThan(2);
  await expect(bar.locator("output")).toHaveText(/^[1-9]\d*\.[1-4]$/);
  await play.click();
  await expect.poll(async () => (await state(page)).running).toBe(false);
  await expect(play).toHaveText("▶");
  await expect(play).toHaveAccessibleName("Play");
  // MIDI START and STOP from the desk's MIDI input.
  await page.evaluate(() => (window as unknown as W).desk.midiIn([0xfa]));
  await expect.poll(async () => (await state(page)).running).toBe(true);
  await expect(play).toHaveAttribute("aria-pressed", "true");
  await page.evaluate(() => (window as unknown as W).desk.midiIn([0xfc]));
  await expect.poll(async () => (await state(page)).running).toBe(false);
  // The source: MIDI clock greys the tempo field.
  await bar.getByRole("combobox", { name: "Clock source" }).selectOption("midi");
  await expect(bpm).toBeDisabled();
  await page.reload();
  await expect(page.getByRole("combobox", { name: "Clock source" })).toHaveValue("midi");
  await page.getByRole("combobox", { name: "Clock source" }).selectOption("internal");
  await expect(page.getByRole("spinbutton", { name: "Tempo (BPM)" })).toHaveValue("90");
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await expect.poll(async () => (await state(page)).bpm).toBe(90);
});

test("a scene keeps the tempo; a scene without one leaves it", async ({ page }) => {
  await open(page);
  const bpm = page.getByRole("spinbutton", { name: "Tempo (BPM)" });
  await bpm.fill("88");
  await bpm.press("Enter");
  await page.getByRole("button", { name: /^Scene:/ }).click();
  const group = page.getByRole("group", { name: "Scenes" });
  await group.getByRole("textbox", { name: "Scene name" }).fill("Slow");
  await group.getByRole("button", { name: "Save as", exact: true }).click();
  await bpm.fill("140");
  await bpm.press("Enter");
  await group.getByRole("combobox", { name: "Scenes" }).selectOption({ label: "Slow" });
  await group.getByRole("button", { name: "Load", exact: true }).click();
  await expect(bpm).toHaveValue("88");
  expect(await page.evaluate(() => (window as unknown as W).desk.tempo.tempo)).toEqual({ bpm: 88, source: "internal" });
  // An older scene (no transport) loads and leaves the tempo as it is.
  const s = await page.evaluate(() => {
    const desk = (window as unknown as { desk: { applyScene(s: unknown): void } }).desk;
    desk.applyScene({ format: "desk-scene", version: 1, name: "old", desk: { items: [], theme: "black" }, cables: [], audio: [], output: { level: 0 }, states: {} });
    return (window as unknown as W).desk.tempo.tempo.bpm;
  });
  expect(s).toBe(88);
});
