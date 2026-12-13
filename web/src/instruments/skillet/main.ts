// Skillet page (S5.1): the panel with momentary buttons and the engine's lights (step,
// OCTAVE / LOCATION, tempo, MIDI), audio start and status, the patch bay, programs and the
// setup pages. Computer keys are the panel's 13 keys and its arrows (D-107): they press
// the buttons, so they record and edit steps as the panel does; MIDI notes play as notes.

import { INDICATOR, KEY_BUTTONS, SKILLET } from "./instrument"; // registers the instrument: first
import { AudioRuntime, type RuntimeState } from "../../kit/audio/runtime";
import { ensureIsolation } from "../../kit/app/coi";
import { loadKeyMap, type KeyMap } from "../../kit/input/keymap";
import { MidiInput } from "../../kit/input/midi";
import { NoteRouter } from "../../kit/input/notes";
import { Panel } from "../../kit/ui/panel";
import { ProgramStore } from "../../kit/programs/store";
import { ProgramsView } from "../../kit/ui/programs";
import { PatchBayView } from "../../kit/ui/patchbay";
import { KeyMapEditor } from "../../kit/ui/keymap";
import { loadSettings, SettingsSheet } from "../../kit/ui/settings";
import { SETTINGS_FORM, type Settings } from "./settings";
import { skilletLights } from "./lights";
// Last, so the page layout (and its small-screen rules) wins over component CSS.
import "./app.css";

ensureIsolation();

const app = document.querySelector<HTMLElement>("#app");
if (!app) throw new Error("#app missing");

const heading = document.createElement("h1");
heading.textContent = SKILLET.name;
const statusLine = document.createElement("p");
statusLine.textContent = globalThis.crossOriginIsolated
  ? "Cross-origin isolated: shared-memory audio path available."
  : "Not cross-origin isolated: message-port audio path will be used.";

const start = document.createElement("button");
start.type = "button";
start.textContent = "Start audio";
start.className = "start-audio";
const audioStatus = document.createElement("p");
audioStatus.id = "audio-status";
audioStatus.textContent = "Audio: off";

const forced = Number(new URLSearchParams(location.search).get("rate")) || undefined;
const labels: Record<RuntimeState, string> = {
  idle: "off",
  starting: "starting…",
  running: "running",
  suspended: "suspended (tap to resume)",
  interrupted: "interrupted (tap to resume)",
  closed: "stopped",
  error: "error",
};

const lights = skilletLights();
const stepReadout = document.createElement("p");
stepReadout.id = "current-step";
stepReadout.className = "visually-hidden";
stepReadout.setAttribute("aria-live", "off");

const runtime = new AudioRuntime<Settings>({
  sampleRate: forced,
  onMeter: (m) => {
    cpu.textContent = `CPU: ${(m.load * 100).toFixed(1)} % (worst quantum ${(m.peak * 100).toFixed(0)} %)`;
    cpu.dataset.load = String(m.load);
  },
  onState: (s, detail) => {
    const ctx = runtime.ctx;
    const extra = ctx && s === "running" ? ` · ${ctx.sampleRate / 1000} kHz · ${runtime.synth?.mode ?? ""}` : "";
    audioStatus.textContent = `Audio: ${labels[s]}${extra}${detail ? ` (${detail})` : ""}`;
    audioStatus.dataset.state = s;
  },
  onIndicators: (v) => {
    lights.location.show(v[INDICATOR.location]);
    lights.steps.show(v[INDICATOR.steps]);
    lights.tempo.show(v[INDICATOR.tempo]);
    lights.midi.show(v[INDICATOR.midi] === 1 ? 1 : 0); // red
    const step = v[INDICATOR.step];
    stepReadout.textContent = step >= 0 ? `Step ${step + 1}` : "Stopped";
    stepReadout.dataset.step = String(step);
    // The knobs' editing functions (S3.8): their legends follow the engine.
    panel.setFlag("editing", v[INDICATOR.editing] === 1);
  },
});

// MIDI notes and messages go to the engine as notes (the engine's own MIDI handling).
const router = new NoteRouter();
const midi = new MidiInput(router);

runtime.settings = loadSettings<Settings>();
midi.channel = runtime.settings.midiChannel;
const settingsSheet = new SettingsSheet(
  () => runtime.settings,
  (s) => {
    midi.channel = s.midiChannel;
    void runtime.setSettings(s);
    panel.showValues(s.showValues);
    panel.refresh();
  },
  SETTINGS_FORM,
);
const cpu = document.createElement("p");
cpu.id = "cpu-meter";
cpu.textContent = "CPU: –";
const midiStatus = document.createElement("p");
midiStatus.id = "midi-status";
midiStatus.textContent = "MIDI: not started";

let programs: ProgramsView | undefined;
const panel = new Panel({
  onChange: (id, v) => {
    router.control(id, v);
    programs?.changed();
  },
  onAction: (id) => runtime.synth?.action(id),
  look: "scale",
  values: runtime.settings.showValues,
});

// The lights sit with the step buttons, at their places on the panel drawn to scale
// (D-077); the MIDI light is in the status bar.
panel.root.querySelector<HTMLElement>('[data-control="step_1"]')?.before(lights.location.root, lights.steps.root, lights.tempo.root);

