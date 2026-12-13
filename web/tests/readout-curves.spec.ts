// V3: readouts for the shaped tapers. Skillet's VCO MOD AMOUNT reads its squared taper,
// VOLUME its audio taper in dB, and GLIDE at 0 reads "off". The kit modules are imported
// straight from the dev server.
import { expect, test } from "@playwright/test";

test("squared, audio and off-at-min readouts", async ({ page }) => {
  await page.goto("/rack/");
  const r = await page.evaluate(async () => {
    // Paths in variables: the browser loads them from the dev server, tsc does not resolve them.
    const paths = ["/src/kit/ui/format.ts", "/src/instruments/skillet/controls.generated.ts"];
    const f = await import(paths[0]);
    const t = await import(paths[1]);
    const by = (id: string) => t.CONTROLS.find((c: { id: string }) => c.id === id)!;
    const read = (id: string, v: number) => f.formatValue(by(id), v, undefined, []);
    return {
      mod0: read("vco_mod_amount", 0),
      mod5: read("vco_mod_amount", 5),
      mod10: read("vco_mod_amount", 10),
      vol0: read("volume", 0),
      vol1: read("volume", 1),
      vol5: read("volume", 5),
      vol10: read("volume", 10),
      glide0: read("glide", 0),
      glide10: read("glide", 10),
      taper: [0, 0.05, 0.1, 0.5, 1].map((x) => f.audioTaper(x)),
    };
  });
  expect(r.mod0).toBe("0.00 oct/V");
  expect(r.mod5).toBe("0.25 oct/V");
  expect(r.mod10).toBe("1.00 oct/V");
  expect(r.vol0).toBe("−∞ dB");
  expect(r.vol1).toBe("−40.0 dB");
  expect(r.vol5).toBe("−22.2 dB");
  expect(r.vol10).toBe("0.0 dB");
  expect(r.glide0).toBe("off");
  expect(r.glide10).toBe("3.00 s");
  expect(r.taper[0]).toBe(0);
  expect(r.taper[1]).toBeCloseTo(0.005, 6);
  expect(r.taper[2]).toBeCloseTo(0.01, 6);
  expect(r.taper[4]).toBe(1);
});
