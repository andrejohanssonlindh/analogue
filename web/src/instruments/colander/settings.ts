// Colander's global settings (crates/colander `SETTINGS` order: midi_channel, fine_tune,
// rhythm_logic, note_priority, midi_transport; D-119), the engine encoding, ranges and the
// settings-sheet fields. `showValues` is the page's own: the engine does not see it; `seed`
// (W0.6) reaches the engine when it is created.

import type { EngineSettings } from "../../kit/instrument";
import { SEED_DEFAULT, cleanSeed, seedField } from "../../kit/ui/seed";
import type { SettingsForm } from "../../kit/ui/settings";

export type RhythmLogic = "or" | "xor";
export type NotePriority = "last" | "low" | "high";

export interface Settings {
  /** 0 = every channel (omni), else 1–16. */
  midiChannel: number;
  /** Both VCOs, cents (±50). */
  fineTune: number;
  /** How the rhythm generators assigned to a sequencer combine (also MIDI CC 113). */
  rhythmLogic: RhythmLogic;
  /** Which held MIDI note plays (also MIDI CC 91). */
  notePriority: NotePriority;
  /** MIDI start, stop and continue run the sequencers. */
  midiTransport: boolean;
  /** Values under the knobs (else only in the bubble on hover, focus and drag). */
  showValues: boolean;
  /** The random seed, hex (the oscillators' start phases). */
  seed: string;
}

export const DEFAULT_SETTINGS: Settings = {
  midiChannel: 1,
  fineTune: 0,
  rhythmLogic: "or",
  notePriority: "last",
  midiTransport: true,
  showValues: false,
  seed: SEED_DEFAULT,
};

const finite = (x: unknown, d: number) => (typeof x === "number" && Number.isFinite(x) ? x : d);
const PRIORITIES: readonly NotePriority[] = ["last", "low", "high"];

export function clampSettings(s: Settings): Settings {
  return {
    midiChannel: Math.min(16, Math.max(0, Math.round(finite(s.midiChannel, 1)))),
    fineTune: Math.min(50, Math.max(-50, Math.round(finite(s.fineTune, 0)))),
    rhythmLogic: s.rhythmLogic === "xor" ? "xor" : "or",
    notePriority: PRIORITIES.includes(s.notePriority) ? s.notePriority : "last",
    midiTransport: s.midiTransport !== false,
    showValues: s.showValues === true,
    seed: cleanSeed(s.seed),
  };
}

export const ENGINE_SETTINGS: EngineSettings<Settings> = {
  defaults: DEFAULT_SETTINGS,
  encode: (s) => [s.midiChannel, s.fineTune, s.rhythmLogic === "xor" ? 1 : 0, PRIORITIES.indexOf(s.notePriority), s.midiTransport ? 1 : 0],
  decode: ([midiChannel, fineTune, logic, priority, transport]) => ({
    midiChannel,
    fineTune,
    rhythmLogic: logic === 1 ? "xor" : "or",
    notePriority: PRIORITIES[priority] ?? "last",
    midiTransport: transport !== 0,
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
      <small>Notes play both oscillators while stopped and transpose the sequence while playing.</small></label>
    <label>Fine tune (cents) <input type="number" name="fineTune" min="-50" max="50" step="1" />
      <small>Both oscillators.</small></label>
    <label>Rhythm logic <select name="rhythmLogic">
      <option value="or">OR: a step on every pulse of an assigned rhythm</option>
      <option value="xor">XOR: a step when exactly one assigned rhythm pulses</option></select></label>
    <label>Note priority <select name="notePriority">
      <option value="last">Last note</option>
      <option value="low">Lowest note</option>
      <option value="high">Highest note</option></select></label>
    <label><input type="checkbox" name="midiTransport" /> MIDI start and stop
      <small>MIDI start, stop and continue run the sequencers; MIDI clock drives them while it comes.</small></label>
    <label><input type="checkbox" name="showValues" /> Values under the knobs
      <small>Off: a knob's value shows in a bubble while you point at or turn it.</small></label>${seed.html}`,
  read: (f) =>
    clampSettings({
      midiChannel: Number(el(f, "midiChannel").value),
      fineTune: Number(el(f, "fineTune").value),
      rhythmLogic: el(f, "rhythmLogic").value as RhythmLogic,
      notePriority: el(f, "notePriority").value as NotePriority,
      midiTransport: el(f, "midiTransport").checked,
      showValues: el(f, "showValues").checked,
      seed: seed.read(f),
    }),
  show: (f, s) => {
    el(f, "midiChannel").value = String(s.midiChannel);
    el(f, "fineTune").value = String(s.fineTune);
    el(f, "rhythmLogic").value = s.rhythmLogic;
    el(f, "notePriority").value = s.notePriority;
    el(f, "midiTransport").checked = s.midiTransport;
    el(f, "showValues").checked = s.showValues;
    seed.show(f, s.seed);
  },
  wire: seed.wire,
};