/** Computer keys as the panel's keys: the key map's first 13 notes are the 13 keys, its
 * octave keys the arrows (KB left, STEP right), Shift is SHIFT. A key press is the
 * button's press, so it records, edits and plays exactly as the panel does. */
class PanelKeys {
  private map: KeyMap;
  private readonly down = new Map<string, string>();

  constructor(map: KeyMap) {
    this.map = map;
    window.addEventListener("keydown", (e) => this.keyDown(e));
    window.addEventListener("keyup", (e) => this.keyUp(e));
    window.addEventListener("blur", () => this.releaseAll());
  }

  setMap(m: KeyMap): void {
    this.releaseAll();
    this.map = m;
  }

  /** The button a key code presses. */
  button(code: string): string | undefined {
    if (code === "ShiftLeft" || code === "ShiftRight") return "shift";
    if (code === this.map.octaveDown) return "kb";
    if (code === this.map.octaveUp) return "step";
    const i = this.map.notes.indexOf(code);
    return i >= 0 && i < KEY_BUTTONS.length ? KEY_BUTTONS[i] : undefined;
  }

  private typing(e: KeyboardEvent): boolean {
    const t = e.target as HTMLElement | null;
    return !!t && (t.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName));
  }

  private keyDown(e: KeyboardEvent): void {
    if (e.repeat || e.ctrlKey || e.metaKey || e.altKey || this.typing(e)) return;
    const id = this.button(e.code);
    if (!id || this.down.has(e.code)) return;
    // Space and Enter on a focused control are that control's own keys.
    if ((e.code === "Space" || e.code === "Enter") && document.activeElement !== document.body) return;
    this.down.set(e.code, id);
    panel.set(id, 1, true);
    e.preventDefault();
  }

  private keyUp(e: KeyboardEvent): void {
    const id = this.down.get(e.code);
    if (!id) return;
    this.down.delete(e.code);
    panel.set(id, 0, true);
  }

  releaseAll(): void {
    for (const id of this.down.values()) panel.set(id, 0, true);
    this.down.clear();
  }
}
const keys = new PanelKeys(loadKeyMap());

// The patch bay: cables go to the engine as they change and are part of programs.
const bay = new PatchBayView(
  SKILLET.jacks ?? [],
  (cables) => {
    runtime.synth?.setCables(cables);
    programs?.changed();
  },
  { menu: true },
);

programs = new ProgramsView(
  new ProgramStore(),
  panel,
  (params, cables) => {
    const s = runtime.synth;
    if (!s) return;
    const values = new Float32Array(s.patchCount);
    s.params.slice(0, s.patchCount).forEach((id, i) => (values[i] = Number(params[id])));
    void s.loadPatch(values);
    s.setCables(cables);
  },
  bay,
  { dropdown: true },
);

start.addEventListener("click", async () => {
  await runtime.start();
  router.attach(runtime.synth);
  for (const [id, v] of panel.values()) runtime.synth?.set(id, v);
  runtime.synth?.setCables(bay.get());
  const m = await midi.start();
  midiStatus.textContent = !m.supported
    ? "MIDI: not supported in this browser (use the computer keys or the panel)"
    : m.error
      ? `MIDI: not available (${m.error})`
      : `MIDI: ${m.inputs.length ? m.inputs.join(", ") : "no inputs connected"}`;
});

const help = document.createElement("p");
help.className = "help";
const helpText = (m: KeyMap) =>
  `Computer keys are the panel's 13 keys (${m.notes.slice(0, 13).length} keys from ` +
  `${m.labels[m.notes[0]] ?? m.notes[0].replace(/^Key/, "")}), ` +
  `${m.labels[m.octaveDown] ?? m.octaveDown.replace(/^Key/, "")} / ` +
  `${m.labels[m.octaveUp] ?? m.octaveUp.replace(/^Key/, "")} the KB / STEP arrows and Shift is SHIFT.`;
help.textContent = helpText(loadKeyMap());
const keyMapEditor = new KeyMapEditor(loadKeyMap(), (m) => {
  keys.setMap(m);
  help.textContent = helpText(m);
});
settingsSheet.addSection(keyMapEditor.root);
settingsSheet.dialog.addEventListener("close", () => keyMapEditor.stop());

const midiLight = document.createElement("p");
midiLight.className = "midi-light-row";
midiLight.append("MIDI ", lights.midi.root);

const topbar = document.createElement("header");
topbar.className = "topbar";
topbar.append(heading, start, programs.root, settingsSheet.button, audioStatus);
const module = document.createElement("div");
module.className = "module";
module.append(panel.root, bay.root);
const statusbar = document.createElement("div");
statusbar.className = "statusbar";
statusbar.append(statusLine, cpu, midiStatus, midiLight, stepReadout, help);
app.append(topbar, statusbar, settingsSheet.dialog, panel.nav, module);

declare global {
  interface Window {
    skilletRuntime: AudioRuntime<Settings>;
    skilletInput: { router: NoteRouter; midi: MidiInput; keys: PanelKeys };
    skilletPanel: Panel;
    skilletBay: PatchBayView;
  }
}
window.skilletRuntime = runtime;
window.skilletInput = { router, midi, keys };
window.skilletPanel = panel;
window.skilletBay = bay;

export {};
