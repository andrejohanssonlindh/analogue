// Whisk's global settings (crates/whisk `SETTINGS` order: midi_channel, cv_unipolar,
// reset_recall [WM pp.46–47]), the engine encoding, ranges and the settings-sheet fields.
// `showValues` is the page's own; `seed` (W0.6) reaches the engine when it is created. The
// MIDI channel filter is the page's MIDI input's (as Colander's).

import type { EngineSettings } from "../../kit/instrument";
import { SEED_DEFAULT, cleanSeed, seedField } from "../../kit/ui/seed";
import type { SettingsForm } from "../../kit/ui/settings";

export interface Settings {
  /** 0 = every channel (omni, the original's default), else 1–16. */
  midiChannel: number;
  /** SEQ1 / SEQ2 CV outputs 0..+5 V instead of −5..+5 V. */
  cvUnipolar: boolean;
  /** A RESET IN pulse also recalls the buffer. */
  resetRecall: boolean;
  /** Values under the knobs (else only in the bubble on hover, focus and drag). */
  showValues: boolean;
  /** The random seed, hex (CORRUPT's draws, the noise, the start phases). */
  seed: string;
}

export const DEFAULT_SETTINGS: Settings = {
  midiChannel: 0,
  cvUnipolar: false,
  resetRecall: false,
  showValues: false,
  seed: SEED_DEFAULT,
};

const finite = (x: unknown, d: number) => (typeof x === "number" && Number.isFinite(x) ? x : d);

export function clampSettings(s: Settings): Settings {
  return {
    midiChannel: Math.min(16, Math.max(0, Math.round(finite(s.midiChannel, 0)))),
    cvUnipolar: s.cvUnipolar === true,
    resetRecall: s.resetRecall === true,
    showValues: s.showValues === true,
    seed: cleanSeed(s.seed),
  };
}

export const ENGINE_SETTINGS: EngineSettings<Settings> = {
  defaults: DEFAULT_SETTINGS,
  encode: (s) => [s.midiChannel, s.cvUnipolar ? 1 : 0, s.resetRecall ? 1 : 0],
  decode: ([midiChannel, unipolar, recall]) => ({
    midiChannel,
    cvUnipolar: unipolar === 1,
    resetRecall: recall === 1,
    showValues: DEFAULT_SETTINGS.showValues,
    seed: DEFAULT_SETTINGS.seed,
  }),
  clamp: clampSettings,
};

const chOpts = ['<option value="0">Omni (all channels)</option>']
  .concat(Array.from({ length: 16 }, (_, i) => `<option value="${i + 1}">${i + 1}</option>`))
  .join("");
type El = HTMLInputElement & HTMLSelectElement;
const seed = seedField();
const el = (f: HTMLFormElement, n: string) => f.elements.namedItem(n) as El;

export const SETTINGS_FORM: SettingsForm<Settings> = {
  html: `
    <label>MIDI channel <select name="midiChannel">${chOpts}</select>
      <small>Notes trigger the envelopes while stopped and transpose the quantizer's root.</small></label>
    <label><input type="checkbox" name="cvUnipolar" /> SEQ CV outputs 0 to +5 V
      <small>Off: −5 to +5 V. The internal SEQ amounts stay bipolar.</small></label>
    <label><input type="checkbox" name="resetRecall" /> RESET IN recalls the buffer
      <small>A pulse at RESET also brings back the saved sequences.</small></label>
    <label><input type="checkbox" name="showValues" /> Values under the knobs
      <small>Off: a knob's value shows in a bubble while you point at or turn it.</small></label>${seed.html}`,
  read: (f) =>
    clampSettings({
      midiChannel: Number(el(f, "midiChannel").value),
      cvUnipolar: el(f, "cvUnipolar").checked,
      resetRecall: el(f, "resetRecall").checked,
      showValues: el(f, "showValues").checked,
      seed: seed.read(f),
    }),
  show: (f, s) => {
    el(f, "midiChannel").value = String(s.midiChannel);
    el(f, "cvUnipolar").checked = s.cvUnipolar;
    el(f, "resetRecall").checked = s.resetRecall;
    el(f, "showValues").checked = s.showValues;
    seed.show(f, s.seed);
  },
  wire: seed.wire,
};
