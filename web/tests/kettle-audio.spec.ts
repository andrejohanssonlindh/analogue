// K5.1, K3.2, K3.3: the Kettle page with audio. Step lights follow the engine's current
// step (indicators, ABI 6); MIDI start and clock drive the sequencer when the clock
// source is MIDI; with the sequencer stopped, computer keys and MIDI notes on the set
// channel play the voice. Web MIDI is a fake access object (as input.spec.ts).
import { openPrograms } from "./support/programs";
import { expect, test, type Page } from "@playwright/test";

async function start(page: Page) {
  await page.addInitScript(() => {
    const listeners: ((e: { data: Uint8Array }) => void)[] = [];
    const input = {
      id: "fake-1",
      name: "Test MIDI input",
      set onmidimessage(f: (e: { data: Uint8Array }) => void) {
        listeners.length = 0;
        if (f) listeners.push(f);
      },
    };
    const sent: number[][] = [];
    (window as unknown as { midiSent: number[][] }).midiSent = sent;
    const output = { id: "out-1", name: "Test MIDI output", send: (d: number[]) => sent.push([...d]) };
    const sent2: number[][] = [];
    (window as unknown as { midiSent2: number[][] }).midiSent2 = sent2;
    const output2 = { id: "out-2", name: "Second output", send: (d: number[]) => sent2.push([...d]) };
    const access = {
      inputs: new Map([["fake-1", input]]),
      outputs: new Map([
        ["out-1", output],
        ["out-2", output2],
      ]),
      onstatechange: null,
    };
    Object.defineProperty(navigator, "requestMIDIAccess", { value: async () => access, configurable: true });
    (window as unknown as { midiSend: (b: number[]) => void }).midiSend = (b) =>
      listeners.forEach((f) => f({ data: new Uint8Array(b) }));
  });
  await page.goto("./kettle/");
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running", { timeout: 15_000 });
  await expect(page.locator("#midi-status")).toHaveText("MIDI: Test MIDI input");
}

const midi = (page: Page, bytes: number[]) =>
  page.evaluate((b) => (window as unknown as { midiSend: (b: number[]) => void }).midiSend(b), bytes);
const lit = (page: Page) => page.locator(".step-light.on").getAttribute("data-step");
const level = (page: Page) =>
  page.evaluate(async () => {
    let peak = 0;
    for (let i = 0; i < 10; i++) {
      peak = Math.max(peak, window.kettleRuntime.level());
      await new Promise((r) => setTimeout(r, 20));
    }
    return peak;
  });
const quiet = async (page: Page) => expect.poll(() => level(page), { timeout: 5000 }).toBeLessThan(0.002);

test("RUN steps the lights through all eight steps; stopping holds the step", async ({ page }) => {
  await start(page);
  await expect(page.locator(".step-light")).toHaveCount(8);
  expect(await lit(page)).toBe("0");
  const seen = new Set<string>();
  await page.locator('[data-control="run"]').click();
  await expect(page.locator('[data-control="run"]')).toHaveAttribute("aria-pressed", "true");
  for (let i = 0; i < 60 && seen.size < 8; i++) {
    seen.add((await lit(page)) ?? "");
    await page.waitForTimeout(25);
  }
  expect([...seen].sort()).toEqual(["0", "1", "2", "3", "4", "5", "6", "7"]);
  expect(await level(page)).toBeGreaterThan(0.01);
  await page.locator('[data-control="run"]').click();
  await page.waitForTimeout(150);
  const held = await lit(page);
  await page.waitForTimeout(400);
  expect(await lit(page)).toBe(held);
  await expect(page.locator("#current-step")).toHaveText(`Step ${Number(held) + 1}`);
});

test("ADVANCE moves the light; TRIGGER sounds without moving it", async ({ page }) => {
  await start(page);
  await page.locator('[data-control="advance"]').click();
  await expect.poll(() => lit(page)).toBe("1");
  await quiet(page);
  await page.locator('[data-control="trigger"]').click();
  expect(await level(page)).toBeGreaterThan(0.01);
  expect(await lit(page)).toBe("1");
});

test("MIDI clock source: start and 24-ppqn clock drive the steps and the RUN button", async ({ page }) => {
  await start(page);
  await page.getByRole("button", { name: "Settings" }).click();
  await page.getByRole("dialog", { name: "Settings" }).locator('select[name="clockSource"]').selectOption("midi");
  await page.keyboard.press("Escape");
  // Settings travel by port message, MIDI bytes through the event ring: wait until the
  // engine has the MIDI clock source before sending START (else START may come first).
  await expect
    .poll(() => page.evaluate(async () => (await window.kettleRuntime.synth!.debug()).settings.clockSource))
    .toBe("midi");
  // Clock Scale 1/16 (default): a step every 6 ticks.
  await midi(page, [0xfa]);
  await expect(page.locator('[data-control="run"]')).toHaveAttribute("aria-pressed", "true");
  for (let i = 0; i < 6 * 3 + 1; i++) await midi(page, [0xf8]);
  await expect.poll(() => lit(page)).toBe("3");
  await midi(page, [0xfc]);
  await expect(page.locator('[data-control="run"]')).toHaveAttribute("aria-pressed", "false");
  for (let i = 0; i < 12; i++) await midi(page, [0xf8]);
  await page.waitForTimeout(100);
  expect(await lit(page)).toBe("3");
});

