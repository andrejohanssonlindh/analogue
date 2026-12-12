// Fivefold's global settings (P9.3, D-041): their type, the engine encoding
// (crates/engine `SETTINGS` order), ranges, the CPU fallback step and the settings-sheet
// fields. The sheet itself is the kit's (kit/ui/settings.ts).

import type { EngineSettings } from "../../kit/instrument";
import type { SettingsForm } from "../../kit/ui/settings";

export interface Settings {
  voices: number;
  slop: number;
  quality: 2 | 4;
  stepped: boolean;
  a4Hz: number;
  velocity: boolean;
  midiChannel: number;
}

/** Engine defaults (crates/engine/src/settings.rs). */
export const DEFAULT_SETTINGS: Settings = {
  voices: 5,
  slop: 1,
  quality: 4,
  stepped: false,
  a4Hz: 440,
  velocity: false,
  midiChannel: 0,
};

// Ranges from crates/engine/src/settings.rs (D-041).
const SLOP_MAX = 2;
const A4_MIN = 415;
const A4_MAX = 466;

const finite = (x: unknown, d: number) => (typeof x === "number" && Number.isFinite(x) ? x : d);
const clamp = (x: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, x));

export function clampSettings(s: Settings): Settings {
  return {
    voices: clamp(Math.round(finite(s.voices, 5)), 1, 10),
    slop: clamp(finite(s.slop, 1), 0, SLOP_MAX),
    quality: s.quality === 2 ? 2 : 4,
    stepped: s.stepped === true,
    a4Hz: clamp(finite(s.a4Hz, 440), A4_MIN, A4_MAX),
    velocity: s.velocity === true,
    midiChannel: clamp(Math.round(finite(s.midiChannel, 0)), 0, 16),
  };
}

export const ENGINE_SETTINGS: EngineSettings<Settings> = {
  defaults: DEFAULT_SETTINGS,
  encode: (s) => [s.voices, s.slop, s.quality, s.stepped ? 1 : 0, s.a4Hz, s.velocity ? 1 : 0, s.midiChannel],
  decode: ([voices, slop, quality, stepped, a4Hz, velocity, midiChannel]) => ({
    voices,
    slop,
    quality: quality === 2 ? 2 : 4,
    stepped: stepped !== 0,
    a4Hz,
    velocity: velocity !== 0,
    midiChannel,
  }),
  clamp: clampSettings,
  // P13.4: 4x -> 2x filter oversampling costs about 28 % less (D-043).
  lower: (s) => (s.quality === 4 ? { ...s, quality: 2 } : undefined),
};

const SLOP_WORDS = (v: number) => (v === 0 ? "ideal" : v < 0.75 ? "tight" : v <= 1.25 ? "typical" : v < 1.75 ? "loose" : "worn");

const voiceOpts = Array.from({ length: 10 }, (_, i) => `<option value="${i + 1}">${i + 1}${i === 4 ? " (the instrument)" : ""}</option>`).join("");
const chOpts = ['<option value="0">Omni (all channels)</option>']
  .concat(Array.from({ length: 16 }, (_, i) => `<option value="${i + 1}">${i + 1}</option>`))
  .join("");

type El = HTMLInputElement & HTMLSelectElement;
const el = (f: HTMLFormElement, n: string) => f.elements.namedItem(n) as El;

export const SETTINGS_FORM: SettingsForm<Settings> = {
  html: `
        <label>Voices <select name="voices">${voiceOpts}</select>
          <small>Fewer voices use less CPU.</small></label>
        <label>Analog imperfection
          <span class="settings-range"><input name="slop" type="range" min="0" max="${SLOP_MAX}" step="0.05" />
          <output></output></span>
          <small>Tolerances, drift and tuning errors: 0 ideal, 1 typical, 2 worn.</small></label>
        <label>Filter quality <select name="quality">
          <option value="4">High (4× oversampling)</option>
          <option value="2">Standard (2×, less CPU)</option></select></label>
        <label>Knob mode <select name="stepped">
          <option value="smooth">Smooth</option>
          <option value="stepped">Stepped (stored resolution)</option></select></label>
        <label>Tuning reference <span class="settings-unit"><input name="a4Hz" type="number" min="${A4_MIN}" max="${A4_MAX}" step="0.1" inputmode="decimal" /> Hz for A4</span></label>
        <label>MIDI channel <select name="midiChannel">${chOpts}</select></label>
        <label class="settings-check"><input name="velocity" type="checkbox" /> Velocity
          <small>Key velocity sets the note level (the original has none).</small></label>`,
  live: ["slop"],
  read: (f) =>
    clampSettings({
      voices: Number(el(f, "voices").value),
      slop: Number(el(f, "slop").value),
      quality: el(f, "quality").value === "2" ? 2 : 4,
      stepped: el(f, "stepped").value === "stepped",
      a4Hz: el(f, "a4Hz").value === "" ? NaN : Number(el(f, "a4Hz").value),
      velocity: el(f, "velocity").checked,
      midiChannel: Number(el(f, "midiChannel").value),
    }),
  show: (f, s) => {
    el(f, "voices").value = String(s.voices);
    el(f, "slop").value = String(s.slop);
    f.querySelector("output")!.textContent = `${s.slop.toFixed(2)} · ${SLOP_WORDS(s.slop)}`;
    el(f, "quality").value = String(s.quality);
    el(f, "stepped").value = s.stepped ? "stepped" : "smooth";
    const a4 = el(f, "a4Hz");
    if (document.activeElement !== a4 || a4.value === "" || Number(a4.value) !== s.a4Hz) a4.value = String(s.a4Hz);
    el(f, "midiChannel").value = String(s.midiChannel);
    el(f, "velocity").checked = s.velocity;
  },
};
