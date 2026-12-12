// App entry: the panel with step lights, transport, audio start and status, note inputs
// (play mode, K3.3), MIDI clock (K3.2), the patch bay (K4.2). Built from the kit like Fivefold's page.

import { INDICATOR, KETTLE, STEPS } from "./instrument"; // registers the instrument: first
import { AudioRuntime, type RuntimeState } from "../../kit/audio/runtime";
import { ensureIsolation } from "../../kit/app/coi";
import { ComputerKeyboard } from "../../kit/input/keyboard";
import { loadKeyMap } from "../../kit/input/keymap";
import { MidiInput } from "../../kit/input/midi";
import { MidiOutput } from "../../kit/input/midiout";
import { NoteRouter } from "../../kit/input/notes";
import { Panel } from "../../kit/ui/panel";
import { physical } from "../../kit/ui/format";
import { ProgramStore } from "../../kit/programs/store";
import { ProgramsView } from "../../kit/ui/programs";
import { PatchBayView } from "../../kit/ui/patchbay";
import { KeyMapEditor, keyHelp } from "../../kit/ui/keymap";
import { loadSettings, SettingsSheet } from "../../kit/ui/settings";
import { SETTINGS_FORM, setMidiOutputs, type Settings } from "./settings";
import { placeLights } from "./lights";
// Last, so the page layout (and its small-screen rules) wins over component CSS.
import "./app.css";

ensureIsolation();

const app = document.querySelector<HTMLElement>("#app");
if (!app) throw new Error("#app missing");

const heading = document.createElement("h1");
heading.textContent = KETTLE.name;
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

// Step lights (K5.1): one per step above the step knobs, lit at the current step. The
// engine reports the step and the run state as indicators.
const lights: HTMLElement[] = [];
const stepReadout = document.createElement("p");
stepReadout.id = "current-step";
stepReadout.className = "visually-hidden";
function showStep(step: number): void {
  lights.forEach((l, i) => l.classList.toggle("on", i === step));
  stepReadout.textContent = `Step ${step + 1}`;
}

// MIDI out of the hits (K5.4): a note per hit until the next one or a stop.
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
    showStep(v[INDICATOR.step]);
    const running = v[INDICATOR.running] === 1;
    midiOut.hit(v[INDICATOR.hits], v[INDICATOR.pitchV], v[INDICATOR.velocity], running);
    if (!running && wasRunning) midiOut.silence();
    wasRunning = running;
    // MIDI start/stop and the RUN/STOP jack move the run state: show it on the button.
    panel.set("run", v[INDICATOR.running] === 1);
  },
});
const router = new NoteRouter();
const keyboard = new ComputerKeyboard(router);
keyboard.setMap(loadKeyMap());
keyboard.attach();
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
    void runtime.setSettings(s); // sets runtime.settings now, which the readouts use
    applyPanel(s);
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
  format: (c, v) => (c.id === "tempo" && runtime.settings.tempoBpm ? tempoBpm(c, v) : undefined),
});
/** The Tempo knob in BPM at four steps a beat (D-075). */
function tempoBpm(c: Parameters<typeof physical>[0], v: number): string {
  return `${Math.round((physical(c, v) ?? 0) * 15)} BPM`;
}
function applyPanel(s: Settings): void {
  panel.showValues(s.showValues);
  panel.refresh();
}

const stepKnobs = panel.root.querySelector<HTMLElement>('[data-control="pitch_1"]');
if (stepKnobs) {
  const row = document.createElement("div");
  row.className = "step-lights";
  row.setAttribute("aria-hidden", "true");
  for (let i = 0; i < STEPS; i++) {
    const l = document.createElement("span");
    l.className = "step-light";
    l.dataset.step = String(i);
    lights.push(l);
  }
  row.append(...lights);
  stepKnobs.before(row);
  placeLights(lights);
  showStep(0);
}

// The patch bay (K4.2): cables go to the engine as they change and are part of programs.
const bay = new PatchBayView(
  KETTLE.jacks ?? [],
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
  setMidiOutputs(await midiOut.start());
  midiStatus.textContent = !m.supported
    ? "MIDI: not supported in this browser (use the computer or on-screen keyboard)"
    : m.error
      ? `MIDI: not available (${m.error})`
      : `MIDI: ${m.inputs.length ? m.inputs.join(", ") : "no inputs connected"}`;
});

const help = document.createElement("p");
help.className = "help";
const helpText = (m: Parameters<typeof keyHelp>[0]) =>
  `${keyHelp(m)} Keys and MIDI notes play the voice while the sequencer is stopped.`;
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

// Compact layout: one top bar (programs as a dropdown), then the instrument as one module,
// the panel and its patch bay side by side. No on-screen keyboard: computer keys and MIDI
// notes still play the voice while the sequencer is stopped.
const topbar = document.createElement("header");
topbar.className = "topbar";
topbar.append(heading, start, programs.root, settingsSheet.button, audioStatus);
const module = document.createElement("div");
module.className = "module";
module.append(panel.root, bay.root);
const statusbar = document.createElement("div");
statusbar.className = "statusbar";
statusbar.append(statusLine, cpu, midiStatus, stepReadout);
statusbar.append(help, listen);
app.append(topbar, statusbar, settingsSheet.dialog, panel.nav, module);

declare global {
  interface Window {
    kettleRuntime: AudioRuntime<Settings>;
    kettleInput: { router: NoteRouter; keyboard: ComputerKeyboard; midi: MidiInput; midiOut: MidiOutput };
    kettlePanel: Panel;
    kettleBay: PatchBayView;
  }
}
window.kettleRuntime = runtime;
window.kettleInput = { router, keyboard, midi, midiOut };
window.kettlePanel = panel;
window.kettleBay = bay;

export {};
