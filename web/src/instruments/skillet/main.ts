// Skillet page (S5.1): the panel with momentary buttons and the engine's lights (step,
// OCTAVE / LOCATION, tempo, MIDI), audio start and status, the patch bay, programs and the
// setup pages. Pattern memory (S5.2, D-113): the 64 locations are kept in localStorage,
// stored after each save and sent to the engine at Start audio; Settings exports and
// imports them as a file. A program carries the active pattern (its `pattern` block). Computer keys are the panel's 13 keys and its arrows (D-107): they press
// the buttons, so they record and edit steps as the panel does; MIDI notes play as notes.

import { INDICATOR, KEY_BUTTONS, SKILLET } from "./instrument"; // registers the instrument: first
import { AudioRuntime, type RuntimeState } from "../../kit/audio/runtime";
import { ensureIsolation } from "../../kit/app/coi";
import { loadKeyMap, type KeyMap } from "../../kit/input/keymap";
import { MidiInput } from "../../kit/input/midi";
import { MidiOutput } from "../../kit/input/midiout";
import { NoteRouter } from "../../kit/input/notes";
import { LATCH_HELP, Panel } from "../../kit/ui/panel";
import { ProgramStore } from "../../kit/programs/store";
import { defaultData, PatchError, type Data } from "../../kit/programs/patch";
import { memoryBlocks, memoryText, MemoryStore, parseMemory } from "../../kit/programs/memory";
import { ProgramsView } from "../../kit/ui/programs";
import { PatchBayView } from "../../kit/ui/patchbay";
import { KeyMapEditor } from "../../kit/ui/keymap";
import { ExtendedToggle, loadExtended } from "../../kit/ui/extended";
import { StepGrid } from "./stepgrid";
import { loadSettings, SettingsSheet } from "../../kit/ui/settings";
import { SETTINGS_FORM, setMidiOutputs, type Settings } from "./settings";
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

// MIDI out of KB/GATE (S5.6, D-136): a note per new note the engine counts, while the
// sequencer runs; the gate's fall or the stop ends it.
const midiOut = new MidiOutput();
let wasRunning = false;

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
    if (s !== "running" && s !== "starting") midiOut.silence(); // no hanging notes outside
  },
  onIndicators: (v) => {
    const running = v[INDICATOR.running] === 1;
    midiOut.hit(v[INDICATOR.notes], v[INDICATOR.noteV], v[INDICATOR.velocity], running);
    if (v[INDICATOR.gate] !== 1 || (!running && wasRunning)) midiOut.silence();
    wasRunning = running;
    lights.location.show(v[INDICATOR.location]);
    lights.steps.show(v[INDICATOR.steps]);
    lights.tempo.show(v[INDICATOR.tempo]);
    lights.midi.show(v[INDICATOR.midi] === 1 ? 1 : 0); // red
    const step = v[INDICATOR.step];
    stepReadout.textContent = step >= 0 ? `Step ${step + 1}` : "Stopped";
    stepReadout.dataset.step = String(step);
    grid.current(step);
    // The knobs' editing functions (S3.8): their legends follow the engine.
    panel.setFlag("editing", v[INDICATOR.editing] === 1);
    // A save in the engine (S5.2): keep the banks.
    const saves = v[INDICATOR.memory];
    if (saves !== lastSaves) {
      lastSaves = saves;
      if (saves > 0) void storeMemory();
    }
  },
});

// MIDI notes and messages go to the engine as notes (the engine's own MIDI handling).
const router = new NoteRouter();
const midi = new MidiInput(router);

function applyMidiOut(s: Settings): void {
  midiOut.enabled = s.midiOut;
  midiOut.channel = s.midiChannel || 1;
  if (midiOut.port !== s.midiOutPort) midiOut.silence(); // end the note where it was sent
  midiOut.port = s.midiOutPort;
}
window.addEventListener("pagehide", () => midiOut.silence());

