// DK12.2 (D-189, D-190): the MIDI DEVICE item. Added from Add → Outside gear; its port
// (by name), name and channel kept over a reload; a RECIPE track on a channel plays the
// gear on that channel and a lane lock sends its CC; STOP lets the knob's value back; a
// knob sends its CC; a knob learns its CC from the gear; removing the item ends its notes.
// A fake Web MIDI records what is sent. Chromium (WebKit in CI).
import { expect, test, type Page } from "@playwright/test";

type Sent = { port: string; data: number[]; at?: number; ts?: { contextTime?: number; performanceTime?: number }; now?: number };
type Face = { saveState(): Record<string, unknown>; restoreState(x: unknown): void };
type W = {
  sent: Sent[];
  fromGear(b: number[]): void;
  desk: {
    slots: (Face | undefined)[];
    view: { set(v: object): void };
    remove(slot: number): void;
  };
};
/** RECIPE's slot (the first sequencer slot) and the device's (the first device slot). */
const R = 18;
const D = 22;
const item = (slot: number, kind: string, x: number, y: number) => ({ slot, kind, x, y, midi: "off", theme: "desk" });
const device = (page: Page) => page.locator('[data-module="mididevice"]');
const sent = (page: Page) => page.evaluate(() => (window as unknown as W).sent);
const has = (page: Page, port: string, data: number[]) =>
  expect.poll(async () => (await sent(page)).some((m) => m.port === port && m.data.join() === data.join()), { timeout: 10_000 }).toBe(true);

/** A Web MIDI with two outputs that record what they are sent, and one input. */
async function fakeMidi(page: Page): Promise<void> {
  await page.addInitScript(() => {
    const w = window as unknown as W;
    w.sent = [];
    const out = (name: string) => ({
      id: name,
      name,
      send: (data: number[], at?: number) => {
        // With the output clock as the page read it (DK12.11: the stamps are checked).
        let stamp: AudioTimestamp | undefined;
        try {
          stamp = (w as unknown as { desk: { ctx(): AudioContext | undefined } }).desk.ctx()?.getOutputTimestamp();
        } catch {
          stamp = undefined;
        }
        w.sent.push({ port: name, data: [...data], at, ts: stamp && { contextTime: stamp.contextTime, performanceTime: stamp.performanceTime }, now: performance.now() });
        // DK12.5: gear on port A that answers a note with a short burst on the desk's input,
        // heard `echo` ms after the note.
        const e = (w as unknown as { echo?: number }).echo;
        if (e === undefined || name !== "Test synth A" || (data[0] & 0xf0) !== 0x90 || !data[2]) return;
        const d = (w as unknown as { desk: { ctx(): AudioContext; host(): { node: AudioNode } } }).desk;
        const c = d.ctx();
        const ts = c.getOutputTimestamp();
        const when = ts.contextTime! + ((at ?? performance.now()) + e - ts.performanceTime!) / 1000;
        const src = c.createConstantSource();
        src.offset.value = 0.5;
        src.connect(d.host().node);
        src.start(when);
        src.stop(when + 0.02);
      },
    });
    const input: { id: string; name: string; onmidimessage: ((e: { data: Uint8Array }) => void) | null } = { id: "keys", name: "Test keys", onmidimessage: null };
    const access = {
      inputs: new Map([["keys", input]]),
      outputs: new Map([
        ["a", out("Test synth A")],
        ["b", out("Test synth B")],
      ]),
      onstatechange: null,
      addEventListener: () => {},
    };
    Object.defineProperty(navigator, "requestMIDIAccess", { value: async () => access, configurable: true });
    w.fromGear = (b) => input.onmidimessage?.({ data: new Uint8Array(b) });
  });
}

async function open(page: Page, items: ReturnType<typeof item>[]): Promise<void> {
  await fakeMidi(page);
  await page.setViewportSize({ width: 1800, height: 1200 });
  await page.goto("./desk/");
  await page.evaluate(
    ([items]) => {
      localStorage.clear();
      localStorage.setItem("desk.v1", JSON.stringify({ v: 2, items, theme: "black" }));
      localStorage.setItem("desk.tempo.v1", JSON.stringify({ bpm: 120, source: "internal" }));
    },
    [items] as const,
  );
  await page.reload();
}
const startAudio = async (page: Page) => {
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
};
const face = (page: Page, slot: number, x: unknown) =>
  page.evaluate(([slot, x]) => (window as unknown as W).desk.slots[slot as number]!.restoreState(x), [slot, x] as const);
