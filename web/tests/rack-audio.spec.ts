// D-075: Kettle in the rack sounds on the rack's shared audio context (an audio test:
// Chromium locally, WebKit on CI, as the other audio specs).
import { expect, test, type Page } from "@playwright/test";

async function fillAll(page: Page, ids: (string | null)[]): Promise<void> {
  await page.goto("./rack/");
  await page.evaluate((v) => localStorage.setItem("rack.slots.v1", JSON.stringify(v)), ids);
  await page.reload();
}
const slot = (page: Page, i: number) => page.locator(`.slot[data-slot="${i}"]`);

test("Kettle in the rack plays on the shared audio context", async ({ page }) => {
  await page.setViewportSize({ width: 3440, height: 1392 });
  await fillAll(page, ["kettle", "skillet", null, null]);
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await page.evaluate(() => {
    const w = window as unknown as { rackLevel: AnalyserNode; rack: { ctx: () => AudioContext; master: () => GainNode } };
    const a = w.rack.ctx().createAnalyser();
    a.fftSize = 2048;
    w.rack.master().connect(a);
    w.rackLevel = a;
  });
  await slot(page, 0).locator('[data-control="run"]').click();
  await expect
    .poll(
      () =>
        page.evaluate(() => {
          const a = (window as unknown as { rackLevel: AnalyserNode }).rackLevel;
          const buf = new Float32Array(a.fftSize);
          a.getFloatTimeDomainData(buf);
          return Math.max(...buf.map(Math.abs));
        }),
      { timeout: 10_000 },
    )
    .toBeGreaterThan(0.01);
});

test("Skillet in the rack plays beside Kettle (S5.1a): a MIDI note on its channel sounds", async ({ page }) => {
  await page.setViewportSize({ width: 3440, height: 1392 });
  await page.goto("./rack/");
  await page.evaluate(() => localStorage.setItem("rack.midi.v1", JSON.stringify(["off", "all", "off", "off"])));
  await fillAll(page, ["kettle", "skillet", null, null]);
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await page.evaluate(() => {
    const w = window as unknown as { rackLevel: AnalyserNode; rack: { ctx: () => AudioContext; master: () => GainNode } };
    const a = w.rack.ctx().createAnalyser();
    a.fftSize = 2048;
    w.rack.master().connect(a);
    w.rackLevel = a;
  });
  const level = () =>
    page.evaluate(() => {
      const a = (window as unknown as { rackLevel: AnalyserNode }).rackLevel;
      const buf = new Float32Array(a.fftSize);
      a.getFloatTimeDomainData(buf);
      return Math.max(...buf.map(Math.abs));
    });
  // Wait for Skillet's engine to start in its slot, then hold a note.
  await expect.poll(() => page.evaluate(() => !!(window as unknown as { rack: { slots: { synth?: unknown }[] } }).rack.slots[1]?.synth), { timeout: 10_000 }).toBe(true);
  await page.evaluate(() => (window as unknown as { rack: { midiIn: (d: number[]) => void } }).rack.midiIn([0x90, 48, 110]));
  await expect.poll(level, { timeout: 10_000 }).toBeGreaterThan(0.01);
  await page.evaluate(() => (window as unknown as { rack: { midiIn: (d: number[]) => void } }).rack.midiIn([0x80, 48, 0]));
});
