// DK4.1: FRAY running on the desk. The test pass-through's DC into FRAY: its indicators
// reach the face (the IN lamp, the delay heard on the display, the LFO lamp moving), and
// the seed the face sets reaches the engine. Audio: Chromium (WebKit in CI).
import { expect, test } from "@playwright/test";

type W = { desk: { slots: { synth?: { set(id: string, v: number): void; indicators: readonly number[] } }[] } };

test("FRAY's lamps and display follow its engine", async ({ page }) => {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate(() => {
    localStorage.clear();
    const it = (slot: number, kind: string, x: number) => ({ slot, kind, x, y: 0, midi: "off", theme: "desk" });
    localStorage.setItem("desk.v1", JSON.stringify({ items: [it(0, "probe", 0), it(1, "fray", 500)], theme: "black" }));
    localStorage.setItem("desk.audio.v1", JSON.stringify([{ from: 0, to: 1, gain: 1 }]));
  });
  await page.reload();
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await expect.poll(() => page.evaluate(() => [0, 1].every((k) => !!(window as unknown as W).desk.slots[k]?.synth)), { timeout: 10_000 }).toBe(true);
  await page.evaluate(() => (window as unknown as W).desk.slots[0].synth!.set("dc", 0.3));
  const panel = page.locator(".panel.look-pedal").filter({ hasText: "Fray" });
  // CHANCE past noon: the input always gets in.
  await panel.locator('[data-control="chance"]').focus();
  await page.keyboard.press("End");
  await expect(panel.locator(".fray-lamp.in")).toHaveAttribute("data-state", "new");
  const lines = panel.getByRole("group", { name: "Fray display" }).locator(".fray-line");
  await expect(lines.nth(0)).toHaveText("● NEW  ○ old  input always in");
  // The delay heard: a quarter at the desk's 120 BPM.
  await expect(lines.nth(1)).toHaveText("delay 0.50 s  clock ×1  LFO ×1");
  // The LFO lamp moves.
  const op = () => panel.locator(".fray-lamp.lfo").evaluate((el) => Number((el as HTMLElement).style.opacity));
  const seen = new Set<string>();
  await expect.poll(async () => (seen.add((await op()).toFixed(2)), seen.size), { timeout: 5000 }).toBeGreaterThan(3);
  // DIV to 1/8: the engine's delay follows.
  await panel.locator('[data-control="div"]').focus();
  await page.keyboard.press("Home");
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("ArrowRight");
  await expect(lines.nth(1)).toHaveText("delay 0.25 s  clock ×1  LFO ×1", { timeout: 5000 });
});
