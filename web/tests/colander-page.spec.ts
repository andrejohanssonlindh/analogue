// C5.1: the Colander page with audio. MIDI start and clock through a fake input move the
// step lights; MIDI data lights the MIDI IN socket (C4.2); a long press on QUANTIZE (Shift+Enter) switches its second function, the
// SEQ outputs unquantized, in the engine (debug hook). Web MIDI is a fake access object
// (as skillet-page.spec.ts).
import { expect, test, type Page } from "@playwright/test";

async function start(page: Page) {
  await page.addInitScript(() => {
    localStorage.clear();
    const listeners: ((e: { data: Uint8Array }) => void)[] = [];
    const input = {
      id: "fake-1",
      name: "Test MIDI input",
      set onmidimessage(f: (e: { data: Uint8Array }) => void) {
        listeners.length = 0;
        if (f) listeners.push(f);
      },
    };
    const access = { inputs: new Map([["fake-1", input]]), outputs: new Map(), onstatechange: null };
    Object.defineProperty(navigator, "requestMIDIAccess", { value: async () => access, configurable: true });
    (window as unknown as { midiSend: (b: number[]) => void }).midiSend = (b) =>
      listeners.forEach((f) => f({ data: new Uint8Array(b) }));
  });
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("./colander/");
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running", { timeout: 15_000 });
  await expect(page.locator("#midi-status")).toHaveText("MIDI: Test MIDI input");
}

const midi = (page: Page, bytes: number[]) =>
  page.evaluate((b) => (window as unknown as { midiSend: (b: number[]) => void }).midiSend(b), bytes);
type DebugT = { colanderRuntime: { synth: { debug(): Promise<{ values: Record<string, number> }> } } };
const engineValue = (page: Page, id: string) =>
  page.evaluate(async (id) => (await (window as unknown as DebugT).colanderRuntime.synth.debug()).values[id], id);

test("the step lights sit on the panel, four per sequencer", async ({ page }) => {
  await start(page);
  await expect(page.locator(".seq1-lights .kit-led")).toHaveCount(4);
  await expect(page.locator(".seq2-lights .kit-led")).toHaveCount(4);
  await expect(page.locator("#current-step")).toHaveAttribute("data-steps", "0,0");
});

test("MIDI start and clock move the step lights; stop stops PLAY", async ({ page }) => {
  await start(page);
  // Rhythm 1 (at /1) drives sequencer 1: a step every 6 clock ticks.
  await page.locator('[data-control="rhythm1_seq1"]').click();
  await expect.poll(() => engineValue(page, "rhythm1_seq1")).toBe(1);
  await midi(page, [0xfa]); // start: PLAY lights
  await expect(page.locator('[data-control="play"]')).toHaveAttribute("aria-pressed", "true");
  // Three pulses (the first plays step 1, then two moves), a tick every ~21 ms.
  for (let i = 0; i < 6 * 2 + 1; i++) {
    await midi(page, [0xf8]);
    await page.waitForTimeout(21);
  }
  await expect.poll(() => page.locator("#current-step").getAttribute("data-steps")).toBe("2,0");
  await expect(page.locator(".seq1-lights .kit-led").nth(2)).toHaveClass(/\bon\b|c1/);
  await midi(page, [0xfc]); // stop
  await expect(page.locator('[data-control="play"]')).toHaveAttribute("aria-pressed", "false");
});

test("MIDI data lights the MIDI IN socket for a moment", async ({ page }) => {
  await start(page);
  const socket = page.locator('#patchbay [data-fixed-jack="in_midi"] .pb-light');
  await expect(socket).not.toHaveClass(/\bon\b/);
  // A stream of clock ticks keeps it lit; it goes dark after they stop.
  let seen = false;
  for (let i = 0; i < 20 && !seen; i++) {
    await midi(page, [0xf8]);
    await page.waitForTimeout(10);
    seen = await socket.evaluate((el) => el.classList.contains("on"));
  }
  expect(seen).toBe(true);
  await expect(socket).not.toHaveClass(/\bon\b/);
});

test("a long press on QUANTIZE switches the SEQ outputs unquantized", async ({ page }) => {
  await start(page);
  const q = page.locator('[data-control="quantize"]');
  await expect(q).toHaveAttribute("data-hold", "off");
  await q.focus();
  await page.keyboard.press("Shift+Enter");
  await expect(q).toHaveAttribute("data-hold", "on");
  await expect.poll(() => engineValue(page, "seq_out_unquantized")).toBe(1);
  // A short press still steps the mode; the second function stays.
  const before = await engineValue(page, "quantize");
  await q.click();
  await expect.poll(() => engineValue(page, "quantize")).not.toBe(before);
  await expect.poll(() => engineValue(page, "seq_out_unquantized")).toBe(1);
  await page.keyboard.press("Shift+Enter");
  await expect.poll(() => engineValue(page, "seq_out_unquantized")).toBe(0);
});
