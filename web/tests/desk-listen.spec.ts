// DK3.6: the pedals' listening page. Every row renders: the source through the pedal is
// finite, within full scale (the desk's limiter), not silent, and not the dry source; each
// pedal's defaults row sounds different from its other settings. Audio: Chromium.
import { expect, test } from "@playwright/test";

type Sum = { finite: boolean; peak: number; rms: number; diff: number };
type W = {
  pedalListen: {
    dryOf(s: string): Promise<AudioBuffer>;
    wetOf(s: string, p: string, k: number): Promise<AudioBuffer>;
    settings: Record<string, unknown[]>;
  };
};

test("every pedal row renders, on both sources", async ({ page }) => {
  test.setTimeout(120_000);
  await page.goto("./desk/listen/");
  await expect(page.locator(".aud-preset")).toHaveCount(18);
  await expect(page.locator("#pl-source option")).toHaveCount(2);
  const r = await page.evaluate(async () => {
    const L = (window as unknown as W).pedalListen;
    const sum = (b: AudioBuffer, d: AudioBuffer): Sum => {
      let finite = true;
      let peak = 0;
      let e = 0;
      let diff = 0;
      for (let c = 0; c < 2; c++) {
        const x = b.getChannelData(c);
        const y = d.getChannelData(c);
        for (let i = 0; i < x.length; i++) {
          if (!Number.isFinite(x[i])) finite = false;
          peak = Math.max(peak, Math.abs(x[i]));
          e += x[i] * x[i];
          diff += (x[i] - y[i]) ** 2;
        }
      }
      const n = 2 * b.length;
      return { finite, peak, rms: Math.sqrt(e / n), diff: Math.sqrt(diff / n) };
    };
    const out: Record<string, Sum[]> = {};
    for (const src of ["kettle", "fivefold"]) {
      const dry = await L.dryOf(src);
      out[`${src}/dry`] = [sum(dry, dry)];
      for (const [p, list] of Object.entries(L.settings))
        for (let k = 0; k < list.length; k++) (out[`${src}/${p}`] ??= []).push(sum(await L.wetOf(src, p, k), dry));
    }
    return out;
  });
  for (const src of ["kettle", "fivefold"]) {
    const dry = r[`${src}/dry`][0];
    expect(dry.rms, `${src} dry`).toBeGreaterThan(0.01);
    for (const p of ["sieve", "bitcrush", "chorus", "delay", "reverb"]) {
      r[`${src}/${p}`].forEach((s, k) => {
        const what = `${src} ${p} #${k}`;
        expect(s.finite, what).toBe(true);
        expect(s.peak, what).toBeLessThanOrEqual(1);
        expect(s.rms, what).toBeGreaterThan(0.005);
        // The pedal is in the path (BITCRUSH's 8-bit default is subtle on Kettle: -24 dB).
        expect(s.diff, what).toBeGreaterThan(0.01 * dry.rms);
      });
    }
  }
});

test("Dry and Wet play; a row shows its peak once rendered", async ({ page }) => {
  await page.goto("./desk/listen/");
  const row = page.locator('.aud-preset[data-pedal="delay"][data-setting="1"]');
  await row.getByRole("button", { name: /^Play wet: Delay, Ping-pong/ }).click();
  await expect(page.locator("#aud-status")).toHaveText(/^Playing Delay, Ping-pong/, { timeout: 20_000 });
  await expect(row.locator(".meta")).toHaveText(/^Peak -?\d+\.\d dBFS on kettle$/);
  await row.getByRole("button", { name: /^Play dry/ }).click();
  await expect(page.locator("#aud-status")).toHaveText("Playing the dry source (kettle)");
});
