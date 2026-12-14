// S5.1: the Skillet page with audio. The engine's lights (crates/skillet/src/leds.rs,
// D-107) reach the page; computer keys are the panel's keys, so SHIFT + REC and then keys
// record steps and the step lights follow; MIDI clock through a fake input moves the
// lights; a program change selects a pattern (from S3.9). Web MIDI is a fake access
// object (as kettle-audio.spec.ts).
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
    // S5.6: a fake output that records what MIDI out sends.
    const sent: number[][] = [];
    (window as unknown as { midiSent: number[][] }).midiSent = sent;
    const output = { id: "out-1", name: "Test MIDI output", send: (d: number[]) => sent.push([...d]) };
    const access = { inputs: new Map([["fake-1", input]]), outputs: new Map([["out-1", output]]), onstatechange: null };
    Object.defineProperty(navigator, "requestMIDIAccess", { value: async () => access, configurable: true });
    (window as unknown as { midiSend: (b: number[]) => void }).midiSend = (b) =>
      listeners.forEach((f) => f({ data: new Uint8Array(b) }));
  });
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("./skillet/");
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running", { timeout: 15_000 });
  await expect(page.locator("#midi-status")).toHaveText("MIDI: Test MIDI input");
}

const midi = (page: Page, bytes: number[]) =>
  page.evaluate((b) => (window as unknown as { midiSend: (b: number[]) => void }).midiSend(b), bytes);
/** Light i of a row: its state classes ("c1", "c2 blink", "" off). */
const light = (page: Page, row: string, i: number) =>
  page
    .locator(`.${row} .kit-led`)
    .nth(i)
    .evaluate((el) => ["c1", "c2", "c3", "blink"].filter((c) => el.classList.contains(c)).join(" "));

test("the lights are on the panel; KB mode shows the octave in red", async ({ page }) => {
  await start(page);
  await expect(page.locator(".loc-lights .kit-led")).toHaveCount(8);
  await expect(page.locator(".step-lights .kit-led")).toHaveCount(8);
  await expect(page.locator(".tempo-light .kit-led")).toHaveCount(1);
  // Octave 4 at power up (row 40's octave law): light 4 red.
  await expect.poll(() => light(page, "loc-lights", 3)).toBe("c1");
  // The right arrow (computer key X) moves it up on release.
  await page.keyboard.press("KeyX");
  await expect.poll(() => light(page, "loc-lights", 4)).toBe("c1");
  expect(await light(page, "loc-lights", 3)).toBe("");
});

test("SHIFT + REC, then keys record steps and the step lights follow", async ({ page }) => {
  await start(page);
  // SHIFT (computer Shift) + RUN/STOP on the panel, let go at once: the record function.
  await page.keyboard.down("Shift");
  await page.locator('[data-control="run_stop"]').click();
  await page.keyboard.up("Shift");
  await expect.poll(() => light(page, "tempo-light", 0)).toBe("c3"); // solid yellow
  await expect.poll(() => light(page, "loc-lights", 0)).toBe("c2"); // page 1
  // Key A (C, step 1's key): step 1 is edited; key D (E): step 2 is edited, step 1 written.
  await page.keyboard.press("KeyA");
  await expect.poll(() => light(page, "step-lights", 0)).toBe("c1 blink");
  await page.keyboard.press("KeyD");
  await expect.poll(() => light(page, "step-lights", 1)).toBe("c1 blink");
  expect(await light(page, "step-lights", 0)).toBe("c1");
  // The knobs' legends follow the editing flag (S3.8): TEMPO is GATE while a step is edited.
  await expect(page.locator('[data-control="tempo"]')).toHaveAttribute("data-alt", "step_gate");
});

test("MIDI start and clock move the step lights", async ({ page }) => {
  await start(page);
  // An initialized pattern plays step 1 alone: SHIFT + SET END (key U), then SHIFT +
  // step 8 (key K) makes it eight steps [SM p.33–34].
  await page.keyboard.down("Shift");
  await page.keyboard.press("KeyU");
  await page.keyboard.press("KeyK");
  await page.keyboard.up("Shift");
  await midi(page, [0xfa]); // start
  // Three sixteenths of clock at 120 BPM (a tick every ~21 ms, as a host sends them);
  // the tempo light turns green on an external clock.
  let green = false;
  for (let i = 0; i < 6 * 3 + 1; i++) {
    await midi(page, [0xf8]);
    await page.waitForTimeout(21);
    green ||= (await light(page, "tempo-light", 0)) === "c2";
  }
  await expect.poll(() => page.locator("#current-step").getAttribute("data-step")).toBe("3");
  await expect.poll(() => light(page, "step-lights", 3)).toBe("c1");
  expect(await light(page, "step-lights", 0)).toBe("");
  expect(green).toBe(true);
  await midi(page, [0xfc]); // stop
  await expect.poll(() => page.locator("#current-step").getAttribute("data-step")).toBe("-1");
});

