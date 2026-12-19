// DK6.1: the Input item. A browser input device (Chromium's fake one here) goes into the
// desk host's own input; patched from the item's OUT it reaches a pedal and the mix,
// unpatched it reaches nothing. Off until a device is chosen; a refused permission says so.
// Audio: Chromium (the fake device is Chromium's).
import { expect, test, type Page } from "@playwright/test";

test.use({
  launchOptions: { args: ["--use-fake-ui-for-media-stream", "--use-fake-device-for-media-stream"] },
  permissions: ["microphone"],
});

type Item = { slot: number; kind: string; x: number; y: number; midi: string; theme: string };
const item = (slot: number, kind: string, x: number, y: number): Item => ({ slot, kind, x, y, midi: "off", theme: "desk" });
type W = {
  desk: { slots: { synth?: unknown; open?: boolean }[]; out: () => AudioNode; ctx: () => AudioContext; hostAudio: () => unknown[] };
  deskPost: AnalyserNode;
  gumCalls: number;
};

/** A desk of `items`, counting getUserMedia calls; `refuse` makes the browser refuse. */
async function open(page: Page, items: Item[], refuse = false, audio: object[] = []): Promise<void> {
  await page.addInitScript((refuse) => {
    const w = window as unknown as W;
    w.gumCalls = 0;
    const md = navigator.mediaDevices;
    const real = md.getUserMedia.bind(md);
    md.getUserMedia = (c?: MediaStreamConstraints) => {
      w.gumCalls++;
      return refuse ? Promise.reject(new DOMException("Permission denied", "NotAllowedError")) : real(c);
    };
  }, refuse);
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate(
    ([items, audio]) => {
      localStorage.clear();
      localStorage.setItem("desk.v1", JSON.stringify({ v: 3, items, theme: "black" }));
      localStorage.setItem("desk.audio.v1", JSON.stringify(audio));
    },
    [items, audio] as const,
  );
  await page.reload();
}

async function startAudio(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await page.evaluate(() => {
    const w = window as unknown as W;
    const post = w.desk.ctx().createAnalyser();
    post.fftSize = 2048;
    w.desk.out().connect(post);
    w.deskPost = post;
  });
}

/** The largest |sample| of the desk's mix over `ms` (the fake device beeps once a second). */
const peak = (page: Page, ms = 1500) =>
  page.evaluate(async (ms) => {
    const a = (window as unknown as W).deskPost;
    const buf = new Float32Array(a.fftSize);
    let m = 0;
    const end = performance.now() + ms;
    while (performance.now() < end) {
      a.getFloatTimeDomainData(buf);
      for (const v of buf) m = Math.max(m, Math.abs(v));
      await new Promise((r) => setTimeout(r, 15));
    }
    return m;
  }, ms);

/** The loudest the Input item's left meter reads over `ms`, dBFS. */
const inputMeter = (page: Page, ms = 1500) =>
  page.evaluate(async (ms) => {
    const el = document.querySelector('[role=meter][aria-label="Input level, left"]')!;
    let m = -60;
    const end = performance.now() + ms;
    while (performance.now() < end) {
      m = Math.max(m, Number(el.getAttribute("aria-valuenow")));
      await new Promise((r) => setTimeout(r, 15));
    }
    return m;
  }, ms);

test("the Input item comes from the Add menu, Off: no device opens until one is chosen", async ({ page }) => {
  await open(page, []);
  await page.locator("details.desk-add > summary").click();
  await page.locator('[data-add="input"]').click();
  const input = page.locator('.desk-item[data-module="input"]');
  await expect(input).toBeVisible();
  await expect(input.getByRole("combobox", { name: "Input device" })).toHaveValue("off");
  await expect(input.getByRole("combobox", { name: "Input channels" })).toBeDisabled();
  await expect(input.getByRole("button", { name: "Audio out of Input", exact: true })).toBeVisible();
  await expect(input.getByRole("button", { name: "Audio in of Input", exact: true })).toHaveCount(0);
  await expect(input.getByRole("status")).toContainText("Off");
  // One per desk.
  await page.locator("details.desk-add > summary").click();
  await expect(page.locator('[data-add="input"]')).toBeDisabled();
  // Saved; after a reload it is back, still Off, and nothing asked for a device.
  await page.reload();
  await expect(input.getByRole("combobox", { name: "Input device" })).toHaveValue("off");
  await startAudio(page);
  expect(await page.evaluate(() => (window as unknown as W).gumCalls)).toBe(0);
});

