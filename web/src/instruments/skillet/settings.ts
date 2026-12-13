// Skillet's global settings: the setup pages (crates/skillet `SETTINGS` order) with the
// manual's defaults (SPEC §2.5, S3.10), the engine encoding, ranges and the
// settings-sheet fields. `showValues` is the page's own: the engine does not see it.

import type { EngineSettings } from "../../kit/instrument";
import type { SettingsForm } from "../../kit/ui/settings";

export interface Settings {
  /** 0 = every channel (omni), else 1–16. */
  midiChannel: number;
  followMidiClock: boolean;
  followMidiStartStop: boolean;
  /** TEMPO jack: 0 CV, 1 single clock advance, 2 analog clock, 3 step address. */
  tempoJackMode: number;
  clockInPpqn: number;
  /** TEMPO jack range 0..+5 V instead of ±5 V. */
  tempoJackUnipolar: boolean;
  delayPatternChange: boolean;
  loadSavedTiming: boolean;
  /** 0 manual, 1 auto save, 2 write protect. */
  saveMode: number;
  /** ASSIGN output: 0..15 in ASSIGN_SOURCES order. */
  assignSource: number;
  clockOutPpqn: number;
  clockOutSwing: boolean;
  accentOutCvOnly: boolean;
  /** Values under the knobs (else only in the bubble on hover, focus and drag). */
  showValues: boolean;
  /** MIDI out of KB/GATE as notes (S5.6, the page's own): off by default. */
  midiOut: boolean;
  /** Output name to send to; "" = every output. */
  midiOutPort: string;
}

/** The setup page 1 list [SM p.59]. */
export const ASSIGN_SOURCES = [
  "Accent",
  "Sequencer clock",
  "Sequencer clock / 2",
  "Sequencer clock / 4",
  "Step ramp",
  "Step saw",
  "Step triangle",
  "Step random",
  "Step 1 trigger",
  "MIDI velocity",
  "MIDI channel pressure",
  "MIDI pitch bend",
  "MIDI CC 1",
  "MIDI CC 2",
  "MIDI CC 4",
  "MIDI CC 7",
] as const;

/** The PPQN pages' values [SM p.59–60]. */
export const PPQN = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 24, 48] as const;

const TEMPO_MODES = ["CV", "Single clock advance", "Analog clock", "Step address"];
const SAVE_MODES = ["Manual", "Auto save", "Write protect"];

export const DEFAULT_SETTINGS: Settings = {
  midiChannel: 1,
  followMidiClock: true,
  followMidiStartStop: true,
  tempoJackMode: 1,
  clockInPpqn: 4,
  tempoJackUnipolar: false,
  delayPatternChange: true,
  loadSavedTiming: true,
  saveMode: 0,
  assignSource: 1,
  clockOutPpqn: 4,
  clockOutSwing: true,
  accentOutCvOnly: false,
  showValues: false,
  midiOut: false,
  midiOutPort: "",
};

const finite = (x: unknown, d: number) => (typeof x === "number" && Number.isFinite(x) ? x : d);
const int = (x: unknown, lo: number, hi: number, d: number) => Math.min(hi, Math.max(lo, Math.round(finite(x, d))));
/** The nearest listed PPQN. */
const ppqn = (x: unknown) => {
  const v = finite(x, 4);
  return PPQN.reduce((b, q) => (Math.abs(q - v) < Math.abs(b - v) ? q : b), PPQN[0] as number);
};
const flag = (x: unknown, d: boolean) => (typeof x === "boolean" ? x : d);

export function clampSettings(s: Settings): Settings {
  const d = DEFAULT_SETTINGS;
  return {
    midiChannel: int(s.midiChannel, 0, 16, d.midiChannel),
    followMidiClock: flag(s.followMidiClock, d.followMidiClock),
    followMidiStartStop: flag(s.followMidiStartStop, d.followMidiStartStop),
    tempoJackMode: int(s.tempoJackMode, 0, 3, d.tempoJackMode),
    clockInPpqn: ppqn(s.clockInPpqn),
    tempoJackUnipolar: flag(s.tempoJackUnipolar, d.tempoJackUnipolar),
    delayPatternChange: flag(s.delayPatternChange, d.delayPatternChange),
    loadSavedTiming: flag(s.loadSavedTiming, d.loadSavedTiming),
    saveMode: int(s.saveMode, 0, 2, d.saveMode),
    assignSource: int(s.assignSource, 0, 15, d.assignSource),
    clockOutPpqn: ppqn(s.clockOutPpqn),
    clockOutSwing: flag(s.clockOutSwing, d.clockOutSwing),
    accentOutCvOnly: flag(s.accentOutCvOnly, d.accentOutCvOnly),
    showValues: flag(s.showValues, d.showValues),
    midiOut: flag(s.midiOut, d.midiOut),
    midiOutPort: typeof s.midiOutPort === "string" ? s.midiOutPort.slice(0, 200) : "",
  };
}

// MIDI output names for the port list, set by the page once MIDI has started.
let outputNames: string[] = [];
export function setMidiOutputs(names: string[]): void {
  outputNames = names;
}

const b = (x: boolean) => (x ? 1 : 0);

