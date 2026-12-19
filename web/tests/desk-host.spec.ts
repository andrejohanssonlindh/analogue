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

test("DK2.6: with unwired \"silent\" only what is wired to OUTPUT is heard", async ({ page }) => {
  type Silent = (p: Probe[], s: Cable[][], frames: number, keep: number, first: boolean, out: undefined, u: "silent") => Promise<Run>;
  const silent = (probes: Probe[], sets: Cable[][]) =>
    page.evaluate(
      ([p, s]) => (window as unknown as { deskRender: Silent }).deskRender(p, s, 1024, 512, false, undefined, "silent"),
      [probes, sets] as const,
    );
  // One engine and no cable: nothing (the default host plays it, the first test above).
  const alone = await silent([{ slot: 3, dc: 0.5 }], [[]]);
  expect(alone.left.every((v) => v === 0) && alone.right.every((v) => v === 0)).toBe(true);
  // A → B with B unwired: nothing; B wired: heard.
  const chain = await silent([{ slot: 3, dc: 0.5 }, { slot: 1 }], [[{ from: 3, to: 1, gain: 1 }]]);
  expect(chain.left.every((v) => v === 0)).toBe(true);
  const wired = await silent([{ slot: 3, dc: 0.5 }, { slot: 1 }], [[{ from: 3, to: 1, gain: 1 }, { from: 1, to: OUTPUT, gain: 1 }]]);
  expect(wired.left[300]).toBeCloseTo(0.5, 6);
  // The summing case of the test above: the engine with no cable (+0.125) is not heard.
  const sum = await silent([{ slot: 0, dc: 0.25 }, { slot: 1, dc: 0.5 }, { slot: 2, gain: 2 }, { slot: 5, dc: 0.125 }], [
    [{ from: 0, to: 2, gain: 1 }, { from: 1, to: 2, gain: 0.5 }, { from: 2, to: OUTPUT, gain: 1 }],
  ]);
  expect(sum.left[300]).toBeCloseTo(1.0, 6);
  expect(sum.right[300]).toBeCloseTo(1.0, 6);
  // Unpatching a cable to OUTPUT silences its engine again.
  const off = await silent([{ slot: 0, dc: 0.5 }], [[{ from: 0, to: OUTPUT, gain: 1 }], []]);
  expect(off.left[300]).toBe(0);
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

test("DK2.3 (verifier DK2.5): the limiter holds any signal under -1 dBFS, level changes included; non-finite samples are silenced", async ({ page }) => {
  await page.goto("./dev/host.html");
  await expect(page.locator("#ready")).toHaveText("ready");
  const r = await page.evaluate(async () => {
    const { OutputStage, LIMIT_THRESHOLD } = (await import("/src/kit/audio/output.ts" as string)) as typeof import("../src/kit/audio/output");
    // A seeded LCG: every run the same.
    let seed = 12345;
    const rnd = () => ((seed = (seed * 1664525 + 1013904223) >>> 0) / 2 ** 32) * 2 - 1;
    const signals: Record<string, (n: number) => number> = {
      random: () => rnd() * 8,
      alternating: (n) => (n % 2 ? 1e3 : -1e3),
      sines: (n) => 16 * Math.sin(n * 0.031) + 4 * Math.sin(n * 0.7),
      spikes: (n) => (n % 997 === 0 ? 1e30 : 0.3 * Math.sin(n * 0.01)),
      burst: (n) => (Math.floor(n / 3000) % 2 ? 3 * Math.sin(n * 0.05) : 0.01 * rnd()),
    };
    const out: Record<string, number> = {};
    let bad = 0;
    for (const [name, sig] of Object.entries(signals)) {
      for (const stereo of [true, false]) {
        const st = new OutputStage(48000);
        st.limit = true;
        let peak = 0;
        let n = 0;
        for (let block = 0; block < 400; block++) {
          st.level = [1, 4, 0.5, 2.5][block % 4]; // level changes between blocks
          const l = new Float32Array(128);
          const rr = stereo ? new Float32Array(128) : l;
          for (let f = 0; f < 128; f++, n++) {
            l[f] = sig(n);
            if (stereo) rr[f] = -sig(n + 7);
          }
          st.process(l, rr, 128);
          for (let f = 0; f < 128; f++) {
            if (!Number.isFinite(l[f]) || !Number.isFinite(rr[f])) bad++;
            peak = Math.max(peak, Math.abs(l[f]), Math.abs(rr[f]));
          }
        }
        out[`${name}${stereo ? "" : " mono"}`] = peak;
      }
    }
    // Infinity and NaN: silenced; the gain is untouched, so what follows is unchanged.
    const st = new OutputStage(48000);
    st.limit = true;
    const l = Float32Array.from([Infinity, NaN, -Infinity, 0.25, 0.25]);
    const rr = Float32Array.from([0.25, Infinity, NaN, 0.25, 0.25]);
    st.process(l, rr, 5);
    const off = new OutputStage(48000);
    const l2 = Float32Array.from([Infinity, NaN, 0.5]);
    off.process(l2, l2, 3);
    return { out, bad, threshold: LIMIT_THRESHOLD, inf: [...l, ...rr], gain: st.reduction, offInf: [...l2] };
  });
  for (const [name, peak] of Object.entries(r.out)) expect(peak, name).toBeLessThanOrEqual(r.threshold + 1e-6);
  expect(r.out.random).toBeGreaterThan(0.85); // the limiter is working, not silent
  expect(r.bad).toBe(0);
  // Each channel on its own: the right side's finite first sample passes.
  expect(r.inf).toEqual([0, 0, 0, 0.25, 0.25, 0.25, 0, 0, 0.25, 0.25]);
  expect(r.gain).toBe(1);
  expect(r.offInf).toEqual([0, 0, 0.5]);
});

test("DK3.1: the test pedal passes a desk chain bit for bit, engaged and bypassed", async ({ page }) => {
  await page.goto("./dev/host.html");
  await expect(page.locator("#ready")).toHaveText("ready");
  type R = { left: number[]; right: number[] };
  const run = (through: boolean, bypass = false, level = 1) =>
    page.evaluate(
      ([t, b, l]) => (window as unknown as { pedalRender(t: boolean, b: boolean, l: number): Promise<R> }).pedalRender(t as boolean, b as boolean, l as number),
      [through, bypass, level] as const,
    );
  const direct = await run(false);
  const peak = Math.max(...direct.left.map(Math.abs));
  expect(peak).toBeGreaterThan(0.01); // Kettle's trigger sounds
  for (const bypass of [false, true]) {
    const r = await run(true, bypass);
    // Bit for bit: as many differing samples as none.
    const diff = r.left.filter((v, i) => v !== direct.left[i]).length + r.right.filter((v, i) => v !== direct.right[i]).length;
    expect(diff, `bypass ${bypass}`).toBe(0);
  }
  // Engaged at LEVEL 0.5 it halves exactly; bypassed, LEVEL is out of the signal.
  const half = await run(true, false, 0.5);
  expect(half.left.every((v, i) => v === direct.left[i] * 0.5)).toBe(true);
  const out = await run(true, true, 0.5);
  expect(out.left.every((v, i) => v === direct.left[i])).toBe(true);
});

test("DK3.2: SIEVE and BITCRUSH in a desk chain (their own WASM modules)", async ({ page }) => {
  await page.goto("./dev/host.html");
  await expect(page.locator("#ready")).toHaveText("ready");
  type R = { left: number[]; right: number[] };
  const run = (pedal: string, values: Record<string, number | boolean>, bypass = false) =>
    page.evaluate(
      ([p, v, b]) =>
        (window as unknown as { pedalRender(t: boolean, b: boolean, l: number, f: number, p: string, v: object): Promise<R> }).pedalRender(
          true,
          b as boolean,
          1,
          8192,
          p as string,
          v as object,
        ),
      [pedal, values, bypass] as const,
    );
  const direct = await page.evaluate(() => (window as unknown as { pedalRender(t: boolean): Promise<R> }).pedalRender(false));
  const rms = (v: number[]) => Math.sqrt(v.reduce((s, x) => s + x * x, 0) / v.length);
  const diff = (a: R) => a.left.filter((v, i) => v !== direct.left[i]).length;
  // Bypassed, and at MIX 0, either passes the chain bit for bit.
  for (const p of ["sieve", "bitcrush"]) {
    expect(diff(await run(p, {}, true)), `${p} bypassed`).toBe(0);
    expect(diff(await run(p, { mix: 0 })), `${p} at MIX 0`).toBe(0);
  }
  // SIEVE low-pass at its lowest CUTOFF takes most of the sound away; at its highest it
  // leaves it all but whole.
  const low = rms((await run("sieve", { cutoff: 0 })).left);
  const open = rms((await run("sieve", { cutoff: 1 })).left);
  expect(low / rms(direct.left)).toBeLessThan(0.3);
  expect(open / rms(direct.left)).toBeGreaterThan(0.95);
  // BITCRUSH RAW at 6 bits: every sample a multiple of 1/32 (full-scale steps).
  const raw = await run("bitcrush", { raw: true, bits: 6, rate: 1 });
  expect(raw.left.every((v) => Math.abs(v * 32 - Math.round(v * 32)) < 1e-5)).toBe(true);
  expect(new Set(raw.left.map((v) => Math.round(v * 32))).size).toBeGreaterThan(2);
  expect(diff(raw)).toBeGreaterThan(1000);
});

test("DK3.3: CHORUS and REVERB in a desk chain (their own WASM modules, delay lines made at start)", async ({ page }) => {
  await page.goto("./dev/host.html");
  await expect(page.locator("#ready")).toHaveText("ready");
  type R = { left: number[]; right: number[] };
  const frames = 48_000;
  const run = (pedal: string, values: Record<string, number | boolean>, bypass = false, through = true) =>
    page.evaluate(
      ([p, v, b, t, f]) =>
        (window as unknown as { pedalRender(t: boolean, b: boolean, l: number, f: number, p: string, v: object): Promise<R> }).pedalRender(
          t as boolean,
          b as boolean,
          1,
          f as number,
          p as string,
          v as object,
        ),
      [pedal, values, bypass, through, frames] as const,
    );
  const direct = await run("thru", {}, false, false);
  const diff = (a: R) => a.left.filter((v, i) => v !== direct.left[i]).length + a.right.filter((v, i) => v !== direct.right[i]).length;
  for (const p of ["chorus", "reverb"]) {
    expect(diff(await run(p, {}, true)), `${p} bypassed`).toBe(0);
    expect(diff(await run(p, { mix: 0 })), `${p} at MIX 0`).toBe(0);
  }
  const energy = (v: number[], from: number) => v.slice(from).reduce((s, x) => s + x * x, 0);
  // CHORUS wet at full WIDTH: the sides differ.
  const ch = await run("chorus", { mix: 1, width: 1, rate: 1 });
  expect(ch.left.some((v, i) => Math.abs(v - ch.right[i]) > 1e-3)).toBe(true);
  // REVERB at its longest DECAY: a tail long after the trigger has died away.
  const rv = await run("reverb", { mix: 1, decay: 1 });
  const late = Math.floor(frames * 0.7);
  expect(energy(rv.left, late)).toBeGreaterThan(100 * energy(direct.left, late) + 1e-6);
  expect(rv.left.every(Number.isFinite)).toBe(true);
});

test("DK3.4: DELAY's CLOCK follows the desk transport, a tempo change included", async ({ page }) => {
  await page.goto("./dev/host.html");
  await expect(page.locator("#ready")).toHaveText("ready");
  const render = (values: Record<string, number | boolean>, bpm: number, then: number, at: number) =>
    page.evaluate(
      ([v, b, t, a]) =>
        (window as unknown as { delayRender(v: object, b: number, t: number, a: number, s: number): Promise<number[]> }).delayRender(
          v as object,
          b as number,
          t as number,
          a as number,
          1.2,
        ),
      [values, bpm, then, at] as const,
    );
  // The first echo: where the wet signal first peaks.
  const first = (y: number[]) => {
    const i = y.findIndex((v) => Math.abs(v) > 0.05);
    let k = i;
    for (let j = i; j < Math.min(y.length, i + 200); j++) if (Math.abs(y[j]) > Math.abs(y[k])) k = j;
    return k / 48_000;
  };
  // 1/4 at 100 BPM: 0.6 s.
  expect(first(await render({ div: 6 }, 100, 100, 0.05))).toBeCloseTo(0.6, 2);
  // 1/4 at 120 BPM, then 90 BPM 0.1 s in (before the echo): it lands at 0.667 s.
  expect(first(await render({ div: 6 }, 120, 90, 0.1))).toBeCloseTo(60 / 90, 2);
  // SYNC off: TIME (0.25 s on its log knob) whatever the tempo.
  const t = Math.log(0.25 / 0.01) / Math.log(200);
  expect(first(await render({ sync: false, time: t }, 120, 60, 0.1))).toBeCloseTo(0.25, 2);
});

test("DK6.1: the host's own input reaches engines and the mix only through cables from INPUT", async ({ page }) => {
  await page.goto("./dev/host.html");
  await expect(page.locator("#ready")).toHaveText("ready");
  type R = { left: number[]; right: number[]; inL: number[]; inR: number[]; refused: string | null };
  type C = { from: number; to: number; gain: number };
  const run = (cables: C[], mono = false) =>
    page.evaluate(
      ([c, m]) => (window as unknown as { inputRender(c: C[], m: boolean): Promise<R> }).inputRender(c as C[], m as boolean),
      [cables, mono] as const,
    );
  const INPUT = -2;
  const OUT = -1;
  const same = (a: number[], b: number[]) => a.every((v, i) => v === b[i]);
  // Unpatched, the input is not heard (no feedback by default).
  const off = await run([]);
  expect(off.left.every((v) => v === 0) && off.right.every((v) => v === 0)).toBe(true);
  // INPUT → the probe (passes through) → the mix: bit for bit, both sides, no block of delay.
  const via = await run([
    { from: INPUT, to: 0, gain: 1 },
    { from: 0, to: OUT, gain: 1 },
  ]);
  expect(via.refused).toBeNull();
  expect(same(via.left, via.inL) && same(via.right, via.inR)).toBe(true);
  // INPUT straight to the mix at half level (monitoring).
  const mon = await run([{ from: INPUT, to: OUT, gain: 0.5 }]);
  expect(mon.left.every((v, i) => v === Math.fround(0.5 * mon.inL[i]))).toBe(true);
  // A mono input feeds both sides.
  const mono = await run([{ from: INPUT, to: OUT, gain: 1 }], true);
  expect(same(mono.left, mono.inL) && same(mono.right, mono.inL)).toBe(true);
  // INPUT is no place to plug into.
  expect((await run([{ from: 0, to: INPUT, gain: 1 }])).refused).toMatch(/no engine -2/);
});

test("DK7.1: audio ports: each cable sums into its own port of an engine; a port the engine lacks is refused", async ({ page }) => {
  type R = { mix: number[]; rings: number[][]; taken: (Cable & { port?: number })[]; refusals: (string | null)[] };
  const r = await page.evaluate(() => (window as unknown as { portsRender(): Promise<R> }).portsRender());
  expect(r.refusals[0]).toBeNull();
  expect(r.refusals[1]).toMatch(/port 8/);
  expect(r.refusals[2]).toMatch(/engine 0 has no audio port 1/);
  // The refused sets left the first one in play, ports and all.
  expect(r.taken).toEqual([
    { from: 0, to: 3, gain: 1 },
    { from: 1, to: 3, gain: 1, port: 1 },
    { from: 2, to: 3, gain: 2, port: 7 },
    { from: 3, to: OUTPUT, gain: 1 },
  ]);
  // REEL recorded each port apart (each its own ring) and plays their sum.
  expect(r.rings).toEqual([[0.25, 0.25], [-0.5, -0.5], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0.125, 0.125]]);
  for (const v of r.mix) expect(v).toBeCloseTo(0.25 - 0.5 + 0.125, 6);
});