/** The device: on port A, channel 1, one knob (CC 74 "Cutoff", 40 on every channel). */
const GEAR = { v: 1, name: "Groove", port: "Test synth A", channel: 1, knobs: [{ label: "Cutoff", cc: 74, values: Array(16).fill(40) }] };
/** RECIPE: track 1 on the device, channel 3; notes at steps 1 and 5, a lock on the
 * track's own CC 74 at step 5. */
function recipeFace(gate: number) {
  const tracks = Array.from({ length: 8 }, () => ({ target: null as number | null, mute: false, solo: false, transpose: 0, channel: null as number | null }));
  tracks[0] = { target: D, mute: false, solo: false, transpose: 0, channel: 3 };
  const tp = () => ({ len: 16, speed: 4, note: 60, vel: 100, gate: 0.5, steps: {}, lanes: [], lfos: [] });
  const t0 = { ...tp(), gate, steps: { 0: {}, 4: { l: { 0: 100 } } }, lanes: [{ slot: null, control: "cc74" }] };
  const pattern = { tracks: [t0, ...Array.from({ length: 7 }, tp)], swing: 50, cycle: 0 };
  return { v: 1, tracks, patterns: [pattern, ...Array(15).fill(null)], pattern: 0, chain: [], seed: 1 };
}
const play = (page: Page) => page.getByRole("button", { name: "Play", exact: true }).click();
const stop = (page: Page) => page.getByRole("button", { name: "Stop", exact: true }).click();

test("Add → Outside gear → MIDI device: port, name and channel, kept over a reload", async ({ page }) => {
  await open(page, []);
  await page.locator(".desk-add > summary").click();
  await page.getByRole("group", { name: "Outside gear" }).getByRole("button", { name: "Add MIDI device" }).click();
  await expect(device(page)).toHaveCount(1);
  await expect(device(page).getByRole("heading", { name: "MIDI device 1" })).toBeVisible();
  const port = device(page).getByRole("combobox", { name: "MIDI port" });
  await expect(port.locator("option")).toHaveText(["— no port —", "Test synth A", "Test synth B"]);
  await port.selectOption("Test synth B");
  await device(page).getByRole("textbox", { name: "Device name" }).fill("Groove");
  await device(page).getByRole("textbox", { name: "Device name" }).press("Enter");
  await expect(device(page).getByRole("heading", { name: "Groove" })).toBeVisible();
  await device(page).getByRole("combobox", { name: "MIDI channel" }).selectOption("10");
  await page.evaluate(() => window.dispatchEvent(new Event("pagehide")));
  await page.reload();
  await expect(device(page).getByRole("heading", { name: "Groove" })).toBeVisible();
  await expect(device(page).getByRole("combobox", { name: "MIDI channel" })).toHaveValue("10");
  // The port is found again once Web MIDI is asked (Start audio).
  await expect(device(page).locator(".device-status")).toHaveText("Start audio to reach the MIDI ports.");
  await startAudio(page);
  await expect(device(page).getByRole("combobox", { name: "MIDI port" })).toHaveValue("Test synth B");
  await expect(device(page).locator(".device-status")).toHaveText("On Test synth B, channel 10.");
});