export const ENGINE_SETTINGS: EngineSettings<Settings> = {
  defaults: DEFAULT_SETTINGS,
  encode: (s) => [
    s.midiChannel,
    b(s.followMidiClock),
    b(s.followMidiStartStop),
    s.tempoJackMode,
    s.clockInPpqn,
    b(s.tempoJackUnipolar),
    b(s.delayPatternChange),
    b(s.loadSavedTiming),
    s.saveMode,
    s.assignSource,
    s.clockOutPpqn,
    b(s.clockOutSwing),
    b(s.accentOutCvOnly),
  ],
  decode: (v) =>
    clampSettings({
      midiChannel: v[0],
      followMidiClock: v[1] === 1,
      followMidiStartStop: v[2] === 1,
      tempoJackMode: v[3],
      clockInPpqn: v[4],
      tempoJackUnipolar: v[5] === 1,
      delayPatternChange: v[6] === 1,
      loadSavedTiming: v[7] === 1,
      saveMode: v[8],
      assignSource: v[9],
      clockOutPpqn: v[10],
      clockOutSwing: v[11] === 1,
      accentOutCvOnly: v[12] === 1,
      showValues: DEFAULT_SETTINGS.showValues,
      midiOut: DEFAULT_SETTINGS.midiOut,
      midiOutPort: DEFAULT_SETTINGS.midiOutPort,
    }),
  clamp: clampSettings,
};

const opts = (labels: readonly (string | number)[], values?: readonly number[]) =>
  labels.map((l, i) => `<option value="${values ? values[i] : i}">${l}</option>`).join("");
const chOpts = opts(["Omni (all channels)", ...Array.from({ length: 16 }, (_, i) => i + 1)]);
const ppqnOpts = opts(PPQN, PPQN);

type El = HTMLInputElement & HTMLSelectElement;
const el = (f: HTMLFormElement, n: string) => f.elements.namedItem(n) as El;

const SELECTS = ["midiChannel", "tempoJackMode", "clockInPpqn", "saveMode", "assignSource", "clockOutPpqn"] as const;
const CHECKS = [
  "followMidiClock",
  "followMidiStartStop",
  "tempoJackUnipolar",
  "delayPatternChange",
  "loadSavedTiming",
  "clockOutSwing",
  "accentOutCvOnly",
  "showValues",
  "midiOut",
] as const;

export const SETTINGS_FORM: SettingsForm<Settings> = {
  html: `
        <label>ASSIGN output <select name="assignSource">${opts(ASSIGN_SOURCES)}</select>
          <small>What the ASSIGN jack puts out.</small></label>
        <label>MIDI channel <select name="midiChannel">${chOpts}</select>
          <small>Notes play while stopped, transpose while running, enter steps while editing.</small></label>
        <label>TEMPO jack <select name="tempoJackMode">${opts(TEMPO_MODES)}</select>
          <small>CV: tempo; single clock advance: a step per pulse; analog clock: pulses at the PPQN below; step address: a voltage picks the step.</small></label>
        <label>Clock in PPQN <select name="clockInPpqn">${ppqnOpts}</select>
          <small>Pulses per quarter note at the TEMPO jack (analog clock).</small></label>
        <label>Clock out PPQN <select name="clockOutPpqn">${ppqnOpts}</select>
          <small>Pulses per quarter note of the ASSIGN clock.</small></label>
        <label>Save mode <select name="saveMode">${opts(SAVE_MODES)}</select>
          <small>Auto save keeps edits when the pattern changes; write protect never saves.</small></label>
        <label><input type="checkbox" name="followMidiClock" /> Follow MIDI clock</label>
        <label><input type="checkbox" name="followMidiStartStop" /> Follow MIDI start and stop</label>
        <label><input type="checkbox" name="clockOutSwing" /> Clock output swing
          <small>The ASSIGN clock follows the pattern's swing.</small></label>
        <label><input type="checkbox" name="accentOutCvOnly" /> Accent out CV only
          <small>With ASSIGN on Accent, the voice's own accent is off.</small></label>
        <label><input type="checkbox" name="tempoJackUnipolar" /> TEMPO jack 0 to +5 V
          <small>Off: −5 to +5 V.</small></label>
        <label><input type="checkbox" name="delayPatternChange" /> Delay pattern change
          <small>A new pattern starts when the current one has played through.</small></label>
        <label><input type="checkbox" name="loadSavedTiming" /> Load saved timing
          <small>A new pattern brings its clock division and swing.</small></label>
        <label><input type="checkbox" name="showValues" /> Values under the knobs
          <small>Off: a knob's value shows in a bubble while you point at or turn it.</small></label>
        <label><input type="checkbox" name="midiOut" /> MIDI out
          <small>Not on the original. While the sequencer runs, each note goes to the MIDI outputs on the MIDI channel (1 when Omni): its pitch, velocity 127 accented and 95 otherwise; the gate's end ends it.</small></label>
        <label>MIDI out port <select name="midiOutPort"></select>
          <small>The list fills once audio (and MIDI) has started.</small></label>`,
  read: (f) => {
    const s = { ...DEFAULT_SETTINGS } as Record<string, unknown>;
    for (const n of SELECTS) s[n] = Number(el(f, n).value);
    for (const n of CHECKS) s[n] = el(f, n).checked;
    s.midiOutPort = el(f, "midiOutPort").value;
    return clampSettings(s as unknown as Settings);
  },
  show: (f, s) => {
    for (const n of SELECTS) el(f, n).value = String(s[n]);
    for (const n of CHECKS) el(f, n).checked = s[n];
    const port = el(f, "midiOutPort");
    const names = s.midiOutPort && !outputNames.includes(s.midiOutPort) ? [...outputNames, s.midiOutPort] : outputNames;
    port.replaceChildren(
      new Option("All outputs", ""),
      ...names.map((n) => new Option(outputNames.includes(n) ? n : `${n} (not connected)`, n)),
    );
    port.value = s.midiOutPort;
  },
};
