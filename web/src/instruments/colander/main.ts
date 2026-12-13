// Colander page (C5.1): the panel drawn at the original's places with the sequencers'
// step lights, the kit's light rows on QUANTIZE, SEQ OCT and EG, the PLAY switch following
// the engine (MIDI start/stop, the PLAY jack); audio start and status, the patch bay,
// programs and settings. Computer keys and MIDI notes play both oscillators while stopped
// and transpose the sequence while playing (D-119). Built from the kit like Kettle's page.

import { COLANDER, INDICATOR } from "./instrument"; // registers the instrument: first
import { AudioRuntime, type RuntimeState } from "../../kit/audio/runtime";
import { ensureIsolation } from "../../kit/app/coi";
import { ComputerKeyboard } from "../../kit/input/keyboard";
import { loadKeyMap } from "../../kit/input/keymap";
import { MidiInput } from "../../kit/input/midi";
import { NoteRouter } from "../../kit/input/notes";
import { Panel } from "../../kit/ui/panel";
import { ProgramStore } from "../../kit/programs/store";
import { ProgramsView } from "../../kit/ui/programs";
import { seedValue } from "../../kit/ui/seed";
import { PatchBayView } from "../../kit/ui/patchbay";
import { KeyMapEditor, keyHelp } from "../../kit/ui/keymap";
import { loadSettings, SettingsSheet } from "../../kit/ui/settings";
import { SETTINGS_FORM, type Settings } from "./settings";
import { seqLights } from "./lights";
// Last, so the page layout (and its small-screen rules) wins over component CSS.
import "./app.css";

ensureIsolation();

const app = document.querySelector<HTMLElement>("#app");
if (!app) throw new Error("#app missing");

const heading = document.createElement("h1");
heading.textContent = COLANDER.name;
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

const lights = [seqLights(1), seqLights(2)];
const stepReadout = document.createElement("p");
stepReadout.id = "current-step";
stepReadout.className = "visually-hidden";
function showSteps(s1: number, s2: number): void {
  lights[0].show(s1);
  lights[1].show(s2);
  stepReadout.textContent = `Sequencer 1 step ${s1 + 1}, sequencer 2 step ${s2 + 1}`;
  stepReadout.dataset.steps = `${s1},${s2}`;
}

const runtime: AudioRuntime<Settings> = new AudioRuntime<Settings>({
  sampleRate: forced,
  // The stored seed (W0.6), read when audio starts.
  seed: (): bigint => seedValue(runtime.settings.seed),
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
    showSteps(v[INDICATOR.seq1Step], v[INDICATOR.seq2Step]);
    // MIDI start/stop and the PLAY jack move the transport: show it on the PLAY switch.
    const playing = v[INDICATOR.playing] === 1;
    if (panel.get("play") !== playing) panel.set("play", playing);
  },
});
const router = new NoteRouter();
const keyboard = new ComputerKeyboard(router);
keyboard.setMap(loadKeyMap());
keyboard.attach();
const midi = new MidiInput(router);
// The MIDI IN socket's light shows MIDI data on any channel, for a moment (C4.2a, D-125).
let midiLightOff = 0;
midi.onActivity = () => {
  bay.light("in_midi", true);
  window.clearTimeout(midiLightOff);
  midiLightOff = window.setTimeout(() => bay.light("in_midi", false), 60);
};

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
panel.root.querySelector<HTMLElement>('[data-control="seq1_step1"]')?.before(lights[0].root);
panel.root.querySelector<HTMLElement>('[data-control="seq2_step1"]')?.before(lights[1].root);
showSteps(0, 0);

// The patch bay: cables go to the engine as they change and are part of programs.
const bay = new PatchBayView(
  COLANDER.jacks ?? [],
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
    ? "MIDI: not supported in this browser (use the computer keys)"
    : m.error
      ? `MIDI: not available (${m.error})`
      : `MIDI: ${m.inputs.length ? m.inputs.join(", ") : "no inputs connected"}`;
});

const help = document.createElement("p");
help.className = "help";
const helpText = (m: Parameters<typeof keyHelp>[0]) =>
  `${keyHelp(m)} Keys and MIDI notes play both oscillators while stopped and transpose the sequence while playing. ` +
  "Hold QUANTIZE or SEQ OCT (or Shift+Enter on it) for its second function.";
help.textContent = helpText(keyboard.map);
const listen = document.createElement("p");
listen.className = "help";
listen.innerHTML = `Hear every factory program on the <a href="listen/">listening page</a>.`;
const keyMapEditor = new KeyMapEditor(keyboard.map, (m) => {
  keyboard.setMap(m);
  help.textContent = helpText(m);
});
settingsSheet.addSection(keyMapEditor.root);
settingsSheet.dialog.addEventListener("close", () => keyMapEditor.stop());

const topbar = document.createElement("header");
topbar.className = "topbar";
topbar.append(heading, start, programs.root, settingsSheet.button, audioStatus);
const module = document.createElement("div");
module.className = "module";
module.append(panel.root, bay.root);
const statusbar = document.createElement("div");
statusbar.className = "statusbar";
statusbar.append(statusLine, cpu, midiStatus, stepReadout, help, listen);
app.append(topbar, statusbar, settingsSheet.dialog, panel.nav, module);

declare global {
  interface Window {
    colanderRuntime: AudioRuntime<Settings>;
    colanderInput: { router: NoteRouter; keyboard: ComputerKeyboard; midi: MidiInput };
    colanderPanel: Panel;
    colanderBay: PatchBayView;
  }
}
window.colanderRuntime = runtime;
window.colanderInput = { router, keyboard, midi };
window.colanderPanel = panel;
window.colanderBay = bay;

export {};
