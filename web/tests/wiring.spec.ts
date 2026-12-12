// P11.7: control-to-engine wiring. Every control in controls.json, operated through the
// panel, changes its parameter in the engine (read back through the debug hook,
// Synth.debug(), WASM ABI 3). Loading a program sets every programmable value. The
// pitch and mod wheels change the sound as well as the value (a P10 verifier note).
// Needs Web Audio: Chromium locally, WebKit in CI (D-045).
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { expect, test, type Page } from "@playwright/test";
import { CONTROLS } from "../src/instruments/fivefold/controls.generated";

const repo = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));

async function start(page: Page) {
  await page.goto("./fivefold/");
  await page.evaluate(() => {
    localStorage.clear();
    localStorage.setItem("fivefold.extended.v1", "true"); // the arp pane too (P15.4)
  });
  await page.reload();
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running", { timeout: 15_000 });
}

const engine = (page: Page) => page.evaluate(async () => (await window.fivefoldRuntime.synth!.debug()).values);
const engineValue = async (page: Page, id: string) => (await engine(page))[id];

test("every control changes its engine parameter", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await start(page);
  const checked: string[] = [];
  for (const c of CONTROLS) {
    const el = page.locator(`[data-control="${c.id}"]`);
    await el.scrollIntoViewIfNeeded();
    if (c.kind === "knob" || c.kind === "wheel") {
      expect(await engineValue(page, c.id), `${c.id} starts at the panel default`).toBeCloseTo(c.default as number, 4);
      await el.focus();
      await page.keyboard.press("End");
      await expect.poll(() => engineValue(page, c.id), { message: `${c.id} to max` }).toBeCloseTo(c.max!, 4);
      await page.keyboard.press("Home");
      await expect.poll(() => engineValue(page, c.id), { message: `${c.id} to min` }).toBeCloseTo(c.min!, 4);
      // Leave it at its default for the controls after it.
      await el.dblclick();
    } else if (c.kind === "switch") {
      const before = await engineValue(page, c.id);
      expect(before, `${c.id} starts at the panel default`).toBe(c.default ? 1 : 0);
      await el.click();
      await expect.poll(() => engineValue(page, c.id), { message: `${c.id} toggled` }).toBe(1 - before);
      await el.click();
      await expect.poll(() => engineValue(page, c.id), { message: `${c.id} back` }).toBe(before);
    } else if (c.kind === "pedal") {
      await el.focus();
      await page.keyboard.down("Space");
      await expect.poll(() => engineValue(page, c.id), { message: `${c.id} held` }).toBe(1);
      await page.keyboard.up("Space");
      await expect.poll(() => engineValue(page, c.id), { message: `${c.id} released` }).toBe(0);
    } else {
      // The one action: Retune (settings-audio.spec.ts checks it reaches the engine).
      expect(c.id).toBe("retune");
    }
    checked.push(c.id);
  }
  expect(checked).toHaveLength(CONTROLS.length);
});

test("loading a program sets every programmable value in the engine", async ({ page }) => {
  await start(page);
  const index = JSON.parse(readFileSync(repo("presets/index.json"), "utf-8"));
  const entry = index.presets.find((e: { name: string }) => e.name === "Squelch");
  const params = JSON.parse(readFileSync(repo(`presets/${entry.file}`), "utf-8")).params as Record<string, number | boolean>;
  await page.locator("#programs [role=option]").filter({ hasText: /^Squelch/ }).click();
  await expect
    .poll(async () => {
      const v = await engine(page);
      return Object.entries(params).filter(([id, x]) => Math.abs(v[id] - Number(x)) > 1e-4).map(([id]) => id);
    })
    .toEqual([]);
});

/** Fundamental of the output by autocorrelation of one analyser frame (Hz). */
const pitch = (page: Page) =>
  page.evaluate(() => {
    const rt = window.fivefoldRuntime;
    const a = rt.analyser!;
    const x = new Float32Array(a.fftSize);
    a.getFloatTimeDomainData(x);
    const fs = rt.ctx!.sampleRate;
    const lo = Math.floor(fs / 1000);
    const hi = Math.ceil(fs / 60);
    const n = x.length - hi;
    let best = 0;
    let lag = 0;
    const r = (k: number) => {
      let s = 0;
      for (let i = 0; i < n; i++) s += x[i] * x[i + k];
      return s;
    };
    const r0 = r(0);
    // First lag past the zero-lag lobe whose correlation is near the best: the period.
    const rs: number[] = [];
    for (let k = lo; k <= hi; k++) rs.push(r(k));
    for (let k = 0; k < rs.length; k++) if (rs[k] > best) best = rs[k];
    for (let k = 1; k < rs.length - 1; k++) {
      if (rs[k] >= 0.9 * best && rs[k] >= rs[k - 1] && rs[k] >= rs[k + 1]) {
        lag = k + lo;
        // Parabolic refinement.
        const d = (rs[k - 1] - rs[k + 1]) / (2 * (rs[k - 1] - 2 * rs[k] + rs[k + 1]));
        return r0 > 0 ? fs / (lag + (Number.isFinite(d) ? d : 0)) : 0;
      }
    }
    return 0;
  });

async function pitches(page: Page, count: number, everyMs: number): Promise<number[]> {
  const out: number[] = [];
  for (let i = 0; i < count; i++) {
    out.push(await pitch(page));
    await page.waitForTimeout(everyMs);
  }
  return out;
}

test("the pitch wheel bends a held note; the mod wheel adds wheel-mod vibrato", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await start(page);
  await page.evaluate(() => window.fivefoldRuntime.synth!.noteOn(57, 100)); // A3
  await page.waitForTimeout(300);
  const base = (await pitches(page, 3, 50)).sort()[1];
  expect(base).toBeGreaterThan(200);
  expect(base).toBeLessThan(240);

  const wheel = page.locator('[data-control="pitch_wheel"]');
  await wheel.focus();
  await page.keyboard.press("End"); // full up: +7 semitones (controls.json)
  await page.waitForTimeout(200);
  const bent = (await pitches(page, 3, 50)).sort()[1];
  expect(bent / base).toBeGreaterThan(2 ** (6.5 / 12));
  expect(bent / base).toBeLessThan(2 ** (7.5 / 12));
  await wheel.dblclick(); // back to centre
  await page.waitForTimeout(200);

  // Wheel-mod: LFO (source mix at LFO) to Freq A, depth set by the mod wheel.
  const flat = await pitches(page, 12, 100);
  await page.locator('[data-control="wmod_freq_a"]').click();
  await page.locator('[data-control="mod_wheel"]').focus();
  await page.keyboard.press("End");
  await page.waitForTimeout(200);
  const vib = await pitches(page, 12, 100); // 1.2 s, about one LFO period at 0.89 Hz
  const spread = (p: number[]) => Math.max(...p) / Math.min(...p);
  test.info().annotations.push({ type: "pitch", description: `base ${base.toFixed(1)} bent ${bent.toFixed(1)} flat ${spread(flat).toFixed(4)} vib ${spread(vib).toFixed(4)}` });
  expect(spread(flat)).toBeLessThan(1.01);
  expect(spread(vib)).toBeGreaterThan(1.03);
});
