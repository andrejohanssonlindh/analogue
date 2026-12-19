// R2c, DK1.3: the desk sends its CV cables between items to the engine host once audio
// runs (D-085). Audio: Chromium locally, WebKit in CI (playwright.config.ts).
import { expect, test, type Locator, type Page } from "@playwright/test";
import { deskJson } from "./support/desk";

const slot = (page: Page, i: number) => page.locator(`.slot[data-slot="${i}"]`);
const jack = (page: Page, i: number, id: string) => slot(page, i).locator(`[data-jack="${id}"]`);

async function drag(page: Page, a: Locator, b: Locator): Promise<void> {
  const p = (await a.boundingBox())!;
  const q = (await b.boundingBox())!;
  await page.mouse.move(p.x + p.width / 2, p.y + p.height / 2);
  await page.mouse.down();
  await page.mouse.move(p.x + p.width / 2 + 20, p.y + p.height / 2 + 20, { steps: 4 });
  await page.mouse.move(q.x + q.width / 2, q.y + q.height / 2, { steps: 8 });
  await page.mouse.up();
}

async function start(page: Page, slots: (string | null)[]): Promise<void> {
  await page.setViewportSize({ width: 3440, height: 1392 });
  await page.goto("./desk/");
  await page.evaluate((v) => {
    localStorage.clear();
    localStorage.setItem("desk.v1", v);
  }, deskJson(slots));
  await page.reload();
}

test("the engine host gets the cables as jack indices once audio runs", async ({ page }) => {
  await start(page, ["kettle", "whisk", "kettle", null]);
  await drag(page, jack(page, 0, "out_trigger"), jack(page, 2, "in_trigger"));
  // A cable into Whisk (playable since W5.1): one of its inputs.
  const wk = await slot(page, 1).locator("[data-jack]:not([data-fixed-jack])").evaluateAll((els) =>
    els.map((e) => (e as HTMLElement).dataset.jack!),
  );
  const wkIn = wk.find((id) => id.startsWith("in_"))!;
  await drag(page, jack(page, 0, "out_vco1"), jack(page, 1, wkIn));
  await expect(page.locator(".desk-cables li[data-desk-cable]")).toHaveCount(2);
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await expect.poll(() => page.evaluate(() => window.desk.hostCables().length)).toBe(2);
  const cables = await page.evaluate(() => window.desk.hostCables());
  expect(cables.map((c) => `${c.from}->${c.to}`).sort()).toEqual(["0->1", "0->2"]);
  for (const c of cables) {
    expect(c.out).toBeGreaterThanOrEqual(0);
    expect(c.inp).toBeGreaterThanOrEqual(0);
  }
});

test("each engine maps its own bay's cables by its own jack table, beside other instruments", async ({ page }) => {
  // Kettle and Skillet side by side: the page has several instruments, so an engine must
  // not take the cable order (or settings) of whichever instrument the page loaded last.
  await start(page, ["kettle", "skillet", "whisk", null]);
  for (const [i, out, inp] of [
    [0, "out_vco1", "in_trigger"],
    [1, "out_vca", "in_vca_cv"],
  ] as const) {
    await slot(page, i).locator(`[data-jack="${out}"]`).click();
    await slot(page, i).locator(`[data-jack="${inp}"]`).click();
  }
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  type S = { synth?: { debug(): Promise<{ cables: Record<string, string> }> }; bay: { get(): Record<string, string> } };
  for (const i of [0, 1, 2]) {
    await expect.poll(() => page.evaluate((i) => !!(window.desk.slots[i] as unknown as S).synth, i), { timeout: 10_000 }).toBe(true);
    const [engine, bay] = await page.evaluate(async (i) => {
      const s = window.desk.slots[i] as unknown as S;
      return [(await s.synth!.debug()).cables, s.bay.get()];
    }, i);
    expect(engine, `item ${i + 1}`).toEqual(bay);
  }
  expect(await page.evaluate(() => (window.desk.slots[0] as unknown as S).bay.get())).toHaveProperty("in_trigger", "out_vco1");
});