test("play mode: keys and MIDI notes on the set channel play the stopped voice", async ({ page }) => {
  await start(page);
  await quiet(page);
  await page.keyboard.down("a");
  expect(await level(page)).toBeGreaterThan(0.01);
  await page.keyboard.up("a");
  await quiet(page);
  await page.evaluate(() => (window.kettleInput.midi.channel = 3));
  await midi(page, [0x90, 60, 100]); // channel 1: ignored
  expect(await level(page)).toBeLessThan(0.002);
  await midi(page, [0x92, 60, 100]); // channel 3
  expect(await level(page)).toBeGreaterThan(0.01);
});

test("patch bay cables reach the engine: made before Start, changed live, loaded with a program", async ({ page }) => {
  await page.addInitScript(() => localStorage.clear());
  await page.goto("./kettle/");
  const engineCables = () => page.evaluate(async () => (await window.kettleRuntime.synth!.debug()).cables);
  await page.locator('[data-jack="out_vco2"]').click();
  await page.locator('[data-jack="in_vcf_mod"]').click();
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running", { timeout: 15_000 });
  await expect.poll(engineCables).toEqual({ in_vcf_mod: "out_vco2" });
  await openPrograms(page);
  await page.getByLabel("Program name").fill("Two cables");
  await page.locator('[data-jack="in_vco1_cv"]').click();
  await page.locator('[data-jack="out_vcf_eg"]').click();
  await openPrograms(page);
  await page.getByRole("button", { name: "Save as" }).click();
  await expect.poll(engineCables).toEqual({ in_vcf_mod: "out_vco2", in_vco1_cv: "out_vcf_eg" });
  await page.locator('[data-jack="in_vcf_mod"]').click(); // removes
  await expect.poll(engineCables).toEqual({ in_vco1_cv: "out_vcf_eg" });
  await openPrograms(page);
  await page.locator("#programs [role=option]").filter({ hasText: /^Two cables/ }).click();
  await expect.poll(engineCables).toEqual({ in_vcf_mod: "out_vco2", in_vco1_cv: "out_vcf_eg" });
  // The cable is heard: with the noise mixed out and VCO 2 into the filter at full
  // modulation, a TRIGGER hit still sounds (the voice is patched, not broken).
  await page.locator('[data-control="trigger"]').click();
  expect(await level(page)).toBeGreaterThan(0.005);
  // A dummy plug (S4.3) reaches the engine as the index past the outputs: read back "none".
  await page.locator('[data-jack="none"]').click();
  await page.locator('[data-jack="in_tempo"]').click();
  await expect.poll(engineCables).toEqual({ in_vcf_mod: "out_vco2", in_vco1_cv: "out_vcf_eg", in_tempo: "none" });
});

test("listening page: Play live loads the program with its cables and runs its pattern", async ({ page }) => {
  await page.goto("./kettle/listen/");
  const row = page.locator(".aud-preset").filter({ has: page.locator(".aud-name", { hasText: /^Filter Melody$/ }) });
  await row.getByRole("button", { name: "Play live" }).click();
  await expect(page.locator("#aud-status")).toContainText("Filter Melody", { timeout: 15_000 });
  const engine = () => page.evaluate(async () => await window.kettleAudition.runtime.synth!.debug());
  await expect.poll(async () => (await engine()).cables).toEqual({ in_vcf_mod: "out_pitch" });
  await expect.poll(async () => (await engine()).values.run).toBe(1);
  let peak = 0;
  for (let i = 0; i < 20; i++) {
    peak = Math.max(peak, await page.evaluate(() => window.kettleAudition.runtime.level()));
    await page.waitForTimeout(25);
  }
  expect(peak).toBeGreaterThan(0.005);
  // The demo stops the sequencer at its end (4 s).
  await expect.poll(async () => (await engine()).values.run, { timeout: 8000 }).toBe(0);
});