test("a RECIPE track on channel 3 plays the gear on channel 3; a lock sends its CC; STOP sends the knob's value back", async ({ page }) => {
  await open(page, [item(R, "recipe", 0, 0), item(D, "mididevice", 0, 900)]);
  await face(page, D, GEAR);
  await startAudio(page);
  await face(page, R, recipeFace(0.5));
  // The host's records as they reach the page: [frame, status, data1].
  await page.evaluate(() => {
    const w = window as unknown as { frames: number[][]; desk: { host(): { onMidi?: (d: Float64Array, n: number) => void } } };
    w.frames = [];
    const h = w.desk.host();
    const take = h.onMidi!;
    h.onMidi = (d, n) => {
      for (let k = 0; k < n; k++) w.frames.push([d[k * 5], d[k * 5 + 2], d[k * 5 + 3]]);
      take(d, n);
    };
  });
  // The track's channel menu shows on the device's track.
  await expect(page.getByRole("combobox", { name: "Track 1 MIDI channel" })).toHaveValue("3");
  await play(page);
  await has(page, "Test synth A", [0x92, 60, 100]);
  await has(page, "Test synth A", [0x82, 60, 0]);
  await has(page, "Test synth A", [0xb2, 74, 100]);
  // Notes are stamped with the time their frame is heard (in the page's clock), within
  // 1 ms; one already due goes at once (no stamp).
  const on = (await sent(page)).find((m) => m.data[0] === 0x92)!;
  const f = await page.evaluate(() => (window as unknown as { frames: number[][] }).frames.find((r) => r[1] === 0x92 && r[2] === 60)![0]);
  const rate = await page.evaluate(() => (window as unknown as { desk: { ctx(): AudioContext } }).desk.ctx().sampleRate);
  const heard = on.ts!.performanceTime! + (f / rate - on.ts!.contextTime!) * 1000;
  if (on.at === undefined) expect(heard).toBeLessThanOrEqual(on.now! + 1);
  else expect(Math.abs(on.at - heard)).toBeLessThanOrEqual(1);
  await stop(page);
  await has(page, "Test synth A", [0xb2, 74, 40]);
  // Nothing went to the other port.
  expect((await sent(page)).every((m) => m.port === "Test synth A")).toBe(true);
});

test("a knob sends its CC; Learn takes the CC of a knob turned on the gear", async ({ page }) => {
  await open(page, [item(D, "mididevice", 0, 0)]);
  await face(page, D, GEAR);
  await startAudio(page);
  const knob = device(page).getByRole("slider", { name: "Cutoff" });
  await knob.focus();
  await knob.press("End");
  await has(page, "Test synth A", [0xb0, 74, 127]);
  await device(page).getByRole("button", { name: "Learn knob 1's CC from the gear" }).click();
  await page.evaluate(() => (window as unknown as W).fromGear([0xb0, 21, 5]));
  await expect(device(page).getByRole("spinbutton", { name: "Knob 1 CC number" })).toHaveValue("21");
  await expect(device(page).getByRole("button", { name: "Learn knob 1's CC from the gear" })).toHaveAttribute("aria-pressed", "false");
  // The knob now turns CC 21.
  const k21 = device(page).getByRole("slider", { name: "Cutoff" });
  await k21.focus();
  await k21.press("Home");
  await has(page, "Test synth A", [0xb0, 21, 0]);
});

test("removing the item ends the notes it holds, with All Notes Off", async ({ page }) => {
  await open(page, [item(R, "recipe", 0, 0), item(D, "mididevice", 0, 900)]);
  await face(page, D, GEAR);
  await startAudio(page);
  // A gate of 16 steps: the first note is still held when the item goes.
  await face(page, R, recipeFace(16));
  await play(page);
  await has(page, "Test synth A", [0x92, 60, 100]);
  await page.evaluate((d) => (window as unknown as W).desk.remove(d), D);
  await has(page, "Test synth A", [0x82, 60, 0]);
  await has(page, "Test synth A", [0xb2, 123, 0]);
});

test("DK12.3: the Clock menu sends the desk's clock to a ticked port; not while the desk follows MIDI clock; kept over a reload", async ({ page }) => {
  await open(page, []);
  await startAudio(page);
  await page.locator(".desk-clock-menu > summary").click();
  const ports = page.getByRole("group", { name: "Send clock to MIDI ports" });
  const a = ports.getByRole("checkbox", { name: "Send clock to Test synth A" });
  await expect(ports.getByRole("checkbox")).toHaveCount(2);
  await a.check();
  await play(page);
  await has(page, "Test synth A", [0xfa]);
  await has(page, "Test synth A", [0xf8]);
  await stop(page);
  await has(page, "Test synth A", [0xfc]);
  // Only the ticked port.
  expect((await sent(page)).every((m) => m.port === "Test synth A")).toBe(true);
  // Following MIDI clock: no clock out, the box greyed.
  await page.getByRole("combobox", { name: "Clock source" }).selectOption("midi");
  await expect(a).toBeDisabled();
  await page.getByRole("combobox", { name: "Clock source" }).selectOption("internal");
  await expect(a).toBeEnabled();
  await page.reload();
  await startAudio(page);
  await page.locator(".desk-clock-menu > summary").click();
  await expect(page.getByRole("group", { name: "Send clock to MIDI ports" }).getByRole("checkbox", { name: "Send clock to Test synth A" })).toBeChecked();
});

