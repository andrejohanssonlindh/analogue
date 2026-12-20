// D-075: Kettle on the desk sounds on the desk's shared audio context (an audio test:
// Chromium locally, WebKit on CI, as the other audio specs).
import { expect, test, type Page } from "@playwright/test";
import { deskJson } from "./support/desk";

async function fillAll(page: Page, ids: (string | null)[], midi: string[] = []): Promise<void> {
  await page.goto("./desk/");
  await page.evaluate((v) => localStorage.setItem("desk.v1", v), deskJson(ids, { midi, wired: true }));
  await page.reload();
}
const slot = (page: Page, i: number) => page.locator(`.slot[data-slot="${i}"]`);

test("Kettle on the desk plays on the shared audio context", async ({ page }) => {
  await page.setViewportSize({ width: 3440, height: 1392 });
  await fillAll(page, ["kettle", "skillet", null, null]);
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await page.evaluate(() => {
    const w = window as unknown as { deskLevel: AnalyserNode; desk: { ctx: () => AudioContext; master: () => GainNode } };
    const a = w.desk.ctx().createAnalyser();
    a.fftSize = 2048;
    w.desk.master().connect(a);
    w.deskLevel = a;
  });
  await slot(page, 0).locator('[data-control="run"]').click();
  await expect
    .poll(
      () =>
        page.evaluate(() => {
          const a = (window as unknown as { deskLevel: AnalyserNode }).deskLevel;
          const buf = new Float32Array(a.fftSize);
          a.getFloatTimeDomainData(buf);
          return Math.max(...buf.map(Math.abs));
        }),
      { timeout: 10_000 },
    )
    .toBeGreaterThan(0.01);
});

test("Skillet on the desk plays beside Kettle (S5.1a): a MIDI note on its channel sounds", async ({ page }) => {
  await page.setViewportSize({ width: 3440, height: 1392 });
  await page.goto("./desk/");
  await fillAll(page, ["kettle", "skillet", null, null], ["off", "all", "off", "off"]);
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await page.evaluate(() => {
    const w = window as unknown as { deskLevel: AnalyserNode; desk: { ctx: () => AudioContext; master: () => GainNode } };
    const a = w.desk.ctx().createAnalyser();
    a.fftSize = 2048;
    w.desk.master().connect(a);
    w.deskLevel = a;
  });
  const level = () =>
    page.evaluate(() => {
      const a = (window as unknown as { deskLevel: AnalyserNode }).deskLevel;
      const buf = new Float32Array(a.fftSize);
      a.getFloatTimeDomainData(buf);
      return Math.max(...buf.map(Math.abs));
    });
  // Wait for Skillet's engine to start in its slot, then hold a note.
  await expect.poll(() => page.evaluate(() => !!(window as unknown as { desk: { slots: { synth?: unknown }[] } }).desk.slots[1]?.synth), { timeout: 10_000 }).toBe(true);
  await page.evaluate(() => (window as unknown as { desk: { midiIn: (d: number[]) => void } }).desk.midiIn([0x90, 48, 110]));
  await expect.poll(level, { timeout: 10_000 }).toBeGreaterThan(0.01);
  await page.evaluate(() => (window as unknown as { desk: { midiIn: (d: number[]) => void } }).desk.midiIn([0x80, 48, 0]));
});