test("a chosen device is heard only when patched: Input → a pedal → the mix", async ({ page }) => {
  await open(page, [item(0, "thru", 0, 0), item(17, "input", 0, 500), item(16, "output", 600, 0)], false, [{ from: 0, to: -1, gain: 1 }]);
  await startAudio(page);
  await expect.poll(() => page.evaluate(() => !!(window as unknown as W).desk.slots[0]?.synth), { timeout: 10_000 }).toBe(true);
  const input = page.locator('.desk-item[data-module="input"]');
  await input.getByRole("combobox", { name: "Input device" }).selectOption("default");
  await expect(input.getByRole("status")).toContainText("Patch its OUT");
  expect(await page.evaluate(() => (window as unknown as W).desk.slots[17]?.open)).toBe(true);
  await expect(input.getByRole("combobox", { name: "Input channels" })).toBeEnabled();
  // Its meters show the device; the mix does not have it (no cable: no feedback).
  expect(await inputMeter(page)).toBeGreaterThan(-40);
  expect(await peak(page)).toBe(0);
  // Patched into the pedal (which is patched into the Output), it is heard.
  await input.getByRole("button", { name: "Audio out of Input", exact: true }).click();
  await page.getByRole("button", { name: "Audio in of Thru 1", exact: true }).click();
  await expect(page.locator(".desk-audio-msg")).toHaveText("Input → Thru 1 patched.");
  expect(await page.evaluate(() => (window as unknown as W).desk.hostAudio())).toEqual([
    { from: 0, to: -1, gain: 1 },
    { from: -2, to: 0, gain: 1 },
  ]);
  expect(await peak(page)).toBeGreaterThan(0.01);
  // GAIN at its bottom is off.
  const gain = input.getByRole("slider", { name: "Input Gain" });
  await gain.focus();
  await page.keyboard.press("Home");
  await expect.poll(() => peak(page, 300)).toBe(0);
  await page.keyboard.press("End");
  // Off closes the device: silent again.
  await input.getByRole("combobox", { name: "Input device" }).selectOption("off");
  expect(await page.evaluate(() => (window as unknown as W).desk.slots[17]?.open)).toBe(false);
  await expect.poll(() => peak(page, 300)).toBe(0);
  // Removing the item drops its cable.
  await input.getByRole("button", { name: /^Remove/ }).click();
  await input.getByRole("button", { name: /^Confirm: remove/ }).click();
  expect(await page.evaluate(() => (window as unknown as W).desk.hostAudio())).toEqual([{ from: 0, to: -1, gain: 1 }]);
});

test("a refused permission shows a message and leaves the input Off", async ({ page }) => {
  await open(page, [item(17, "input", 0, 0)], true);
  const input = page.locator('.desk-item[data-module="input"]');
  await input.getByRole("combobox", { name: "Input device" }).selectOption("default");
  await expect(input.getByRole("status")).toContainText("The browser refused the input");
  await expect(input.getByRole("combobox", { name: "Input device" })).toHaveValue("off");
  expect(await page.evaluate(() => (window as unknown as W).desk.slots[17]?.open)).toBe(false);
});

test("scenes: the Input item and its cables come back; nothing plugs into it", async ({ page }) => {
  await open(page, [item(0, "thru", 0, 0), item(17, "input", 0, 500)]);
  const file = {
    format: "desk-scene",
    version: 1,
    name: "In",
    desk: { items: [item(0, "thru", 0, 0), item(17, "input", 0, 500)], theme: "black" },
    cables: [],
    audio: [{ from: -2, to: 0, gain: 0.5 }],
    output: { level: 0 },
    states: {},
  };
  const input = page.locator("#desk-scene-import");
  const load = (f: object) => input.setInputFiles({ name: "In.desk.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(f)) });
  await load(file);
  await expect(page.locator(".desk-scene-msg")).toHaveText("Imported “In”.");
  await expect(page.locator('.desk-item[data-module="input"]')).toHaveCount(1);
  // Bad: a cable into the Input, one naming its desk slot, a sound for it.
  const bad: [object, RegExp][] = [
    [{ ...file, name: "B1", audio: [{ from: 0, to: -2, gain: 1 }] }, /^Not a desk scene: .*no audio in/],
    [{ ...file, name: "B2", audio: [{ from: 17, to: 0, gain: 1 }] }, /^Not a desk scene: .*Input's slot/],
    [{ ...file, name: "B3", states: { 17: { values: { gain: 3 } } } }, /^Not a desk scene: .*Input keeps no sound/],
  ];
  for (const [b, msg] of bad) {
    await load(b);
    await expect(page.locator(".desk-scene-msg")).toHaveText(msg);
  }
});
