// P10.4: note input. Computer keyboard, on-screen keyboard and Web MIDI all reach the
// engine through one router. Web MIDI is driven by a software input: the test replaces
// navigator.requestMIDIAccess with a fake access object whose one input delivers the
// messages the test sends (no virtual MIDI port exists on the test machine; a real
// device is checked by the user, H3). Chromium only (Web Audio, D-045).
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
    const access = { inputs: new Map([["fake-1", input]]), outputs: new Map(), onstatechange: null };
    Object.defineProperty(navigator, "requestMIDIAccess", { value: async () => access, configurable: true });
    (window as unknown as { midiSend: (b: number[]) => void }).midiSend = (b) =>
      listeners.forEach((f) => f({ data: new Uint8Array(b) }));
  });
  await page.goto("./fivefold/");
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running", { timeout: 15_000 });
  await expect(page.locator("#midi-status")).toHaveText("MIDI: Test MIDI input");
}

const held = (page: Page) => page.evaluate(() => window.fivefoldInput.router.held());
const level = (page: Page) =>
  page.evaluate(async () => {
    await new Promise((r) => setTimeout(r, 350));
    let peak = 0;
    for (let i = 0; i < 8; i++) {
      peak = Math.max(peak, window.fivefoldRuntime.level());
      await new Promise((r) => setTimeout(r, 25));
    }
    return peak;
  });
const midi = (page: Page, bytes: number[]) =>
  page.evaluate((b) => (window as unknown as { midiSend: (b: number[]) => void }).midiSend(b), bytes);

test("computer keyboard plays notes and shifts octaves", async ({ page }) => {
  await start(page);
  await page.keyboard.down("a");
  expect(await held(page)).toEqual([48]);
  expect(await level(page)).toBeGreaterThan(0.01);
  await page.keyboard.down("k");
  expect(await held(page)).toEqual([48, 60]);
  await page.keyboard.up("a");
  await page.keyboard.up("k");
  expect(await held(page)).toEqual([]);
  await page.keyboard.press("x");
  await page.keyboard.down("a");
  expect(await held(page)).toEqual([60]);
  await page.keyboard.up("a");
  await page.keyboard.press("z");
  await page.keyboard.press("z");
  await page.keyboard.down("w");
  expect(await held(page)).toEqual([37]);
  await page.keyboard.up("w");
});

test("on-screen keyboard plays while pressed and glides across keys", async ({ page }) => {
  await start(page);
  const c4 = page.locator('.osk-key[data-note="60"]');
  await c4.scrollIntoViewIfNeeded(); // below the panel (P11.1)
  const box = (await c4.boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height * 0.85);
  await page.mouse.down();
  expect(await held(page)).toEqual([60]);
  await expect(c4).toHaveClass(/down/);
  expect(await level(page)).toBeGreaterThan(0.01);
  const d4 = (await page.locator('.osk-key[data-note="62"]').boundingBox())!;
  await page.mouse.move(d4.x + d4.width / 2, d4.y + d4.height * 0.85);
  expect(await held(page)).toEqual([62]);
  await page.mouse.up();
  expect(await held(page)).toEqual([]);
});

test("MIDI notes, wheels and channel filter", async ({ page }) => {
  await start(page);
  await midi(page, [0x90, 60, 100]);
  expect(await held(page)).toEqual([60]);
  expect(await level(page)).toBeGreaterThan(0.01);
  await midi(page, [0x90, 60, 0]); // velocity 0 = note off
  expect(await held(page)).toEqual([]);
  await midi(page, [0xe0, 0x7f, 0x7f]); // full bend up
  await midi(page, [0xb0, 1, 127]); // mod wheel
  await midi(page, [0xb0, 64, 127]); // release pedal
  // Channel 2 only: channel 1 is ignored, channel 2 plays.
  await page.evaluate(() => (window.fivefoldInput.midi.channel = 2));
  await midi(page, [0x90, 64, 100]);
  expect(await held(page)).toEqual([]);
  await midi(page, [0x91, 64, 100]);
  expect(await held(page)).toEqual([64]);
  await midi(page, [0xb1, 123, 0]); // all notes off
  expect(await held(page)).toEqual([]);
});

test("a key held by two sources sounds until both release it", async ({ page }) => {
  await start(page);
  await midi(page, [0x90, 48, 100]);
  await page.keyboard.down("a");
  expect(await held(page)).toEqual([48]);
  await midi(page, [0x80, 48, 0]);
  expect(await held(page)).toEqual([48]);
  await page.keyboard.up("a");
  expect(await held(page)).toEqual([]);
});

test("MIDI clock, start, continue and stop reach the engine through the router", async ({ page }) => {
  await start(page);
  await page.evaluate(() => {
    const w = window as unknown as { realtimeSeen: number[] };
    w.realtimeSeen = [];
    const r = window.fivefoldInput.router;
    const orig = r.realtime.bind(r);
    r.realtime = (s: number) => {
      w.realtimeSeen.push(s);
      orig(s);
    };
  });
  for (const b of [0xfa, 0xf8, 0xfb, 0xfc, 0xfe]) await midi(page, [b]);
  // Active sensing (0xFE) is not forwarded; the engine (Fivefold ignores real-time
  // bytes) keeps playing.
  expect(await page.evaluate(() => (window as unknown as { realtimeSeen: number[] }).realtimeSeen)).toEqual([
    0xfa, 0xf8, 0xfb, 0xfc,
  ]);
  await midi(page, [0x90, 60, 100]);
  expect(await level(page)).toBeGreaterThan(0.01);
});

test("channel messages and song position reach the engine as messages (J4, ABI 8)", async ({ page }) => {
  await start(page);
  await page.evaluate(() => {
    const w = window as unknown as { seen: number[][] };
    w.seen = [];
    const r = window.fivefoldInput.router;
    const orig = r.message.bind(r);
    r.message = (s: number, d1: number, d2: number) => {
      w.seen.push([s, d1, d2]);
      orig(s, d1, d2);
    };
  });
  // Omni: pitch bend, CC 74, program change, channel pressure, poly pressure, song position.
  for (const m of [[0xe3, 0, 96], [0xb0, 74, 10], [0xc5, 7], [0xd0, 99], [0xa0, 60, 5], [0xf2, 16, 1]]) await midi(page, m);
  // Channel messages arrive with the channel nibble cleared (the host filters channels).
  expect(await page.evaluate(() => (window as unknown as { seen: number[][] }).seen)).toEqual([
    [0xe0, 0, 96],
    [0xb0, 74, 10],
    [0xc0, 7, 0],
    [0xd0, 99, 0],
    [0xa0, 60, 5],
    [0xf2, 16, 1],
  ]);
  // The engine still plays (Fivefold ignores what it does not use).
  await midi(page, [0x90, 60, 100]);
  expect(await level(page)).toBeGreaterThan(0.01);
});