test("Colander on the desk (C5.5): PLAY sounds and moves its step lights; MIDI data lights its socket", async ({ page }) => {
  await page.setViewportSize({ width: 3440, height: 1392 });
  await page.goto("./desk/");
  await fillAll(page, ["kettle", "skillet", "colander", null], ["off", "off", "5", "off"]);
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await page.evaluate(() => {
    const w = window as unknown as { deskLevel: AnalyserNode; desk: { ctx: () => AudioContext; master: () => GainNode } };
    const a = w.desk.ctx().createAnalyser();
    a.fftSize = 2048;
    w.desk.master().connect(a);
    w.deskLevel = a;
  });
  const level = () =>
    page.evaluate(() => {
      const a = (window as unknown as { deskLevel: AnalyserNode }).deskLevel;
      const buf = new Float32Array(a.fftSize);
      a.getFloatTimeDomainData(buf);
      return Math.max(...buf.map(Math.abs));
    });
  type R = { desk: { slots: { synth?: unknown; panel: { set(id: string, v: number | boolean, notify?: boolean): void } }[]; midiIn: (d: number[]) => void } };
  await expect.poll(() => page.evaluate(() => !!(window as unknown as R).desk.slots[2]?.synth), { timeout: 10_000 }).toBe(true);
  // The initial patch is silent (VOLUME down) and no rhythm drives a sequencer.
  await page.evaluate(() => {
    const p = (window as unknown as R).desk.slots[2].panel;
    p.set("volume", 8, true);
    p.set("eg", 1, true);
    p.set("rhythm1_seq1", true, true);
    p.set("seq1_assign_osc", true, true);
  });
  const s = slot(page, 2);
  await s.locator('[data-control="play"]').click();
  await expect.poll(level, { timeout: 10_000 }).toBeGreaterThan(0.01);
  const lit = () => s.locator(".seq1-lights .kit-led").evaluateAll((els) => els.findIndex((e) => e.classList.contains("on")));
  const seen = new Set<number>();
  for (let i = 0; i < 40 && seen.size < 2; i++) {
    seen.add(await lit());
    await page.waitForTimeout(50);
  }
  expect(seen.size).toBeGreaterThanOrEqual(2);
  await s.locator('[data-control="play"]').click();
  // MIDI data for the slot (it listens on channel 5; a note on channel 1 is data all the same).
  const socket = s.locator('[data-fixed-jack="in_midi"] .pb-light');
  await page.evaluate(() => (window as unknown as R).desk.midiIn([0x90, 60, 100]));
  expect(await socket.evaluate((el) => el.classList.contains("on"))).toBe(true);
  await expect(socket).not.toHaveClass(/\bon\b/);
});

test("Whisk on the desk (W5.1): TRIGGER sounds; RUN moves its play-head light", async ({ page }) => {
  await page.setViewportSize({ width: 3440, height: 1392 });
  await fillAll(page, ["kettle", "skillet", "colander", "whisk"]);
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await page.evaluate(() => {
    const w = window as unknown as { deskLevel: AnalyserNode; desk: { ctx: () => AudioContext; master: () => GainNode } };
    const a = w.desk.ctx().createAnalyser();
    a.fftSize = 2048;
    w.desk.master().connect(a);
    w.deskLevel = a;
  });
  const level = () =>
    page.evaluate(() => {
      const a = (window as unknown as { deskLevel: AnalyserNode }).deskLevel;
      const buf = new Float32Array(a.fftSize);
      a.getFloatTimeDomainData(buf);
      return Math.max(...buf.map(Math.abs));
    });
  type R = { desk: { slots: { synth?: unknown }[] } };
  await expect.poll(() => page.evaluate(() => !!(window as unknown as R).desk.slots[3]?.synth), { timeout: 10_000 }).toBe(true);
  const s = slot(page, 3);
  // TRIGGER on the initialized panel: a decaying sine (no bit is set, so RUN alone is silent).
  let best = 0;
  for (let i = 0; i < 10 && best <= 0.01; i++) {
    await s.locator('[data-control="trigger"]').click();
    for (let j = 0; j < 10; j++) {
      best = Math.max(best, await level());
      await page.waitForTimeout(15);
    }
  }
  expect(best).toBeGreaterThan(0.01);
  await s.locator('[data-control="run"]').click();
  const head = () => s.locator(".seq1-bits .kit-led").evaluateAll((els) => els.findIndex((e) => e.classList.contains("c2")));
  const seen = new Set<number>();
  for (let i = 0; i < 60 && seen.size < 3; i++) {
    seen.add(await head());
    await page.waitForTimeout(50);
  }
  expect(seen.size).toBeGreaterThanOrEqual(3);
  await s.locator('[data-control="run"]').click();
});

