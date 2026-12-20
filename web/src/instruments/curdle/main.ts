// Curdle page (CU1.4): the panel, the dish (every swarm drawn live from the engine's
// indicators), audio start and status, programs, settings, the keyboard strip, computer
// keys and MIDI in. Built from the kit like Fivefold's page.

import { CURDLE } from "./instrument"; // registers the instrument: first
import { AudioRuntime, type RuntimeState } from "../../kit/audio/runtime";
import { ensureIsolation } from "../../kit/app/coi";
import { ComputerKeyboard, KeyboardStrip, linkKeyboards } from "../../kit/input/keyboard";
import { loadKeyMap } from "../../kit/input/keymap";
import { MidiInput } from "../../kit/input/midi";
import { NoteRouter } from "../../kit/input/notes";
import { Panel } from "../../kit/ui/panel";
import { ProgramStore } from "../../kit/programs/store";
import { ProgramsView } from "../../kit/ui/programs";
import { seedValue } from "../../kit/ui/seed";
import { KeyMapEditor, keyHelp } from "../../kit/ui/keymap";
import { loadSettings, SettingsSheet } from "../../kit/ui/settings";
import { SETTINGS_FORM, type Settings } from "./settings";
import { Dish } from "./dish";
// Last, so the page layout (and its small-screen rules) wins over component CSS.
import "./app.css";

ensureIsolation();

const app = document.querySelector<HTMLElement>("#app");
if (!app) throw new Error("#app missing");

const heading = document.createElement("h1");
heading.textContent = CURDLE.name;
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

const dish = new Dish();
const runtime: AudioRuntime<Settings> = new AudioRuntime<Settings>({
  sampleRate: forced,
  seed: (): bigint => seedValue(runtime.settings.seed),
  onMeter: (m) => {
    cpu.textContent = `CPU: ${(m.load * 100).toFixed(1)} % (worst quantum ${(m.peak * 100).toFixed(0)} %)`;
    cpu.dataset.load = String(m.load);
  },
  onFallback: () => {
    settingsSheet.refresh();
    dish.voices = runtime.settings.voices;
    qualityNote.textContent = `Voices lowered to ${runtime.settings.voices} to keep up with this device.`;
    qualityNote.hidden = false;
  },
  onState: (s, detail) => {
    const ctx = runtime.ctx;
    const extra = ctx && s === "running" ? ` · ${ctx.sampleRate / 1000} kHz · ${runtime.synth?.mode ?? ""}` : "";
    audioStatus.textContent = `Audio: ${labels[s]}${extra}${detail ? ` (${detail})` : ""}`;
    audioStatus.dataset.state = s;
  },
  onIndicators: (v) => dish.update(v),
});
const router = new NoteRouter();
const keyboard = new ComputerKeyboard(router);
keyboard.setMap(loadKeyMap());
keyboard.attach();
const midi = new MidiInput(router);

runtime.settings = loadSettings<Settings>();
midi.channel = runtime.settings.midiChannel;
dish.voices = runtime.settings.voices;
const settingsSheet = new SettingsSheet(
  () => runtime.settings,
  (s) => {
    midi.channel = s.midiChannel;
    dish.voices = s.voices;
    void runtime.setSettings(s);
    panel.showValues(s.showValues);
    panel.refresh();
  },
  SETTINGS_FORM,
);
const qualityNote = document.createElement("p");
qualityNote.id = "quality-note";
qualityNote.setAttribute("role", "status");
qualityNote.hidden = true;
const cpu = document.createElement("p");
cpu.id = "cpu-meter";
cpu.textContent = "CPU: –";
const midiStatus = document.createElement("p");
midiStatus.id = "midi-status";
midiStatus.textContent = "MIDI: not started";

let programs: ProgramsView | undefined;
const panel: Panel = new Panel({
  onChange: (id, v) => {
    router.control(id, v);
    programs?.changed();
  },
  values: runtime.settings.showValues,
});

programs = new ProgramsView(new ProgramStore(), panel, (params) => {
  const s = runtime.synth;
  if (!s) return; // the panel holds the values; they are sent when audio starts
  const values = new Float32Array(s.patchCount);
  s.params.slice(0, s.patchCount).forEach((id, i) => (values[i] = Number(params[id])));
  void s.loadPatch(values);
});

start.addEventListener("click", async () => {
  await runtime.start();
  router.attach(runtime.synth);
  for (const [id, v] of panel.values()) runtime.synth?.set(id, v);
  const m = await midi.start();
  midiStatus.textContent = !m.supported
    ? "MIDI: not supported in this browser (use the computer or on-screen keyboard)"
    : m.error
      ? `MIDI: not available (${m.error})`
      : `MIDI: ${m.inputs.length ? m.inputs.join(", ") : "no inputs connected"}`;
});

const help = document.createElement("p");
help.className = "help";
const helpText = (m: Parameters<typeof keyHelp>[0]) =>
  `${keyHelp(m)} Hold a note and turn COUPLE past the middle third: the cloud curdles into a tone. ` +
  "CLUSTERS lifts it to a harmonic, HEAT melts it, BOND tunes held chords to pure ratios, the MOD wheel adds coupling.";
help.textContent = helpText(keyboard.map);
const listen = document.createElement("p");
listen.className = "help";
listen.innerHTML = `Hear every factory program on the <a href="listen/">listening page</a>; read the <a href="../manual/?m=curdle">manual</a>.`;
const keyMapEditor = new KeyMapEditor(keyboard.map, (m) => {
  keyboard.setMap(m);
  help.textContent = helpText(m);
});
settingsSheet.addSection(keyMapEditor.root);
settingsSheet.dialog.addEventListener("close", () => keyMapEditor.stop());
const strip = new KeyboardStrip(router);
linkKeyboards(keyboard, strip);

const topbar = document.createElement("header");
topbar.className = "topbar";
topbar.append(heading, start, settingsSheet.button, audioStatus);
const statusbar = document.createElement("div");
statusbar.className = "statusbar";
statusbar.append(statusLine, cpu, midiStatus, qualityNote);
app.append(topbar, statusbar, settingsSheet.dialog, programs.root, dish.root, panel.nav, panel.root, strip.root, help, listen);

declare global {
  interface Window {
    curdleRuntime: AudioRuntime<Settings>;
    curdleInput: { router: NoteRouter; keyboard: ComputerKeyboard; midi: MidiInput };
    curdlePanel: Panel;
    curdleDish: Dish;
  }
}
window.curdleRuntime = runtime;
window.curdleInput = { router, keyboard, midi };
window.curdlePanel = panel;
window.curdleDish = dish;

export {};