runtime.settings = loadSettings<Settings>();
midi.channel = runtime.settings.midiChannel;
applyMidiOut(runtime.settings);
const settingsSheet = new SettingsSheet(
  () => runtime.settings,
  (s) => {
    midi.channel = s.midiChannel;
    applyMidiOut(s);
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

// Pattern memory and the active pattern (S5.2).
const memory = new MemoryStore();
let lastSaves = 0;
const PATTERN_K = (SKILLET.data ?? []).findIndex((b) => b.id === "pattern");
/** The active pattern as last read from the engine (or loaded with a program). */
let active: Data = defaultData();
const memoryStatus = document.createElement("p");
memoryStatus.id = "memory-status";
memoryStatus.setAttribute("role", "status");

async function storeMemory(): Promise<void> {
  const s = runtime.synth;
  if (!s) return;
  const data: Data = {};
  for (const { block, k } of memoryBlocks()) data[block.id] = await s.getData(k);
  memory.save(data);
}

async function sendMemory(data: Data): Promise<void> {
  const s = runtime.synth;
  if (!s) return;
  for (const { block, k } of memoryBlocks()) await s.setData(k, data[block.id]);
}

// The step view (S5.3, Extended): the active pattern as a grid; an edit goes to the
// engine at once and marks the program changed.
const grid = new StepGrid((block) => {
  active = { ...active, pattern: block };
  programs?.changed();
  if (PATTERN_K >= 0) void runtime.synth?.setData(PATTERN_K, block);
});
const showGrid = () => grid.show(active.pattern ?? defaultData(SKILLET).pattern ?? []);
showGrid();
grid.root.hidden = !loadExtended();

/** Follows edits of the active pattern, so programs see it changed and save it. An answer
 * read before the page changed the pattern itself (a grid edit, a program load) is older
 * than that change and is dropped: taking it would undo the change (CI, WebKit). */
async function pollPattern(): Promise<void> {
  const s = runtime.synth;
  if (!s || PATTERN_K < 0) return;
  const before = active.pattern;
  const now = await s.getData(PATTERN_K);
  const was = active.pattern;
  if (was !== before) return;
  if (!was || now.length !== was.length || now.some((x, i) => Math.abs(x - was[i]) > 1e-4)) {
    active = { ...active, pattern: now.map((x) => Math.round(x * 1e4) / 1e4) };
    programs?.changed();
    showGrid();
  }
}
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
  (params, cables, data) => {
    active = data;
    showGrid();
    const s = runtime.synth;
    if (!s) return;
    const values = new Float32Array(s.patchCount);
    s.params.slice(0, s.patchCount).forEach((id, i) => (values[i] = Number(params[id])));
    void s.loadPatch(values);
    s.setCables(cables);
    if (PATTERN_K >= 0 && data.pattern) void s.setData(PATTERN_K, data.pattern);
  },
  bay,
  {
    dropdown: true,
    data: {
      get: () => active,
      set: (d) => {
        active = d;
        showGrid();
      },
    },
  },
);

start.addEventListener("click", async () => {
  await runtime.start();
  router.attach(runtime.synth);
  for (const [id, v] of panel.values()) runtime.synth?.set(id, v);
  runtime.synth?.setCables(bay.get());
  const kept = memory.load();
  if (kept) await sendMemory(kept);
  if (PATTERN_K >= 0 && active.pattern) await runtime.synth?.setData(PATTERN_K, active.pattern);
  window.setInterval(() => void pollPattern(), 500);
  const m = await midi.start();
  setMidiOutputs(await midiOut.start());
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
  `${m.labels[m.octaveUp] ?? m.octaveUp.replace(/^Key/, "")} the KB / STEP arrows and Shift is SHIFT. ${LATCH_HELP}`;
help.textContent = helpText(loadKeyMap());
const keyMapEditor = new KeyMapEditor(loadKeyMap(), (m) => {
  keys.setMap(m);
  help.textContent = helpText(m);
});
settingsSheet.addSection(keyMapEditor.root);
settingsSheet.addSection(
  new ExtendedToggle(
    loadExtended(),
    (on) => {
      grid.root.hidden = !on;
    },
    localStorage,
    "Additions that are not on the original instrument: the step view, a grid of the active pattern's 32 steps.",
  ).root,
);

// Pattern memory as a file (S5.2): the 64 locations, export and import.
const memorySection = document.createElement("section");
memorySection.className = "memory-section";
const memoryHeading = document.createElement("h3");
memoryHeading.textContent = "Pattern memory";
const exportMemory = document.createElement("button");
exportMemory.type = "button";
exportMemory.textContent = "Export memory";
exportMemory.addEventListener("click", async () => {
  if (runtime.synth) await storeMemory();
  const data = memory.load() ?? parseMemory(memoryText({}));
  const url = URL.createObjectURL(new Blob([memoryText(data)], { type: "application/json" }));
  const a = document.createElement("a");
  a.href = url;
  a.download = `${SKILLET.id}-memory.json`;
  document.body.append(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
});
const importLabel = document.createElement("label");
importLabel.textContent = "Import memory ";
const importMemory = document.createElement("input");
importMemory.type = "file";
importMemory.id = "memory-import";
importMemory.accept = ".json,application/json";
importLabel.append(importMemory);
importMemory.addEventListener("change", async () => {
  const f = importMemory.files?.[0];
  importMemory.value = "";
  if (!f) return;
  try {
    const data = parseMemory(await f.text());
    memory.save(data);
    await sendMemory(data);
    memoryStatus.textContent = `Imported ${f.name}: 64 locations.`;
  } catch (e) {
    memoryStatus.textContent = `Refused ${f.name}: ${e instanceof PatchError ? e.message : String(e)}`;
  }
});
memorySection.append(memoryHeading, exportMemory, importLabel, memoryStatus);
settingsSheet.addSection(memorySection);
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
app.append(topbar, statusbar, settingsSheet.dialog, panel.nav, module, grid.root);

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
