// DK0.2: the desk host. Engines render in the order of the audio cables between them, so
// a chain adds no block of delay; each cable has a send level; an audio input sums its
// cables; OUTPUT sums the cables into it and every engine with no audio cable out; a set
// of cables that closes a loop is refused and the cables before it stay. Probe engines
// (kit::probe: input × gain + dc, and a one-sample impulse) stand in for instruments.
import { expect, test, type Page } from "@playwright/test";

const OUTPUT = -1;
type Cable = { from: number; to: number; gain: number };
type Probe = { slot: number; gain?: number; dc?: number; impulse?: boolean };
type Run = { left: number[]; right: number[]; refusals: (string | null)[] };

const desk = (page: Page, probes: Probe[], sets: Cable[][]) =>
  page.evaluate(
    ([p, s]) => (window as unknown as { deskRender(p: Probe[], s: Cable[][]): Promise<Run> }).deskRender(p, s),
    [probes, sets] as const,
  );
const firstNonZero = (x: number[]) => x.findIndex((v) => v !== 0);

test.beforeEach(async ({ page }) => {
  await page.goto("./dev/host.html");
  await expect(page.locator("#ready")).toHaveText("ready");
});

test("a chain A → B → OUTPUT adds no block of delay", async ({ page }) => {
  // A in slot 3 and B in slot 1: slot order alone would render B first and put the
  // impulse one block (128 frames) late.
  const alone = await desk(page, [{ slot: 3, impulse: true }], [[]]);
  const chain = await desk(page, [{ slot: 3, impulse: true }, { slot: 1 }], [[{ from: 3, to: 1, gain: 1 }, { from: 1, to: OUTPUT, gain: 1 }]]);
  expect(firstNonZero(alone.left)).toBe(0);
  expect(firstNonZero(chain.left)).toBe(firstNonZero(alone.left));
  expect(chain.left[0]).toBe(1);
  expect(chain.right[0]).toBe(1);
  // Only B reaches OUTPUT (A's only cable goes to B): one impulse, not two.
  expect(chain.left.slice(1).every((v) => v === 0)).toBe(true);
  // Three in a row, slots in reverse.
  const three = await desk(page, [{ slot: 4, impulse: true }, { slot: 2 }, { slot: 0 }], [
    [{ from: 4, to: 2, gain: 1 }, { from: 2, to: 0, gain: 1 }],
  ]);
  expect(firstNonZero(three.left)).toBe(0);
  expect(three.left[0]).toBe(1);
});

test("a send level of 0.5 measures −6.02 dB; inputs and OUTPUT sum their cables", async ({ page }) => {
  const full = await desk(page, [{ slot: 0, dc: 0.5 }], [[{ from: 0, to: OUTPUT, gain: 1 }]]);
  const half = await desk(page, [{ slot: 0, dc: 0.5 }], [[{ from: 0, to: OUTPUT, gain: 0.5 }]]);
  const db = 20 * Math.log10(half.left[300] / full.left[300]);
  expect(Math.abs(db + 6.02)).toBeLessThan(0.05);
  // Two sources into B (gain 2 on B): (0.25 + 0.5 × 0.5) × 2 = 1.0; a third engine with no
  // cable plays straight to OUTPUT (+0.125).
  const sum = await desk(page, [{ slot: 0, dc: 0.25 }, { slot: 1, dc: 0.5 }, { slot: 2, gain: 2 }, { slot: 5, dc: 0.125 }], [
    [{ from: 0, to: 2, gain: 1 }, { from: 1, to: 2, gain: 0.5 }],
  ]);
  expect(sum.left[300]).toBeCloseTo(1.125, 6);
  expect(sum.right[300]).toBeCloseTo(1.125, 6);
  // Fan-out: one source to OUTPUT twice and through B.
  const fan = await desk(page, [{ slot: 0, dc: 0.25 }, { slot: 1 }], [
    [{ from: 0, to: OUTPUT, gain: 1 }, { from: 0, to: OUTPUT, gain: 1 }, { from: 0, to: 1, gain: 1 }],
  ]);
  expect(fan.left[300]).toBeCloseTo(0.75, 6);
});

