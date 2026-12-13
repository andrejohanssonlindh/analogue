// Whisk page (W5.1): the panel drawn at the original's places with the sequencers' bit
// lights, the patch bay with its MIDI IN socket (data only, J8), transport buttons on the
// panel (TRIGGER, RUN, RESET, ADVANCE, BUFFER, the bit buttons); audio start and status,
// programs (with the sequencer state and the buffer, D-134) and settings. Computer keys
// and MIDI notes trigger the envelopes while stopped and transpose the quantizer's root
// (W3.7). Under the face, the sequencer strip: the original's button combos as controls
// of their own (W5.2, D-140); RUN and the strip's selectors follow the engine. Built from
// the kit like Colander's page.

import { BITS, follow, INDICATOR, WHISK } from "./instrument"; // registers the instrument: first
import { AudioRuntime, type RuntimeState } from "../../kit/audio/runtime";
import { ensureIsolation } from "../../kit/app/coi";
import { ComputerKeyboard } from "../../kit/input/keyboard";
import { loadKeyMap } from "../../kit/input/keymap";
import { MidiInput } from "../../kit/input/midi";
import { NoteRouter } from "../../kit/input/notes";
import { Panel } from "../../kit/ui/panel";
import { defaultData, type Data } from "../../kit/programs/patch";
import { ProgramStore } from "../../kit/programs/store";
import { ProgramsView } from "../../kit/ui/programs";
import { seedValue } from "../../kit/ui/seed";
import { PatchBayView } from "../../kit/ui/patchbay";
import { KeyMapEditor, keyHelp } from "../../kit/ui/keymap";
import { loadSettings, SettingsSheet } from "../../kit/ui/settings";
import { SETTINGS_FORM, type Settings } from "./settings";
import { bitLights } from "./lights";
import { decode } from "../../kit/ui/leds";
// Last, so the page layout (and its small-screen rules) wins over component CSS.
import "./app.css";

ensureIsolation();

const app = document.querySelector<HTMLElement>("#app");
if (!app) throw new Error("#app missing");

const heading = document.createElement("h1");
heading.textContent = WHISK.name;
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

const lights = [bitLights(1), bitLights(2)];
// The lights announce nothing while they move: this readout names each row's play head.
const headReadout = document.createElement("p");
headReadout.id = "current-step";
headReadout.className = "visually-hidden";
/** Index of the play head in a row's lights code, or −1 (the head is in the other row). */
function playHead(code: number): number {
  return decode("bits", BITS, code).findIndex((s) => s.startsWith("c2"));
}
function showLights(v1: number, v2: number): void {
  lights[0].show(v1);
  lights[1].show(v2);
  const h = [playHead(v1), playHead(v2)];
  const text = h.map((i, k) => (i < 0 ? `sequencer ${k + 1} idle` : `sequencer ${k + 1} bit ${i + 1}`)).join(", ");
  if (headReadout.textContent !== text) headReadout.textContent = text;
  headReadout.dataset.heads = h.join(",");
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
    showLights(v[INDICATOR.seq1Lights], v[INDICATOR.seq2Lights]);
    follow(v, panel);
    headReadout.dataset.transpose = String(Math.round(v[INDICATOR.transpose] * 1200) / 100);
    headReadout.dataset.running = String(v[INDICATOR.running]);
  },
});
const router = new NoteRouter();
const keyboard = new ComputerKeyboard(router);
keyboard.setMap(loadKeyMap());
keyboard.attach();
const midi = new MidiInput(router);
// The MIDI IN socket's light shows MIDI data on any channel, for a moment (as Colander's).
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

// The sequencer state and the buffer (data blocks 0 and 1, D-134): part of programs.
// The engine changes them as it plays and as the bit buttons are pressed; the page reads
// them back twice a second so programs see the change and save it.
const BLOCKS = (WHISK.data ?? []).map((block, k) => ({ block, k }));
let active: Data = defaultData(WHISK);
const round = (xs: number[]) => xs.map((x) => Math.round(x * 1e4) / 1e4);
async function pollData(): Promise<void> {
  const s = runtime.synth;
  if (!s) return;
  let changed = false;
  const next: Data = { ...active };
  for (const { block, k } of BLOCKS) {
    const now = round(await s.getData(k));
    const was = active[block.id];
    if (!was || now.length !== was.length || now.some((x, i) => Math.abs(x - was[i]) > 1e-4)) {
      next[block.id] = now;
      changed = true;
    }
  }
  if (changed) {
    active = next;
    programs?.changed();
  }
}
async function sendData(data: Data): Promise<void> {
  const s = runtime.synth;
  if (!s) return;
  for (const { block, k } of BLOCKS) if (data[block.id]) await s.setData(k, data[block.id]);
}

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
for (const [k, row] of lights.entries()) panel.root.querySelector<HTMLElement>(`[data-control="corrupt_${k + 1}"]`)?.after(row.root);
showLights(0, 0);

// The patch bay: cables go to the engine as they change and are part of programs.
const bay = new PatchBayView(
  WHISK.jacks ?? [],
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
    const s = runtime.synth;
    if (!s) return;
    const values = new Float32Array(s.patchCount);
    s.params.slice(0, s.patchCount).forEach((id, i) => (values[i] = Number(params[id])));
    void s.loadPatch(values);
    s.setCables(cables);
    void sendData(data);
  },
  bay,
  { dropdown: true, data: { get: () => active, set: (d) => (active = d) } },
);

let polling = 0;
start.addEventListener("click", async () => {
  await runtime.start();
  router.attach(runtime.synth);
  for (const [id, v] of panel.values()) runtime.synth?.set(id, v);
  runtime.synth?.setCables(bay.get());
  await sendData(active);
  if (!polling) polling = window.setInterval(() => void pollData(), 500);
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
  `${keyHelp(m)} Keys and MIDI notes trigger the envelopes while stopped and transpose the quantizer while running. ` +
  "Patch cables in the bay; the bit lights show each sequence and its play head.";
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
statusbar.append(statusLine, cpu, midiStatus, headReadout, help, listen);
app.append(topbar, statusbar, settingsSheet.dialog, panel.nav, module);

declare global {
  interface Window {
    whiskRuntime: AudioRuntime<Settings>;
    whiskInput: { router: NoteRouter; keyboard: ComputerKeyboard; midi: MidiInput };
    whiskPanel: Panel;
    whiskBay: PatchBayView;
  }
}
window.whiskRuntime = runtime;
window.whiskInput = { router, keyboard, midi };
window.whiskPanel = panel;
window.whiskBay = bay;

export {};
