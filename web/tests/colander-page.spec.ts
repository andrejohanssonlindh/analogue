// C5.1: the Colander page with audio. MIDI start and clock through a fake input move the
// step lights; MIDI data lights the MIDI IN socket (C4.2); a long press on QUANTIZE (Shift+Enter) switches its second function, the
// SEQ outputs unquantized, in the engine (debug hook); two offline renders with one seed
// are identical, with another seed not (W0.6). Web MIDI is a fake access object
// (as skillet-page.spec.ts).
import { expect, test, type Page } from "@playwright/test";
import { openPrograms } from "./support/programs";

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
  // Rhythm 1 (at /1) drives sequencer 1, lit from the start (D-201): a step every 6 clock ticks.
  await expect(page.locator('[data-control="rhythm1_seq1"]')).toHaveAttribute("aria-pressed", "true");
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

test("MIDI data on any channel lights the MIDI IN socket for a moment; computer keys do not", async ({ page }) => {
  await start(page);
  const socket = page.locator('#patchbay [data-fixed-jack="in_midi"] .pb-light');
  const on = () => socket.evaluate((el) => el.classList.contains("on"));
  await expect(socket).not.toHaveClass(/\bon\b/);
  // A computer key plays a note through the same engine path: no MIDI, no light.
  let lit = false;
  await page.keyboard.down("KeyA");
  for (let i = 0; i < 10 && !lit; i++) {
    await page.waitForTimeout(10);
    lit = await on();
  }
  await page.keyboard.up("KeyA");
  expect(lit).toBe(false);
  // A note on channel 5 (the page listens on 1): MIDI data all the same.
  await midi(page, [0x94, 60, 100]);
  expect(await on()).toBe(true);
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

test("two renders with one seed are identical; another seed changes the start phases", async ({ page }) => {
  await page.goto("./colander/");
  const renders = await page.evaluate(async (seeds) => {
    const path = "/src/kit/audio/synth.ts"; // served by the Vite dev server (the page registered Colander)
    const { Synth } = (await import(/* @vite-ignore */ path)) as typeof import("../src/kit/audio/synth");
    const out: number[][] = [];
    for (const seed of seeds) {
      const ctx = new OfflineAudioContext(1, 4800, 48_000);
      const synth = await Synth.create(ctx, { seed: BigInt(`0x${seed}`), settleSeconds: 0.05 });
      synth.connect(ctx.destination);
      synth.set("volume", 10); // the initial patch is silent
      synth.noteOn(48, 100);
      await synth.flush();
      out.push(Array.from((await ctx.startRendering()).getChannelData(0)));
    }
    return out;
  }, ["5eedf1e5", "5eedf1e5", "123456789abcdef0"]);
  const rms = Math.sqrt(renders[0].reduce((a, v) => a + v * v, 0) / renders[0].length);
  expect(rms).toBeGreaterThan(0.01);
  expect(renders[1]).toEqual(renders[0]);
  expect(renders[2]).not.toEqual(renders[0]);
});

// C4.1c: a program's cables reach the running engine when it is imported.
test("an imported program's cables reach the running engine", async ({ page }) => {
  await start(page);
  type D = { colanderRuntime: { synth: { debug(): Promise<{ cables: Record<string, string> }> } } };
  const engineCables = () => page.evaluate(async () => (await (window as unknown as D).colanderRuntime.synth.debug()).cables);
  await openPrograms(page);
  const data = {
    format: "colander-patch",
    version: 2,
    name: "Cabled",
    params: {},
    cables: { in_vco1_pwm: "out_vcf_eg", in_cutoff: "out_seq1", in_rhythm1: "none" },
  };
  await page.locator("#program-import").setInputFiles({ name: "x.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(data)) });
  await expect(page.locator("#program-name")).toHaveText("Cabled");
  await expect.poll(engineCables).toEqual({ in_vco1_pwm: "out_vcf_eg", in_cutoff: "out_seq1", in_rhythm1: "none" });
});

// W0.8: the stored seed setting through AudioRuntime into the engine (the worklet's debug
// hook reports the seed it created the engine with).
type SeedDebug = { colanderRuntime: { synth: { debug(): Promise<{ seed: string }> } } };

test("the stored seed reaches the engine when audio starts", async ({ page }) => {
  for (const [stored, want] of [
    [undefined, "5eedf1e5"],
    ["123456789abcdef0", "123456789abcdef0"],
    ["0000beef", "beef"],
  ] as const) {
    await page.addInitScript((s) => {
      localStorage.clear();
      if (s) localStorage.setItem("colander.settings.v1", JSON.stringify({ seed: s }));
    }, stored);
    await page.goto("./colander/");
    await page.getByRole("button", { name: "Start audio" }).click();
    await page.waitForFunction(() => (window as unknown as { colanderRuntime: { synth?: unknown } }).colanderRuntime.synth);
    const seed = await page.evaluate(async () => (await (window as unknown as SeedDebug).colanderRuntime.synth.debug()).seed);
    expect(seed).toBe(want);
  }
});