test("Fivefold on the desk (DK1.4): its panel and programs, no bay; MIDI and the keyboard sound it", async ({ page }) => {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate(() => {
    localStorage.clear();
    localStorage.setItem("desk.v1", JSON.stringify({ items: [{ slot: 0, kind: "fivefold", x: 0, y: 0, midi: "1", theme: "desk" }], theme: "black" }));
  });
  await page.reload();
  const s = slot(page, 0);
  await expect(s).toHaveAttribute("data-module", "fivefold");
  await expect(s.locator(".patchbay")).toHaveCount(0);
  await expect(s.locator('[data-control="filter_cutoff"]')).toHaveCount(1);
  // Its own factory programs.
  await s.locator(".prog-head").click();
  await expect(s.locator(".prog-list [role=option]").first()).toBeVisible();
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await page.evaluate(() => {
    const w = window as unknown as { deskLevel: AnalyserNode; desk: { ctx: () => AudioContext; master: () => GainNode } };
    const a = w.desk.ctx().createAnalyser();
    a.fftSize = 2048;
    w.desk.master().connect(a);
    w.deskLevel = a;
  });
  const level = () =>
    page.evaluate(() => {
      const a = (window as unknown as { deskLevel: AnalyserNode }).deskLevel;
      const buf = new Float32Array(a.fftSize);
      a.getFloatTimeDomainData(buf);
      return Math.max(...buf.map(Math.abs));
    });
  type R = { desk: { slots: { synth?: unknown }[]; midiIn: (d: number[]) => void; keys: { noteOn(n: number, v?: number): void; noteOff(n: number): void } } };
  await expect.poll(() => page.evaluate(() => !!(window as unknown as R).desk.slots[0]?.synth), { timeout: 10_000 }).toBe(true);
  // MIDI on its channel.
  await page.evaluate(() => (window as unknown as R).desk.midiIn([0x90, 60, 110]));
  await expect.poll(level, { timeout: 10_000 }).toBeGreaterThan(0.01);
  await page.evaluate(() => (window as unknown as R).desk.midiIn([0x80, 60, 0]));
  await expect.poll(level, { timeout: 10_000 }).toBeLessThan(0.001);
  // The on-screen keyboard plays it (the only playable item, so Keys is on it).
  await expect(s).toHaveAttribute("data-keys", "true");
  await page.locator("header.topbar").getByRole("button", { name: "Keyboard" }).click();
  const key = page.locator(".desk-kbd .osk-key.white").nth(7);
  const box = (await key.boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height - 10);
  await page.mouse.down();
  await expect.poll(level, { timeout: 10_000 }).toBeGreaterThan(0.01);
  await page.mouse.up();
});

test("Curdle on the desk (CU1.5): a MIDI note on its channel sounds in stereo", async ({ page }) => {
  await page.setViewportSize({ width: 3440, height: 1392 });
  await page.goto("./desk/");
  await fillAll(page, ["curdle", null, null, null], ["all", "off", "off", "off"]);
  await expect(slot(page, 0).locator('[data-control="couple"]')).toHaveCount(1);
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await page.evaluate(() => {
    const w = window as unknown as { deskLevels: AnalyserNode[]; desk: { ctx: () => AudioContext; master: () => GainNode } };
    const ctx = w.desk.ctx();
    const split = ctx.createChannelSplitter(2);
    w.desk.master().connect(split);
    w.deskLevels = [0, 1].map((c) => {
      const a = ctx.createAnalyser();
      a.fftSize = 2048;
      split.connect(a, c);
      return a;
    });
  });
  const levels = () =>
    page.evaluate(() =>
      (window as unknown as { deskLevels: AnalyserNode[] }).deskLevels.map((a) => {
        const buf = new Float32Array(a.fftSize);
        a.getFloatTimeDomainData(buf);
        return Math.max(...buf.map(Math.abs));
      }),
    );
  await expect.poll(() => page.evaluate(() => !!(window as unknown as { desk: { slots: { synth?: unknown }[] } }).desk.slots[0]?.synth), { timeout: 10_000 }).toBe(true);
  await page.evaluate(() => (window as unknown as { desk: { midiIn: (d: number[]) => void } }).desk.midiIn([0x90, 48, 110]));
  await expect.poll(async () => Math.min(...(await levels())), { timeout: 10_000 }).toBeGreaterThan(0.01);
  // CU1.11: shown, its dish draws the sounding swarm (lit pixels on the canvas).
  await slot(page, 0).getByRole("button", { name: /show the dish/ }).click();
  const lit = () =>
    slot(page, 0)
      .locator(".dish canvas")
      .evaluate((c: HTMLCanvasElement) => {
        const d = c.getContext("2d")!.getImageData(0, 0, c.width, c.height).data;
        let n = 0;
        for (let k = 3; k < d.length; k += 4) if (d[k] > 128) n++;
        return n;
      });
  await expect.poll(lit, { timeout: 10_000 }).toBeGreaterThan(50);
  await page.evaluate(() => (window as unknown as { desk: { midiIn: (d: number[]) => void } }).desk.midiIn([0x80, 48, 0]));
});
