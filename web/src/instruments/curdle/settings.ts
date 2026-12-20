// Curdle's global settings (crates/curdle `SETTINGS` order: voices), the engine encoding,
// ranges, the CPU fallback (one voice fewer at a time) and the settings-sheet fields.
// The MIDI channel filter and `showValues` are the page's own; `seed` reaches the engine
// when it is created (the swarms' pans, spreads and start phases).

import type { EngineSettings } from "../../kit/instrument";
import { SEED_DEFAULT, cleanSeed, seedField } from "../../kit/ui/seed";
import type { SettingsForm } from "../../kit/ui/settings";

export interface Settings {
  /** Voices 1–4: each is a swarm of 32 oscillators. */
  voices: number;
  /** 0 = every channel, else 1–16. */
  midiChannel: number;
  /** Values under the knobs (else only in the bubble on hover, focus and drag). */
  showValues: boolean;
  /** The random seed, hex. */
  seed: string;
}

export const MAX_VOICES = 4;

export const DEFAULT_SETTINGS: Settings = {
  voices: MAX_VOICES,
  midiChannel: 0,
  showValues: false,
  seed: SEED_DEFAULT,
};

const finite = (x: unknown, d: number) => (typeof x === "number" && Number.isFinite(x) ? x : d);
const clamp = (x: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, x));

export function clampSettings(s: Settings): Settings {
  return {
    voices: clamp(Math.round(finite(s.voices, MAX_VOICES)), 1, MAX_VOICES),
    midiChannel: clamp(Math.round(finite(s.midiChannel, 0)), 0, 16),
    showValues: s.showValues === true,
    seed: cleanSeed(s.seed),
  };
}

export const ENGINE_SETTINGS: EngineSettings<Settings> = {
  defaults: DEFAULT_SETTINGS,
  encode: (s) => [s.voices],
  decode: ([voices]) => ({ ...DEFAULT_SETTINGS, voices }),
  clamp: clampSettings,
  // Each voice is a quarter of the load: drop one at a time, down to two.
  lower: (s) => (s.voices > 2 ? { ...s, voices: s.voices - 1 } : undefined),
};

const voiceOpts = Array.from({ length: MAX_VOICES }, (_, i) => `<option value="${i + 1}">${i + 1}</option>`).join("");
const chOpts = ['<option value="0">Omni (all channels)</option>']
  .concat(Array.from({ length: 16 }, (_, i) => `<option value="${i + 1}">${i + 1}</option>`))
  .join("");
type El = HTMLInputElement & HTMLSelectElement;
const seed = seedField();
const el = (f: HTMLFormElement, n: string) => f.elements.namedItem(n) as El;

export const SETTINGS_FORM: SettingsForm<Settings> = {
  html: `
    <label>Voices <select name="voices">${voiceOpts}</select>
      <small>Each voice is a swarm of 32 oscillators; fewer voices use less CPU.</small></label>
    <label>MIDI channel <select name="midiChannel">${chOpts}</select></label>
    <label><input type="checkbox" name="showValues" /> Values under the knobs
      <small>Off: a knob's value shows in a bubble while you point at or turn it.</small></label>${seed.html}`,
  read: (f) =>
    clampSettings({
      voices: Number(el(f, "voices").value),
      midiChannel: Number(el(f, "midiChannel").value),
      showValues: el(f, "showValues").checked,
      seed: seed.read(f),
    }),
  show: (f, s) => {
    el(f, "voices").value = String(s.voices);
    el(f, "midiChannel").value = String(s.midiChannel);
    el(f, "showValues").checked = s.showValues;
    seed.show(f, s.seed);
  },
  wire: seed.wire,
};