test("MIDI out: each hit is a note at the step's pitch and velocity; stop ends the last one", async ({ page }) => {
  await start(page);
  const sent = () => page.evaluate(() => (window as unknown as { midiSent: number[][] }).midiSent.slice());
  const settings = async (on: boolean) => {
    await page.getByRole("button", { name: "Settings" }).click();
    const dialog = page.getByRole("dialog", { name: "Settings" });
    await dialog.locator('select[name="midiChannel"]').selectOption("3");
    await dialog.locator('input[name="midiOut"]').setChecked(on);
    await page.keyboard.press("Escape");
  };
  await settings(true);
  await page.evaluate(() => {
    const s = window.kettleRuntime.synth!;
    s.set("tempo", 2.52); // 4 steps per second
    s.set("pitch_2", 6); // +12 semitones
    s.set("velocity_2", 5);
    s.set("velocity_3", 0);
  });
  await page.locator('[data-control="run"]').click();
  await page.waitForTimeout(2300);
  await page.locator('[data-control="run"]').click();
  await page.waitForTimeout(300);
  const m = await sent();
  const ons = m.filter((x) => x[0] === 0x92);
  // Channel 3; middle C at velocity 127 for most steps, C5 at 64 for step 2; none for
  // step 3 (velocity 0). About 8 hits in 2.3 s, one silent.
  expect(ons.length).toBeGreaterThanOrEqual(5);
  expect(ons.length).toBeLessThanOrEqual(9);
  expect(ons).toContainEqual([0x92, 60, 127]);
  expect(ons).toContainEqual([0x92, 72, 64]);
  for (const x of ons) expect([[0x92, 60, 127], [0x92, 72, 64]]).toContainEqual(x);
  // Every note-on is ended by its note-off before the next; the last message ends the last note.
  let open: number | undefined;
  for (const [st, note] of m) {
    if (st === 0x92) {
      expect(open).toBeUndefined();
      open = note;
    } else if (st === 0x82) {
      expect(note).toBe(open);
      open = undefined;
    }
  }
  expect(open).toBeUndefined();
  expect(m.every((x) => x[0] === 0x92 || x[0] === 0x82)).toBe(true);
  // Off: nothing is sent, the stop included (wait for the stop to be reported).
  await settings(false);
  const before = (await sent()).length;
  await page.locator('[data-control="run"]').click();
  await page.waitForTimeout(800);
  await page.locator('[data-control="run"]').click();
  await page.waitForTimeout(400);
  expect((await sent()).length).toBe(before);
});

test("MIDI out: a channel change ends the note on its own channel; hits while stopped are not sent", async ({
  page,
}) => {
  await start(page);
  const sent = () => page.evaluate(() => (window as unknown as { midiSent: number[][] }).midiSent.slice());
  const channel = async (ch: string) => {
    await page.getByRole("button", { name: "Settings" }).click();
    const dialog = page.getByRole("dialog", { name: "Settings" });
    await dialog.locator('select[name="midiChannel"]').selectOption(ch);
    await dialog.locator('input[name="midiOut"]').setChecked(true);
    await page.keyboard.press("Escape");
  };
  await channel("3");
  await page.evaluate(() => window.kettleRuntime.synth!.set("tempo", 0.5)); // about 1.1 s per step
  await page.locator('[data-control="run"]').click();
  await expect.poll(async () => (await sent()).filter((x) => x[0] === 0x92).length).toBe(1);
  await channel("5"); // while channel 3's note sounds
  await page.locator('[data-control="run"]').click();
  await page.waitForTimeout(400);
  let m = await sent();
  const on3 = m.filter((x) => x[0] === 0x92).length;
  const off3 = m.filter((x) => x[0] === 0x82).length;
  expect(off3).toBe(on3); // every channel 3 note ended on channel 3
  // No stray note-off on channel 5: only ends of notes started there (a slow browser may
  // play a step on channel 5 before the stop).
  expect(m.filter((x) => x[0] === 0x84).length).toBe(m.filter((x) => x[0] === 0x94).length);
  // Stopped: TRIGGER and play-mode notes (MIDI in included: no echo loop) send nothing.
  const n = m.length;
  await page.locator('[data-control="trigger"]').click();
  await midi(page, [0x94, 64, 100]);
  await midi(page, [0x84, 64, 0]);
  await page.waitForTimeout(400);
  m = await sent();
  expect(m.slice(n)).toEqual([]);
});

test("MIDI out goes to every output, or only to the one chosen in Settings", async ({ page }) => {
  await start(page);
  const counts = () =>
    page.evaluate(() => {
      const w = window as unknown as { midiSent: number[][]; midiSent2: number[][] };
      return [w.midiSent.length, w.midiSent2.length];
    });
  const choose = async (port: string) => {
    await page.getByRole("button", { name: "Settings" }).click();
    const dialog = page.getByRole("dialog", { name: "Settings" });
    await dialog.locator('input[name="midiOut"]').setChecked(true);
    await dialog.locator('select[name="midiOutPort"]').selectOption({ label: port });
    await page.keyboard.press("Escape");
  };
  const runFor = async (ms: number) => {
    await page.locator('[data-control="run"]').click();
    await page.waitForTimeout(ms);
    await page.locator('[data-control="run"]').click();
    await page.waitForTimeout(300);
  };
  await page.evaluate(() => window.kettleRuntime.synth!.set("tempo", 2.52));
  await choose("All outputs");
  await runFor(700);
  const [a, b] = await counts();
  expect(a).toBeGreaterThan(0);
  expect(b).toBe(a);
  await choose("Second output");
  await runFor(700);
  const [a2, b2] = await counts();
  expect(a2).toBe(a);
  expect(b2).toBeGreaterThan(b);
  // The choice is kept with the settings.
  await page.getByRole("button", { name: "Settings" }).click();
  await expect(page.getByRole("dialog", { name: "Settings" }).locator('select[name="midiOutPort"]')).toHaveValue(
    "Second output",
  );
});