test("DK2.1, DK2.6: the host plays the audio cables; only what is patched into the Output is heard", async ({ page }) => {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate(() => {
    localStorage.clear();
    const it = (slot: number, kind: string, x: number, y: number) => ({ slot, kind, x, y, midi: "1", theme: "desk" });
    const items = [it(0, "fivefold", 0, 0), it(1, "probe", 0, 1400), it(16, "output", 1600, 0)];
    localStorage.setItem("desk.v1", JSON.stringify({ v: 3, items, theme: "black" }));
  });
  await page.reload();
  await page.evaluate(() => (window as unknown as { desk: { view: { set(v: object): void } } }).desk.view.set({ x: 10, y: 10, zoom: 0.4 }));
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  type R = {
    desk: { slots: { synth?: { set(id: string, v: number): void } }[]; midiIn: (d: number[]) => void; ctx: () => AudioContext; master: () => GainNode };
    deskLevel: AnalyserNode;
  };
  await expect.poll(() => page.evaluate(() => !!(window as unknown as R).desk.slots[0]?.synth && !!(window as unknown as R).desk.slots[1]?.synth), { timeout: 10_000 }).toBe(true);
  await page.evaluate(() => {
    const w = window as unknown as R;
    const a = w.desk.ctx().createAnalyser();
    a.fftSize = 2048;
    w.desk.master().connect(a);
    w.deskLevel = a;
    w.desk.slots[1].synth!.set("gain", 0); // the pass-through passes nothing
  });
  const level = () =>
    page.evaluate(() => {
      const a = (window as unknown as R).deskLevel;
      const buf = new Float32Array(a.fftSize);
      a.getFloatTimeDomainData(buf);
      return Math.max(...buf.map(Math.abs));
    });
  const patch = async (out: string, inp: string) => {
    await page.getByRole("button", { name: `Audio out of ${out}`, exact: true }).click();
    await page.getByRole("button", { name: `Audio in of ${inp}`, exact: true }).click();
  };
  // Unpatched, Fivefold is not heard (DK2.6): a held note, and silence over half a second.
  await page.evaluate(() => (window as unknown as R).desk.midiIn([0x90, 60, 110]));
  for (let k = 0; k < 5; k++) {
    await page.waitForTimeout(100);
    expect(await level()).toBe(0);
  }
  // Patched into the Output: heard.
  await patch("Fivefold 1", "Output");
  await expect.poll(level, { timeout: 10_000 }).toBeGreaterThan(0.01);
  // Unplugged again: silent.
  await page.locator(".desk-audio-cables summary").click();
  await page.getByRole("button", { name: "Remove audio cable Fivefold 1 → Output" }).click();
  await expect.poll(level, { timeout: 10_000 }).toBeLessThan(1e-4);
  // Patched only into the silent pass-through, which is patched into the Output: silent.
  await patch("Fivefold 1", "Test pass-through 2");
  await patch("Test pass-through 2", "Output");
  await expect.poll(level, { timeout: 10_000 }).toBeLessThan(1e-4);
  // Pass-through up again: the note comes through it.
  await page.evaluate(() => (window as unknown as R).desk.slots[1].synth!.set("gain", 1));
  await expect.poll(level, { timeout: 10_000 }).toBeGreaterThan(0.01);
  await page.evaluate(() => (window as unknown as R).desk.midiIn([0x80, 60, 0]));
});