test("program change 3 through MIDI selects pattern 3", async ({ page }) => {
  await start(page);
  // Pattern memory: the data blocks (crates/skillet DATA: pattern, then banks 1–8).
  // Mark bank 1's pattern 3 so it is recognisable: its first value changed.
  const bank = await page.evaluate(async () => window.skilletRuntime.synth!.getData(1));
  const per = bank.length / 8;
  const marked = [...bank];
  marked[2 * per] = bank[2 * per] === 0 ? 1 : 0;
  await page.evaluate(async (m) => window.skilletRuntime.synth!.setData(1, m), marked);
  await midi(page, [0xc0, 2]); // program 3 (0-based 2), channel 1
  await expect
    .poll(async () => (await page.evaluate(async () => window.skilletRuntime.synth!.getData(0)))[0])
    .toBe(marked[2 * per]);
});

// S5.3: the step view edits the engine's active pattern (the render-relevant data block)
// and mirrors edits made in the engine.
test("a grid edit changes the engine's pattern block; the engine's pattern shows in the grid", async ({ page }) => {
  await start(page);
  await page.getByRole("button", { name: "Settings" }).click();
  await page.getByRole("checkbox", { name: "Extended features" }).check();
  await page.getByRole("button", { name: "Done" }).click();
  type W = { skilletRuntime: { synth: { getData(k: number): Promise<number[]>; setData(k: number, v: number[]): Promise<void> } } };
  const block = () => page.evaluate(() => (window as unknown as W).skilletRuntime.synth.getData(0));
  // A slow machine (CI's WebKit): the pattern poll's answer, read before an edit, arrives
  // after it. It must not undo the edit. Here the answers are held until released.
  type H = { held: (() => void)[]; hold: boolean };
  await page.evaluate(() => {
    const h = window as unknown as H;
    h.held = [];
    h.hold = true;
    const s = (window as unknown as W).skilletRuntime.synth;
    const read = s.getData.bind(s);
    s.getData = (k: number) =>
      read(k).then((v) => (h.hold ? new Promise<number[]>((r) => h.held.push(() => r(v))) : v));
  });
  // A poll (every 500 ms) reads the pattern before the edit; its answer waits.
  await expect.poll(() => page.evaluate(() => (window as unknown as H).held.length)).toBeGreaterThan(0);
  // Step 2 (values 11..17): note G4 (+7 semitones from 0 V), then the stale answer lands,
  // then accent and ratchet 3.
  await page.getByLabel("Step 2 note", { exact: true }).selectOption("7");
  await page.evaluate(() => {
    const h = window as unknown as H;
    h.hold = false;
    for (const go of h.held.splice(0)) go();
  });
  await page.waitForTimeout(50);
  await page.getByLabel("Step 2 accent", { exact: true }).check();
  await page.getByLabel("Step 2 ratchet", { exact: true }).selectOption("3");
  await expect.poll(async () => (await block()).slice(11, 18).map((x) => Math.round(x * 1000) / 1000)).toEqual([
    Math.round((7 / 12 + 1) * 1000) / 1000, 0, 1, 0, 0, 2, 1,
  ]);
  // The engine's side: the end moved to step 8 and step 5 resting, written there.
  const b = await block();
  b[0] = 7;
  b[4 + 4 * 7 + 3] = 1;
  await page.evaluate((v) => (window as unknown as W).skilletRuntime.synth.setData(0, v), b);
  await expect(page.getByLabel("Step 5 rest", { exact: true })).toBeChecked();
  await expect(page.locator(".step-grid td.past-end")).toHaveCount(24 * 6);
});

// S5.6: MIDI out of KB/GATE (kit NoteOut, D-136): while the sequencer runs, each note
// goes out at its pitch on the MIDI channel, velocity 95 unaccented, and the gate's fall
// (or the stop) ends it; off, nothing is sent.
test("MIDI out sends the sequencer's notes and ends each with its gate", async ({ page }) => {
  await start(page);
  const sent = () => page.evaluate(() => (window as unknown as { midiSent: number[][] }).midiSent.slice());
  const settings = async (on: boolean) => {
    await page.getByRole("button", { name: "Settings" }).click();
    const dialog = page.getByRole("dialog", { name: "Settings" });
    await dialog.locator('select[name="midiChannel"]').selectOption("2");
    await dialog.locator('input[name="midiOut"]').setChecked(on);
    await expect(dialog.locator('select[name="midiOutPort"] option')).toHaveText(["All outputs", "Test MIDI output"]);
    await page.keyboard.press("Escape");
  };
  await settings(true);
  await page.locator('[data-control="run_stop"]').click();
  await page.waitForTimeout(1500);
  await page.locator('[data-control="run_stop"]').click();
  await page.waitForTimeout(300);
  const m = await sent();
  const ons = m.filter((x) => x[0] === 0x91);
  // The power-up pattern: every step at −1 V (MIDI note 48), gate half a step.
  expect(ons.length).toBeGreaterThanOrEqual(3);
  for (const x of ons) expect(x).toEqual([0x91, 48, 95]);
  // Note-on, note-off, alternating: each gate's fall ends its note before the next.
  let open: number | undefined;
  for (const [st, note] of m) {
    if (st === 0x91) {
      expect(open).toBeUndefined();
      open = note;
    } else {
      expect(st).toBe(0x81);
      expect(note).toBe(open);
      open = undefined;
    }
  }
  expect(open).toBeUndefined();
  // Off: nothing more is sent.
  await settings(false);
  const before = (await sent()).length;
  await page.locator('[data-control="run_stop"]').click();
  await page.waitForTimeout(800);
  await page.locator('[data-control="run_stop"]').click();
  await page.waitForTimeout(300);
  expect((await sent()).length).toBe(before);
});