test("DK12.4: LINE UP comes on once a port in use has a HEARD AFTER, delays the instruments only, and can be switched off", async ({ page }) => {
  type L = { on: boolean; ms: number; frames: number; slots: number[] };
  const lineup = () => page.evaluate(() => (window as unknown as { desk: { lineup(): L } }).desk.lineup());
  await open(page, [item(0, "kettle", 0, 0), item(1, "delay", 1000, 0), item(D, "mididevice", 0, 900)]);
  await face(page, D, GEAR);
  await startAudio(page);
  const btn = page.getByRole("button", { name: "Line up: delay the desk's instruments to meet outside gear" });
  await expect(btn).toHaveAttribute("aria-pressed", "false");
  expect((await lineup()).ms).toBe(0);
  await page.locator(".desk-clock-menu > summary").click();
  const heard = page.getByRole("spinbutton", { name: "Test synth A heard after (ms)" });
  await heard.fill("30");
  await heard.press("Enter");
  await expect(btn).toHaveAttribute("aria-pressed", "true");
  const out = await page.evaluate(() => {
    const c = (window as unknown as { desk: { ctx(): AudioContext } }).desk.ctx();
    return ((c.outputLatency || c.baseLatency || 0) * 1000) as number;
  });
  const l = await lineup();
  expect(l.ms).toBe(Math.min(150, Math.max(0, Math.round(35 - out))));
  expect(l.frames).toBe(Math.round((l.ms * 48000) / 1000));
  // Kettle (an instrument) is delayed, the DELAY pedal (audio in and out) is not.
  expect(l.slots).toEqual([0]);
  await expect(page.getByRole("status", { name: "Desk delay" }).or(page.locator(".desk-lineup-ms"))).toHaveText(`+${l.ms} ms`);
  // Switched off: no delay, kept over a reload.
  await btn.click();
  await expect(btn).toHaveAttribute("aria-pressed", "false");
  expect((await lineup()).ms).toBe(0);
  await page.reload();
  await expect(page.getByRole("button", { name: "Line up: delay the desk's instruments to meet outside gear" })).toHaveAttribute("aria-pressed", "false");
});

test("DK12.6: a RECIPE track on a device picks a program change for the pattern; it reaches the program", async ({ page }) => {
  type P = { program(): { patterns: { tracks: { program?: number }[] }[] }; saveState(): { patterns: ({ tracks: { pc?: number }[] } | null)[] } };
  await open(page, [item(R, "recipe", 0, 0), item(D, "mididevice", 0, 900)]);
  await face(page, D, GEAR);
  const recipe = page.locator('[data-module="recipe"]');
  await recipe.getByRole("combobox", { name: "Track 1 plays" }).selectOption({ label: "Groove" });
  const ed = recipe.locator(".recipe-editor");
  await ed.getByRole("tab", { name: "Track" }).click();
  const pc = ed.getByRole("combobox", { name: "Program change when this pattern starts" });
  await expect(pc).toHaveValue("");
  await pc.selectOption({ label: "5" });
  const got = await page.evaluate((r) => {
    const m = (window as unknown as { desk: { slots: P[] } }).desk.slots[r];
    return [m.saveState().patterns[0]!.tracks[0].pc, m.program().patterns[0].tracks[0].program];
  }, R);
  expect(got).toEqual([4, 4]);
  // A track on an instrument has no program menu.
  await recipe.getByRole("combobox", { name: "Track 1 plays" }).selectOption({ label: "— none —" });
  await ed.getByRole("tab", { name: "Track" }).click();
  await expect(ed.getByRole("combobox", { name: "Program change when this pattern starts" })).toHaveCount(0);
});