test("DK2.2: the send level the tag sets is what the host plays, and an offline render measures it", async ({ page }) => {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate(() => {
    localStorage.clear();
    const it = (slot: number, kind: string, x: number, y: number) => ({ slot, kind, x, y, midi: "off", theme: "desk" });
    localStorage.setItem("desk.v1", JSON.stringify({ v: 3, items: [it(0, "probe", 0, 0), it(1, "probe", 0, 900)], theme: "black" }));
    localStorage.setItem("desk.audio.v1", JSON.stringify([{ from: 0, to: 1, gain: 1 }]));
  });
  await page.reload();
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  type R = { desk: { slots: { synth?: unknown }[]; hostState: () => Promise<{ from: number; to: number; gain: number }[]> } };
  await expect.poll(() => page.evaluate(() => !!(window as unknown as R).desk.slots[0]?.synth && !!(window as unknown as R).desk.slots[1]?.synth), { timeout: 10_000 }).toBe(true);
  const host = () => page.evaluate(() => (window as unknown as R).desk.hostState());
  await expect.poll(host).toEqual([{ from: 0, to: 1, gain: 1 }]);
  // −6 dB on the tag: 50 %.
  const tag = page.getByRole("slider", { name: "Send level, Test pass-through 1 → Test pass-through 2" });
  await tag.focus();
  await page.keyboard.press("Shift+Home"); // 0
  for (let i = 0; i < 10; i++) await page.keyboard.press("ArrowUp"); // 50
  await expect(tag).toHaveAttribute("aria-valuenow", "50");
  await expect.poll(host).toEqual([{ from: 0, to: 1, gain: 0.5 }]);
  const levels = await page.evaluate(() => (window as unknown as R).desk.hostState());
  // The same chain rendered offline at 100 % and at the tag's level.
  await page.goto("./dev/host.html");
  await expect(page.locator("#ready")).toHaveText("ready");
  type P = { slot: number; dc?: number };
  type C = { from: number; to: number; gain: number };
  type Run = { left: number[] };
  const rms = (g: number) =>
    page.evaluate(
      async ([g]) => {
        const r = await (window as unknown as { deskRender(p: P[], s: C[][], frames: number, keep: number, first: boolean): Promise<Run> }).deskRender(
          [{ slot: 0, dc: 0.5 }, { slot: 1 }],
          [[{ from: 0, to: 1, gain: g }, { from: 1, to: -1, gain: 1 }]],
          1024,
          512,
          true,
        );
        return Math.sqrt(r.left.reduce((s, v) => s + v * v, 0) / r.left.length);
      },
      [g],
    );
  const db = 20 * Math.log10((await rms(levels[0].gain)) / (await rms(1)));
  expect(Math.abs(db - 20 * Math.log10(0.5))).toBeLessThan(0.1);
});

test("DK2.4: a scene loaded while audio runs sounds without a restart", async ({ page }) => {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate(() => {
    localStorage.clear();
    const it = (slot: number, kind: string, x: number, y: number) => ({ slot, kind, x, y, midi: "off", theme: "desk" });
    localStorage.setItem("desk.v1", JSON.stringify({ items: [it(0, "kettle", 0, 0), it(1, "probe", 0, 1200), it(16, "output", 1500, 0)], theme: "black" }));
    localStorage.setItem("desk.audio.v1", JSON.stringify([{ from: 0, to: 1, gain: 0.75 }, { from: 1, to: -1, gain: 1 }]));
  });
  await page.reload();
  const toggle = page.getByRole("button", { name: /^Scene:/ });
  const group = page.getByRole("group", { name: "Scenes" });
  await toggle.click();
  await group.getByRole("textbox", { name: "Scene name" }).fill("Live");
  await group.getByRole("button", { name: "Save as", exact: true }).click();
  await expect(page.locator(".desk-scene-msg")).toHaveText("Saved “Live”.");
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  if ((await toggle.getAttribute("aria-expanded")) !== "true") await toggle.click();
  await group.getByRole("button", { name: "Clear desk", exact: true }).click();
  type H = { desk: { slots: { synth?: unknown }[]; hostState(): Promise<{ from: number; to: number; gain: number }[]> } };
  await expect.poll(() => page.evaluate(() => (window as unknown as H).desk.hostState())).toEqual([]);
  await group.getByRole("combobox", { name: "Scenes" }).selectOption({ label: "Live" });
  await group.getByRole("button", { name: "Load", exact: true }).click();
  await expect(page.locator(".desk-scene-msg")).toHaveText("Loaded “Live”.");
  await expect.poll(() => page.evaluate(() => [0, 1].every((k) => !!(window as unknown as H).desk.slots[k]?.synth)), { timeout: 10_000 }).toBe(true);
  await expect.poll(() => page.evaluate(() => (window as unknown as H).desk.hostState())).toEqual([
    { from: 0, to: 1, gain: 0.75 },
    { from: 1, to: -1, gain: 1 },
  ]);
});