test("a loop is refused and the cables before it stay", async ({ page }) => {
  const run = await desk(page, [{ slot: 0, impulse: true }, { slot: 1 }, { slot: 2 }], [
    [{ from: 0, to: 1, gain: 1 }, { from: 1, to: OUTPUT, gain: 0.5 }],
    [{ from: 0, to: 1, gain: 1 }, { from: 1, to: 2, gain: 1 }, { from: 2, to: 1, gain: 1 }],
    [{ from: 1, to: 1, gain: 1 }],
  ]);
  expect(run.refusals[0]).toBeNull();
  expect(run.refusals[1]).toContain("loop");
  expect(run.refusals[2]).toContain("loop");
  // The first set still plays: the impulse through 1 at half level, engine 2 silent.
  expect(run.left[0]).toBe(0.5);
  expect(run.left.slice(1).every((v) => v === 0)).toBe(true);
});

test("DK0.5: cables patched before their engines stay; a cable into an instrument is refused", async ({ page }) => {
  const run = await page.evaluate(
    () =>
      (
        window as unknown as {
          deskRender(p: Probe[], s: Cable[][], frames: number, keep: number, cablesFirst: boolean): Promise<Run>;
        }
      ).deskRender([{ slot: 0, dc: 0.5 }, { slot: 1 }], [[{ from: 0, to: 1, gain: 0.5 }, { from: 1, to: -1, gain: 1 }]], 1024, 512, true),
  );
  expect(run.refusals).toEqual([null]);
  expect(run.left[300]).toBeCloseTo(0.25, 6);
  const why = await page.evaluate(() => (window as unknown as { cableIntoInstrument(): Promise<string | null> }).cableIntoInstrument());
  expect(why).toContain("no audio in");
});

test("DK0.5: a stand-alone engine node takes audio in", async ({ page }) => {
  const [l, r] = await page.evaluate(() => (window as unknown as { standaloneInput(): Promise<number[]> }).standaloneInput());
  expect(l).toBeCloseTo(0.25, 6);
  expect(r).toBeCloseTo(0.25, 6);
});

test("DK2.3: the output stage: a level, and a limiter that keeps four engines at full scale under 1.0", async ({ page }) => {
  await page.goto("./dev/host.html");
  await expect(page.locator("#ready")).toHaveText("ready");
  type P = { slot: number; dc?: number };
  type C = { from: number; to: number; gain: number };
  type Run = { left: number[]; right: number[] };
  const run = (probes: P[], output?: { level?: number; limit?: boolean }) =>
    page.evaluate(
      ([p, o]) =>
        (window as unknown as { deskRender(p: P[], s: C[][], frames: number, keep: number, first: boolean, o?: object): Promise<Run> }).deskRender(
          p as P[],
          [],
          2048,
          2048,
          false,
          o as object | undefined,
        ),
      [probes, output] as const,
    );
  const peak = (r: Run) => Math.max(...r.left.map(Math.abs), ...r.right.map(Math.abs));
  const four = [0, 1, 2, 3].map((slot) => ({ slot, dc: 1 }));
  // Without the limiter the sum is 4.0.
  expect(peak(await run(four))).toBeCloseTo(4, 5);
  // With it: never above 1.0, and held at -1 dBFS.
  const lim = await run(four, { limit: true });
  expect(peak(lim)).toBeLessThanOrEqual(1.0);
  expect(lim.left[2047]).toBeCloseTo(10 ** (-1 / 20), 4);
  // Even with the level at +12 dB in front of it.
  expect(peak(await run(four, { limit: true, level: 4 }))).toBeLessThanOrEqual(1.0);
  // Below the threshold it passes unchanged (no make-up gain).
  const quiet = await run([{ slot: 0, dc: 0.25 }], { limit: true });
  expect(Math.max(...quiet.left.map((v) => Math.abs(v - 0.25)))).toBeLessThan(1e-6);
  // The level alone: -6.02 dB at 0.5.
  const half = await run([{ slot: 0, dc: 0.5 }], { level: 0.5 });
  expect(half.left[2047]).toBeCloseTo(0.25, 6);
});

