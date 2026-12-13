// W5.1: the Whisk page with audio. Eight bit lights per sequencer on the panel; RUN moves
// the play head; TRIGGER on the initialized panel sounds (above −40 dBFS); MIDI data lights
// the MIDI IN socket; a saved program keeps the sequencer state the bit buttons changed.
// Web MIDI is a fake access object (as colander-page.spec.ts).
import { expect, test, type Page } from "@playwright/test";
import { openPrograms } from "./support/programs";

async function start(page: Page) {
  await page.addInitScript(() => {
    if (!sessionStorage.getItem("kept")) localStorage.clear();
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
  await page.goto("./whisk/");
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running", { timeout: 15_000 });
  await expect(page.locator("#midi-status")).toHaveText("MIDI: Test MIDI input");
}

const midi = (page: Page, bytes: number[]) =>
  page.evaluate((b) => (window as unknown as { midiSend: (b: number[]) => void }).midiSend(b), bytes);
type W = { whiskRuntime: { level(): number; synth: { getData(k: number): Promise<number[]> } } };
const heads = (page: Page) => page.locator("#current-step").getAttribute("data-heads");

test("eight bit lights per sequencer sit on the panel; the play head shows", async ({ page }) => {
  await start(page);
  await expect(page.locator(".seq1-bits .kit-led")).toHaveCount(8);
  await expect(page.locator(".seq2-bits .kit-led")).toHaveCount(8);
  await expect.poll(() => heads(page)).toBe("0,0");
  await expect(page.locator(".seq1-bits .kit-led").first()).toHaveClass(/\bc2\b/);
});

test("RUN moves the play-head light; RUN off stops it", async ({ page }) => {
  await start(page);
  await page.locator('[data-control="run"]').click();
  const seen = new Set<string | null>();
  for (let i = 0; i < 60 && seen.size < 3; i++) {
    seen.add(await heads(page));
    await page.waitForTimeout(50);
  }
  expect(seen.size).toBeGreaterThanOrEqual(3);
  await page.locator('[data-control="run"]').click();
  await page.waitForTimeout(300);
  const held = await heads(page);
  await page.waitForTimeout(600);
  expect(await heads(page)).toBe(held);
});

test("TRIGGER on the initialized panel sounds above −40 dBFS", async ({ page }) => {
  await start(page);
  let best = 0;
  for (let i = 0; i < 10 && best <= 0.01; i++) {
    await page.locator('[data-control="trigger"]').click();
    for (let j = 0; j < 10; j++) {
      best = Math.max(best, await page.evaluate(() => (window as unknown as W).whiskRuntime.level()));
      await page.waitForTimeout(15);
    }
  }
  expect(20 * Math.log10(best)).toBeGreaterThan(-40);
});

test("MIDI data lights the MIDI IN socket for a moment", async ({ page }) => {
  await start(page);
  const socket = page.locator('#patchbay [data-fixed-jack="in_midi"] .pb-light');
  await expect(socket).not.toHaveClass(/\bon\b/);
  await midi(page, [0x94, 60, 100]);
  expect(await socket.evaluate((el) => el.classList.contains("on"))).toBe(true);
  await expect(socket).not.toHaveClass(/\bon\b/);
});

test("a saved program keeps the sequencer state the bit buttons changed", async ({ page }) => {
  await start(page);
  // Programs keep the state at 1e-4 (as Skillet's pattern).
  const seq = () =>
    page.evaluate(async () => (await (window as unknown as W).whiskRuntime.synth.getData(0)).map((x) => Math.round(x * 1e4) / 1e4).join(","));
  const before = await seq();
  await page.locator('[data-control="bit_flip_1"]').click();
  await expect.poll(seq).not.toBe(before);
  const flipped = await seq();
  // The page reads the state back and marks the program edited.
  await expect(page.locator("#program-edited")).toBeVisible();
  await openPrograms(page);
  await page.getByLabel("Program name").fill("Flipped");
  await page.getByRole("button", { name: "Save as" }).click();
  await expect(page.locator("#program-name")).toHaveText("Flipped");
  await expect(page.locator("#program-edited")).toBeHidden();
  await page.evaluate(() => sessionStorage.setItem("kept", "1"));
  await page.reload();
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running", { timeout: 15_000 });
  await expect.poll(seq).toBe(before); // a reload starts from the power-on state
  await openPrograms(page);
  await page.locator(".prog-list").getByText("Flipped", { exact: true }).click();
  await expect.poll(seq).toBe(flipped);
});

// W5.2: the sequencer strip, the selectors following the engine, MIDI clock and notes.
const data = (page: Page) =>
  page.evaluate(async () => (await (window as unknown as W).whiskRuntime.synth.getData(0)).map((x) => Math.round(x * 1e4) / 1e4).join(","));
/** Holds panel button `held` (a pointer of its own) while clicking `press`. */
async function combo(page: Page, held: string, press: string) {
  const el = page.locator(`[data-control="${held}"]`);
  await el.dispatchEvent("pointerdown", { pointerId: 7, pointerType: "mouse", button: 0, isPrimary: false });
  await page.waitForTimeout(60);
  await page.locator(`[data-control="${press}"]`).click();
  await page.waitForTimeout(60);
  await el.dispatchEvent("pointerup", { pointerId: 7, pointerType: "mouse", button: 0, isPrimary: false });
  await page.waitForTimeout(60);
}

test("each strip control acts on the engine", async ({ page }) => {
  await start(page);
  await expect(page.locator('[data-section="strip"] [data-control]')).toHaveCount(13);
  const act = async (id: string) => {
    const before = await data(page);
    await page.locator(`[data-control="${id}"]`).click();
    await expect.poll(() => data(page), { message: id }).not.toBe(before);
  };
  // Every press reaches the engine before the next state is read.
  for (const k of [1, 2]) {
    await act(`bit_flip_${k}`);
    await act(`length_${k}`);
    await act(`length_reset_${k}`);
    await act(`bit_shift_${k}`);
    await act(`rotate_reset_${k}`);
    await act(`write_ahead_${k}`);
    // The offset write head blinks.
    await expect(page.locator(`.seq${k}-bits .kit-led.blink`)).toHaveCount(1);
    await act(`write_reset_${k}`);
    await expect(page.locator(`.seq${k}-bits .kit-led.blink`)).toHaveCount(0);
  }
  // The buffer: save (the buffer block fills), clear (no bit left), recall (the bits again).
  const buffer = () => page.evaluate(async () => (await (window as unknown as W).whiskRuntime.synth.getData(1))[0]);
  await page.locator('[data-control="buffer_save"]').click();
  await expect.poll(buffer).toBe(1);
  // Set bits: the first 16 values of the sequencer block (D-134), 1 for a set bit.
  const set = async () => (await data(page)).split(",").slice(0, 16).filter((x) => x === "1").length;
  const saved = await set();
  expect(saved).toBeGreaterThan(0);
  await page.locator('[data-control="buffer_clear"]').click();
  await expect.poll(set).toBe(0);
  await page.locator('[data-control="buffer_recall"]').click();
  await expect.poll(set).toBe(saved);
});

test("the QTZ and MIDI division selectors set the engine and follow the panel's combos", async ({ page }) => {
  await start(page);
  const qtz = page.locator('[data-control="qtz_select"]');
  await qtz.focus();
  await page.keyboard.press("End");
  await expect(qtz).toHaveAttribute("aria-valuetext", /Quads/);
  // BIT SHIFT 1 held + LENGTH 1: one mode down; the selector follows.
  await combo(page, "bit_shift_1", "length_1");
  await expect(qtz).toHaveAttribute("aria-valuenow", "14");
  await expect(qtz).toHaveAttribute("aria-valuetext", /Handpan/);
  const div = page.locator('[data-control="midi_division"]');
  await expect(div).toHaveAttribute("aria-valuetext", /1\/16/);
  await combo(page, "bit_shift_2", "bit_flip_2");
  await expect(div).toHaveAttribute("aria-valuetext", /1\/16T/);
});

test("MIDI start and clock run the sequencers and move the lights; stop stops RUN", async ({ page }) => {
  await start(page);
  const run = page.locator('[data-control="run"]');
  await midi(page, [0xfa]);
  await expect(run).toHaveAttribute("aria-pressed", "true");
  await expect.poll(() => heads(page)).toBe("0,0");
  // 1/16 (6 ticks a step): 13 ticks move the heads by two steps.
  for (let i = 0; i < 13; i++) {
    await midi(page, [0xf8]);
    await page.waitForTimeout(21);
  }
  await expect.poll(() => heads(page)).toBe("2,2");
  await midi(page, [0xfc]);
  await expect(run).toHaveAttribute("aria-pressed", "false");
});

test("MIDI notes on the set channel transpose and (stopped) trigger; another channel does neither", async ({ page }) => {
  await page.addInitScript(() => {
    if (!sessionStorage.getItem("set")) {
      sessionStorage.setItem("set", "1");
      localStorage.clear();
      localStorage.setItem("whisk.settings.v1", JSON.stringify({ midiChannel: 3 }));
      sessionStorage.setItem("kept", "1");
    }
  });
  await start(page);
  const r = page.locator("#current-step");
  const level = () => page.evaluate(() => (window as unknown as W).whiskRuntime.level());
  /** The loudest level over the next ~300 ms. */
  const peak = async () => {
    let best = 0;
    for (let j = 0; j < 20; j++) {
      best = Math.max(best, await level());
      await page.waitForTimeout(15);
    }
    return best;
  };
  await expect.poll(() => r.getAttribute("data-transpose")).toBe("0");
  await midi(page, [0x92, 62, 100]); // channel 3
  expect(20 * Math.log10(await peak())).toBeGreaterThan(-40);
  await expect.poll(() => r.getAttribute("data-transpose")).toBe("2");
  await expect.poll(level, { timeout: 15_000 }).toBeLessThan(0.001);
  await midi(page, [0x90, 67, 100]); // channel 1
  expect(await peak()).toBeLessThan(0.001);
  expect(await r.getAttribute("data-transpose")).toBe("2");
});

// W5.5a: a read of the engine's data that overlaps a program load is dropped.
test("a program loaded while a slow data read is in flight keeps its state and is not edited", async ({ page }) => {
  await start(page);
  // Each read takes the engine's blocks now and answers 400 ms later, so reads overlap
  // every load (the page polls every 500 ms).
  await page.evaluate(() => {
    const s = (window as unknown as W).whiskRuntime.synth;
    const get = s.getData.bind(s);
    s.getData = async (k: number) => {
      const r = await get(k);
      await new Promise((ok) => setTimeout(ok, 400));
      return r;
    };
  });
  await page.locator('[data-control="bit_flip_1"]').click();
  await expect(page.locator("#program-edited")).toBeVisible();
  await openPrograms(page);
  await page.locator(".prog-list").getByText("First Steps", { exact: true }).click();
  await expect(page.locator("#program-name")).toHaveText("First Steps");
  // Watch the edited mark for two seconds: it never shows.
  const shown = await page.evaluate(
    () =>
      new Promise<boolean>((done) => {
        const mark = document.querySelector<HTMLElement>("#program-edited")!;
        let seen = false;
        const t = setInterval(() => (seen ||= mark.checkVisibility()), 20);
        setTimeout(() => (clearInterval(t), done(seen)), 2000);
      }),
  );
  expect(shown).toBe(false);
});

test("RUN does not flick back after a click while the engine catches up", async ({ page }) => {
  await start(page);
  const run = page.locator('[data-control="run"]');
  for (const want of [true, false, true]) {
    await run.click();
    const flicked = await page.evaluate(
      (w) =>
        new Promise<boolean>((done) => {
          const p = (window as unknown as { whiskPanel: { get(id: string): unknown } }).whiskPanel;
          let bad = false;
          const t = setInterval(() => (bad ||= p.get("run") !== w), 5);
          setTimeout(() => (clearInterval(t), done(bad)), 600);
        }),
      want,
    );
    expect(flicked).toBe(false);
  }
});

// W5.5b: the settings reach the running engine (read back through the debug hook).
type Dbg = { whiskRuntime: { synth: { debug(): Promise<{ settings: Record<string, unknown>; seed: string }> } } };
const engine = (page: Page) => page.evaluate(async () => await (window as unknown as Dbg).whiskRuntime.synth.debug());

test("CV polarity, RESET IN recall, the MIDI channel and the seed reach the engine", async ({ page }) => {
  await start(page);
  expect((await engine(page)).settings).toMatchObject({ midiChannel: 0, cvUnipolar: false, resetRecall: false });
  await page.getByRole("button", { name: "Settings" }).click();
  const sheet = page.getByRole("dialog", { name: "Settings" });
  await sheet.getByLabel("MIDI channel").selectOption("5");
  await sheet.getByLabel(/SEQ CV outputs 0 to \+5 V/).check();
  await sheet.getByLabel(/RESET IN recalls the buffer/).check();
  await expect
    .poll(async () => (await engine(page)).settings)
    .toMatchObject({ midiChannel: 5, cvUnipolar: true, resetRecall: true });
  // The seed reaches the engine when it is created (after a reload).
  const field = sheet.getByRole("textbox", { name: /Random seed/ });
  await field.fill("c0ffee");
  await field.press("Tab");
  await page.evaluate(() => sessionStorage.setItem("kept", "1"));
  await page.reload();
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running", { timeout: 15_000 });
  const after = await engine(page);
  expect(after.seed).toBe("c0ffee");
  expect(after.settings).toMatchObject({ midiChannel: 5, cvUnipolar: true, resetRecall: true });
});
