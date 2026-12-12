// Kettle's global settings (crates/kettle `SETTINGS` order: midi_channel, clock_source):
// their type, the engine encoding, ranges and the settings-sheet fields (D-066, D-069).
// `midiOut` is the page's own (MIDI out of the hits, K5.4), and so are the panel's
// `showValues` and `tempoBpm` (D-075): the engine does not see them.

import type { EngineSettings } from "../../kit/instrument";
import type { SettingsForm } from "../../kit/ui/settings";

export interface Settings {
  midiChannel: number;
  /** The sequencer's clock: the TEMPO knob, or MIDI clock (with SCALE). */
  clockSource: "internal" | "midi";
  /** Send each hit to the MIDI outputs as a note (step pitch and velocity). */
  midiOut: boolean;
  /** The output to send to by name; "" = every output. */
  midiOutPort: string;
  /** Values under the knobs (else only in the bubble on hover, focus and drag). */
  showValues: boolean;
  /** Tempo readout in BPM (four steps a beat) instead of steps per second. */
  tempoBpm: boolean;
}

export const DEFAULT_SETTINGS: Settings = {
  midiChannel: 0,
  clockSource: "internal",
  midiOut: false,
  midiOutPort: "",
  showValues: false,
  tempoBpm: true,
};

const finite = (x: unknown, d: number) => (typeof x === "number" && Number.isFinite(x) ? x : d);

export function clampSettings(s: Settings): Settings {
  return {
    midiChannel: Math.min(16, Math.max(0, Math.round(finite(s.midiChannel, 0)))),
    clockSource: s.clockSource === "midi" ? "midi" : "internal",
    midiOut: s.midiOut === true,
    midiOutPort: typeof s.midiOutPort === "string" ? s.midiOutPort.slice(0, 200) : "",
    showValues: s.showValues === true,
    tempoBpm: s.tempoBpm !== false,
  };
}

// MIDI output names for the port list, set by the page once MIDI has started.
let outputNames: string[] = [];
export function setMidiOutputs(names: string[]): void {
  outputNames = names;
}

export const ENGINE_SETTINGS: EngineSettings<Settings> = {
  defaults: DEFAULT_SETTINGS,
  encode: (s) => [s.midiChannel, s.clockSource === "midi" ? 1 : 0],
  decode: ([midiChannel, clock]) => ({
    midiChannel,
    clockSource: clock === 1 ? "midi" : "internal",
    midiOut: false,
    midiOutPort: "",
    showValues: DEFAULT_SETTINGS.showValues,
    tempoBpm: DEFAULT_SETTINGS.tempoBpm,
  }),
  clamp: clampSettings,
};

const chOpts = ['<option value="0">Omni (all channels)</option>']
  .concat(Array.from({ length: 16 }, (_, i) => `<option value="${i + 1}">${i + 1}</option>`))
  .join("");

type El = HTMLInputElement & HTMLSelectElement;
const el = (f: HTMLFormElement, n: string) => f.elements.namedItem(n) as El;

export const SETTINGS_FORM: SettingsForm<Settings> = {
  html: `
        <label>MIDI channel <select name="midiChannel">${chOpts}</select>
          <small>Notes play the voice while the sequencer is stopped.</small></label>
        <label>Clock <select name="clockSource">
          <option value="internal">Internal (Tempo knob)</option>
          <option value="midi">MIDI clock (Clock Scale sets the step length)</option></select>
          <small>With MIDI clock, MIDI start, stop and continue run the sequencer.</small></label>
        <label><input type="checkbox" name="midiOut" /> MIDI out
          <small>While the sequencer runs, each hit goes to the MIDI outputs as a note (step pitch, velocity) on the MIDI channel (1 when Omni).</small></label>
        <label>MIDI out port <select name="midiOutPort"></select>
          <small>The list fills once audio (and MIDI) has started.</small></label>
        <label><input type="checkbox" name="showValues" /> Values under the knobs
          <small>Off: a knob's value shows in a bubble while you point at or turn it.</small></label>
        <label><input type="checkbox" name="tempoBpm" /> Tempo in BPM
          <small>Four steps a beat. Off: steps per second (Hz).</small></label>`,
  read: (f) =>
    clampSettings({
      midiChannel: Number(el(f, "midiChannel").value),
      clockSource: el(f, "clockSource").value === "midi" ? "midi" : "internal",
      midiOut: el(f, "midiOut").checked,
      midiOutPort: el(f, "midiOutPort").value,
      showValues: el(f, "showValues").checked,
      tempoBpm: el(f, "tempoBpm").checked,
    }),
  show: (f, s) => {
    el(f, "midiChannel").value = String(s.midiChannel);
    el(f, "clockSource").value = s.clockSource;
    el(f, "midiOut").checked = s.midiOut;
    el(f, "showValues").checked = s.showValues;
    el(f, "tempoBpm").checked = s.tempoBpm;
    const port = el(f, "midiOutPort");
    const names = s.midiOutPort && !outputNames.includes(s.midiOutPort) ? [...outputNames, s.midiOutPort] : outputNames;
    port.replaceChildren(
      new Option("All outputs", ""),
      ...names.map((n) => new Option(outputNames.includes(n) ? n : `${n} (not connected)`, n)),
    );
    port.value = s.midiOutPort;
  },
};
