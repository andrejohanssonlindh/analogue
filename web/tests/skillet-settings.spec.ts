// S3.10: Skillet's setup settings in the browser: the defaults encode to the engine's
// (SPEC §2.5, crates/skillet/tests/settings.rs), decode(encode(x)) and the sheet's
// fields round-trip, and clamping keeps the listed PPQN values.
import { expect, test } from "@playwright/test";

test("skillet settings: defaults, encoding and the form round trip", async ({ page }) => {
  await page.goto("/desk/");
  const r = await page.evaluate(async () => {
    // A path in a variable: the browser loads it from the dev server, tsc does not resolve it.
    const path = "/src/instruments/skillet/settings.ts";
    const m = await import(path);
    const other = {
      midiChannel: 0,
      followMidiClock: false,
      followMidiStartStop: false,
      tempoJackMode: 3,
      clockInPpqn: 24,
      tempoJackUnipolar: true,
      delayPatternChange: false,
      loadSavedTiming: false,
      saveMode: 2,
      assignSource: 15,
      clockOutPpqn: 48,
      clockOutSwing: false,
      accentOutCvOnly: true,
      showValues: true,
      // S5.6, the page's own (not encoded): a port not connected is kept and listed.
      midiOut: true,
      midiOutPort: "Elsewhere",
    };
    const f = document.createElement("form");
    f.innerHTML = m.SETTINGS_FORM.html;
    document.body.append(f);
    m.SETTINGS_FORM.show(f, other);
    const read = m.SETTINGS_FORM.read(f);
    return {
      defaults: m.ENGINE_SETTINGS.encode(m.DEFAULT_SETTINGS),
      encoded: m.ENGINE_SETTINGS.encode(other),
      decoded: m.ENGINE_SETTINGS.decode(m.ENGINE_SETTINGS.encode(other)),
      read,
      other,
      clamped: m.clampSettings({ ...m.DEFAULT_SETTINGS, clockInPpqn: 20, clockOutPpqn: 40, assignSource: 99 }),
      sources: m.ASSIGN_SOURCES.length,
      options: f.querySelectorAll('select[name="clockInPpqn"] option').length,
    };
  });
  expect(r.defaults).toEqual([1, 1, 1, 1, 4, 0, 1, 1, 0, 1, 4, 1, 0]);
  expect(r.encoded).toEqual([0, 0, 0, 3, 24, 1, 0, 0, 2, 15, 48, 0, 1]);
  expect(r.decoded).toEqual({ ...r.other, showValues: false, midiOut: false, midiOutPort: "" });
  expect(r.read).toEqual(r.other);
  expect([r.clamped.clockInPpqn, r.clamped.clockOutPpqn, r.clamped.assignSource]).toEqual([24, 48, 15]);
  expect(r.sources).toBe(16);
  expect(r.options).toBe(16);
});
