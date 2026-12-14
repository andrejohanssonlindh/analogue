// DK2.3: the Output item. LEVEL (dB) sets the desk's mix, stereo meters show it, and a
// soft limiter on the sum keeps every sample within ±1.0 (no clipping above 0 dBFS),
// even with four engines at full scale. Audio: Chromium locally, WebKit in CI.
import { expect, test, type Page } from "@playwright/test";

type Item = { slot: number; kind: string; x: number; y: number; midi: string; theme: string };
const item = (slot: number, kind: string, x: number, y: number): Item => ({ slot, kind, x, y, midi: "off", theme: "desk" });
type R = {
  desk: {
    slots: { synth?: { set(id: string, v: number): void } }[];
    out: () => AudioNode;
    ctx: () => AudioContext;
  };
  deskPost: AnalyserNode;
};

async function open(page: Page, items: Item[], dc: number): Promise<void> {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate((items) => {
    localStorage.clear();
    localStorage.setItem("desk.v1", JSON.stringify({ items, theme: "black" }));
  }, items);
  await page.reload();
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  const probes = items.filter((i) => i.kind === "probe").map((i) => i.slot);
  await expect.poll(() => page.evaluate((s) => s.every((k) => !!(window as unknown as R).desk.slots[k]?.synth), probes), { timeout: 10_000 }).toBe(true);
  await page.evaluate(
    ([s, dc]) => {
      const w = window as unknown as R;
      for (const k of s as number[]) w.desk.slots[k].synth!.set("dc", dc as number);
      const post = w.desk.ctx().createAnalyser();
      post.fftSize = 2048;
      w.desk.out().connect(post);
      w.deskPost = post;
    },
    [probes, dc],
  );
}
/** The largest |sample| an analyser sees over `ms`. */
const peak = (page: Page, which: "deskPost", ms = 600) =>
  page.evaluate(
    async ([which, ms]) => {
      const a = (window as unknown as Record<string, AnalyserNode>)[which as string];
      const buf = new Float32Array(a.fftSize);
      let m = 0;
      const end = performance.now() + (ms as number);
      while (performance.now() < end) {
        a.getFloatTimeDomainData(buf);
        for (const v of buf) m = Math.max(m, Math.abs(v));
        await new Promise((r) => setTimeout(r, 15));
      }
      return m;
    },
    [which, ms],
  );

test("LEVEL sets the mix in dB; the meters show it", async ({ page }) => {
  await open(page, [item(0, "probe", 0, 0), item(16, "output", 0, 700)], 0.25);
  const left = page.getByRole("meter", { name: "Output level, left" });
  const right = page.getByRole("meter", { name: "Output level, right" });
  // 0.25 is −12 dBFS, below the limiter: unchanged, and the meters read it.
  await expect.poll(() => peak(page, "deskPost", 200)).toBeGreaterThan(0.24);
  await expect.poll(async () => Number(await left.getAttribute("aria-valuenow"))).toBeGreaterThan(-12.5);
  expect(Number(await left.getAttribute("aria-valuenow"))).toBeLessThan(-11.5);
  expect(Number(await right.getAttribute("aria-valuenow"))).toBeGreaterThan(-12.5);
  // LEVEL down 6 dB (End, then the arrow keys: 1 dB a step).
  const level = page.locator('.desk-item[data-slot="16"] [data-control="level"]');
  await level.focus();
  await page.keyboard.press("End");
  await expect(level).toHaveAttribute("aria-valuenow", "6");
  await page.keyboard.press("Home");
  await expect(level).toHaveAttribute("aria-valuenow", "-60");
  for (const _ of Array(54)) await page.keyboard.press("ArrowUp");
  await expect(level).toHaveAttribute("aria-valuenow", "-6");
  const p = await peak(page, "deskPost");
  expect(Math.abs(20 * Math.log10(p / 0.25) + 6)).toBeLessThan(0.2);
  await expect.poll(async () => Number(await left.getAttribute("aria-valuenow"))).toBeLessThan(-17.5);
  // Kept over a reload.
  await page.reload();
  await expect(page.locator('.desk-item[data-slot="16"] [data-control="level"]')).toHaveAttribute("aria-valuenow", "-6");
});

test("worst case: four engines at full scale peak at no more than 1.0 after the limiter", async ({ page }) => {
  // Four engines each at +1.0 (DC: every sample at full scale), summed: 4.0 into the
  // limiter (offline, desk-host.spec.ts, the same sum measures 4.0 without it).
  await open(page, [item(0, "probe", 0, 0), item(1, "probe", 700, 0), item(2, "probe", 0, 700), item(3, "probe", 700, 700), item(16, "output", 1400, 0)], 1);
  await expect.poll(() => peak(page, "deskPost", 200)).toBeGreaterThan(0.85);
  expect(await peak(page, "deskPost", 1500)).toBeLessThanOrEqual(1.0);
  // LEVEL up 6 dB: still no more than 1.0.
  const level = page.locator('.desk-item[data-slot="16"] [data-control="level"]');
  await level.focus();
  await page.keyboard.press("End");
  expect(await peak(page, "deskPost", 1000)).toBeLessThanOrEqual(1.0);
  // And the meters read the limiter's ceiling, -1 dBFS.
  await expect.poll(async () => Number(await page.getByRole("meter", { name: "Output level, left" }).getAttribute("aria-valuenow"))).toBeGreaterThan(-1.5);
});
