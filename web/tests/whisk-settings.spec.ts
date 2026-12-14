// W5.2: Whisk's settings in the browser: the defaults encode to the engine's (crates/whisk
// SETTINGS: midi_channel 0 = omni, cv_unipolar 0, reset_recall 0 [WM pp.46–47]),
// decode(encode(x)) and the sheet's fields round-trip, and clamping keeps the ranges.
import { expect, test } from "@playwright/test";

test("whisk settings: defaults, encoding and the form round trip", async ({ page }) => {
  await page.goto("/desk/");
  const r = await page.evaluate(async () => {
    // A path in a variable: the browser loads it from the dev server, tsc does not resolve it.
    const path = "/src/instruments/whisk/settings.ts";
    const m = await import(path);
    const other = { midiChannel: 7, cvUnipolar: true, resetRecall: true, showValues: true, seed: "0123456789abcdef" };
    const f = document.createElement("form");
    f.innerHTML = m.SETTINGS_FORM.html;
    document.body.append(f);
    m.SETTINGS_FORM.wire?.(f);
    m.SETTINGS_FORM.show(f, other);
    return {
      defaults: m.ENGINE_SETTINGS.encode(m.DEFAULT_SETTINGS),
      encoded: m.ENGINE_SETTINGS.encode(other),
      decoded: m.ENGINE_SETTINGS.decode(m.ENGINE_SETTINGS.encode(other)),
      read: m.SETTINGS_FORM.read(f),
      other,
      def: m.DEFAULT_SETTINGS,
      clamped: m.clampSettings({ ...m.DEFAULT_SETTINGS, midiChannel: 40, seed: "not hex" }),
      channels: f.querySelectorAll('select[name="midiChannel"] option').length,
    };
  });
  expect(r.defaults).toEqual([0, 0, 0]);
  expect(r.encoded).toEqual([7, 1, 1]);
  expect(r.decoded).toEqual({ ...r.other, showValues: false, seed: r.def.seed });
  expect(r.read).toEqual(r.other);
  expect(r.clamped.midiChannel).toBe(16);
  expect(r.clamped.seed).toBe(r.def.seed);
  expect(r.channels).toBe(17);
});