test("DK12.5: MEASURE times the gear's answer through the Input item and sets HEARD AFTER; no answer says so", async ({ page, browserName }) => {
  await open(page, [item(17, "input", 0, 0), item(D, "mididevice", 0, 900)]);
  await face(page, D, GEAR);
  await startAudio(page);
  // The browser's own lag from a source to the host's input (WebKit adds a fixed one):
  // a burst at a known time, its onset found by the host as MEASURE finds it.
  const lag = await page.evaluate(async () => {
    const d = (window as unknown as { desk: { ctx(): AudioContext; host(): { node: AudioNode; onset(t: number, from: number, until: number): Promise<number> } } }).desk;
    const c = d.ctx();
    const when = c.currentTime + 0.2;
    const src = c.createConstantSource();
    src.offset.value = 0.5;
    src.connect(d.host().node);
    src.start(when);
    src.stop(when + 0.02);
    const f = await d.host().onset(0.05, Math.round((when - 0.05) * c.sampleRate), Math.round((when + 0.3) * c.sampleRate));
    await new Promise((r) => setTimeout(r, 300));
    return { ms: f < 0 ? NaN : (f / c.sampleRate - when) * 1000, quantum: (128 / c.sampleRate) * 1000 };
  });
  expect(lag.ms).toBeGreaterThanOrEqual(-0.05);
  expect(lag.ms).toBeLessThanOrEqual(2 * lag.quantum + 0.05);
  // How far the browser's output clock wobbles against the page's clock between readings
  // (the fake gear and MEASURE each take one): none in Chromium, a few ms in WebKit.
  const wobble = await page.evaluate(async () => {
    const c = (window as unknown as { desk: { ctx(): AudioContext } }).desk.ctx();
    const off: number[] = [];
    for (let k = 0; k < 50; k++) {
      const ts = c.getOutputTimestamp();
      off.push(ts.contextTime! * 1000 - ts.performanceTime!);
      await new Promise((r) => setTimeout(r, 20));
    }
    return Math.max(...off) - Math.min(...off);
  });
  test.info().annotations.push({ type: "clock wobble (ms)", description: wobble.toFixed(2) });
  expect(wobble).toBeLessThan(10);
  await page.evaluate(() => ((window as unknown as { echo: number }).echo = 37));
  await page.locator(".desk-clock-menu > summary").click();
  await page.getByRole("button", { name: "Measure Test synth A" }).click();
  const msg = page.getByRole("status", { name: "Test synth A measure" });
  await expect(msg).toHaveText(/^\d+ ms \(spread [\d.]+ ms\)/, { timeout: 15_000 });
  const ms = Number(/^(\d+)/.exec((await msg.textContent())!)![1]);
  // The gear's 37 ms and the browser's own lag, which a player hears too. WebKit gets one
  // render quantum more: its lag moves by up to a quantum between the calibration burst
  // and the takes (4 ms off in 3 of 4 CI runs; D-198). Chromium stays at 3 ms + wobble.
  const quantum = browserName === "webkit" ? lag.quantum : 0;
  test.info().annotations.push({ type: "MEASURE error (ms)", description: (ms - (37 + lag.ms)).toFixed(2) });
  expect(Math.abs(ms - (37 + lag.ms))).toBeLessThanOrEqual(3 + wobble + quantum);
  await expect(page.getByRole("spinbutton", { name: "Test synth A heard after (ms)" })).toHaveValue(String(ms));
  // The note went out on the device's channel (1), five times.
  expect((await sent(page)).filter((m) => m.port === "Test synth A" && m.data[0] === 0x90 && m.data[2] === 127).length).toBe(5);
  // Port B does not answer.
  await page.getByRole("button", { name: "Measure Test synth B" }).click();
  await expect(page.getByRole("status", { name: "Test synth B measure" })).toHaveText(/^No sound came back within 0.5 s/, { timeout: 15_000 });
});

test("DK12.11: a browser with no Web MIDI: the item says so", async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(Navigator.prototype, "requestMIDIAccess", { value: undefined, configurable: true });
  });
  await page.setViewportSize({ width: 1800, height: 1200 });
  await page.goto("./desk/");
  await page.evaluate((items) => {
    localStorage.clear();
    localStorage.setItem("desk.v1", JSON.stringify({ v: 2, items, theme: "black" }));
  }, [item(D, "mididevice", 0, 0)]);
  await page.reload();
  await startAudio(page);
  await expect(device(page).locator(".device-status")).toHaveText("This browser has no Web MIDI: use a Chromium browser or Firefox to reach outside gear.");
});

