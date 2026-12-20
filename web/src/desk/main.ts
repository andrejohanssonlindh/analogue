// The desk (docs/desk/PLAN.md, DK1): one open surface you pan and zoom (view.ts), with
// instruments placed anywhere on it. Each item is an instrument's panel and patch bay
// (D-075), dragged by its grip. One audio context and one engine host (D-148) for every
// playable item; CV cables run between items' bays (D-085). Items saved without a place
// are arranged two by two when the desk opens (M6).

// Every module passes its own instrument definition to the kit (S5.1a), so the page-global
// one (the last instrument module imported) is not used.
import { ensureIsolation } from "../kit/app/coi";
import { EngineHost } from "../kit/audio/host";
import type { Synth } from "../kit/audio/synth";
import type { ControlDef, JackDef } from "../kit/instrument";
import { ComputerKeyboard, KeyboardStrip, linkKeyboards } from "../kit/input/keyboard";
import { loadKeyMap } from "../kit/input/keymap";
import { handleMidi, MidiInput } from "../kit/input/midi";
import { NoteRouter } from "../kit/input/notes";
import { DeskCables } from "./cables";
import { FivefoldModule } from "./instruments/fivefold";
import { DeskAudio, type End } from "./audio";
import { InputModule, levelGain, OutputModule, PedalModule, PROBE_CONTROLS, ProbeModule, type InputSettings } from "./items";
import { PEDALS, pedalById } from "../pedals";
import { INPUT, OUTPUT } from "../kit/audio/graph";
import { KettleModule } from "./instruments/kettle";
import { SkilletModule } from "./instruments/skillet";
import { ColanderModule } from "./instruments/colander";
import { WhiskModule } from "./instruments/whisk";
import { CurdleModule } from "./instruments/curdle";
import { MODULES, byId } from "./modules";
import { PreviewModule, type SlotModule } from "./slot";
import { applyTheme, THEMES, themeById } from "./themes";
import { DeskView, type Rect } from "./view";
import { scene, ScenesView, type ItemSound, type Scene, type SceneRules } from "./scenes";
import { SampleLibrary } from "../kit/samples/library";
import { TEMPO_DEFAULT, TempoBar, tempoProblem, type Tempo } from "./tempo";
import { SamplesView } from "../kit/ui/samples";
import { audioOrder } from "../kit/audio/graph";
import { fromDict } from "../kit/programs/patch";
import type { InstrumentDef } from "../kit/instrument";
import { FIVEFOLD } from "../instruments/fivefold/instrument";
import { KETTLE } from "../instruments/kettle/instrument";
import { SKILLET } from "../instruments/skillet/instrument";
import { COLANDER } from "../instruments/colander/instrument";
import { WHISK } from "../instruments/whisk/instrument";
import { CURDLE } from "../instruments/curdle/instrument";
import "./slots.css";
import "./desk.css";
import { todoMenu } from "./todo";
import { DeskSettingsSheet, loadDeskSettings } from "./settings";
import { RecipeModule, type DeskItem, type RecipeEnv } from "./recipe/face";
import { cleanRecipe } from "./recipe/state";
import { cleanFerment, FermentModule } from "./ferment/ferment";
import { cleanTimer, TimerModule, type TimerEnv, type TimerTarget } from "./timer/timer";
import { cleanDevice, DeviceModule } from "./device/device";
import { cleanSupper, SupperModule, type SupperEnv } from "./supper/supper";
import { QUIET_HOOK } from "./hook";
import { DeviceSender, type MidiPort } from "../kit/seq/devices-send";
import { measureHeard } from "../kit/audio/measure";
import type { NoteSink } from "../kit/input/notes";

ensureIsolation();

/** Engines the desk's host holds: items take slots 0..SLOTS-1. */
const SLOTS = 16;
const KEY = "desk.v1";
const KBD_KEY = "desk.keyboard.v1";
const GAP = 40;

/** One item on the desk, as saved. `theme` "desk" follows the desk's theme. */
export interface ItemState {
  slot: number;
  kind: string;
  x: number;
  y: number;
  midi: string;
  theme: string;
  /** Its patch bay on the left of its panel (DK8.4); absent: on the right. */
  bay?: "left";
  /** It follows the desk clock (DK8.14); absent: its own. */
  clock?: "desk";
  /** Its extra view is shown (SlotModule.extra, CU1.11); absent: hidden. */
  extra?: true;
}
interface Saved {
  /** 2 from DK8.5 on (panels at one scale); older desks are spread out once (DK8.9). 3
   * from DK2.6 on (only what is wired to OUTPUT is heard); older desks are wired once. */
  v?: 2 | 3;
  items: ItemState[];
  theme: string;
}

/** A module with an engine: its own note router (MIDI and computer keys reach it). */
type Playable = FivefoldModule | KettleModule | SkilletModule | ColanderModule | WhiskModule | CurdleModule;
const playable = (m: SlotModule | undefined): m is Playable =>
  m instanceof FivefoldModule || m instanceof KettleModule || m instanceof SkilletModule || m instanceof ColanderModule || m instanceof WhiskModule || m instanceof CurdleModule;
/** Takes notes (an instrument, a pedal that plays them, a sequencer): the computer keys
 * and the floating keyboard go where its hook says (DK14.1). */
const noted = (m: SlotModule | undefined): m is SlotModule => !!m?.hook.keys;
/** Where the computer keys go when the item is aimed: its engine, or a sequencer's input. */
const keysOf = (m: SlotModule): NoteSink | undefined => m.hook.keys?.();
/** An item that takes MIDI on its channel: one with a note router of its own (it plays
 * notes, or a pedal takes CCs and program changes, DK9.8). */
const midied = (m: SlotModule | undefined): m is SlotModule & { router: NoteRouter } => !!m?.router;
const midiOk = (v: unknown): v is string => typeof v === "string" && (v === "all" || v === "off" || /^(1[0-6]|[1-9])$/.test(v));
/** The Output item's slot (one per desk; not an engine). */
const OUT_SLOT = SLOTS;
/** The Input item's slot (one per desk; not an engine; DK6.1). */
const IN_SLOT = SLOTS + 1;
/** Sequencers (DK10) take slots of their own after the Input's: no engine slot. */
const SEQ_SLOT = SLOTS + 2;
const SEQ_SLOTS = 4;
/** Outside MIDI devices (DK12.2) after them: no engine slot; device k = slot − DEV_SLOT. */
const DEV_SLOT = SEQ_SLOT + SEQ_SLOTS;
const DEV_SLOTS = 8;
/** SUPPER, the song arranger (one per desk, DK14.4), after them: a sequencer id of its own. */
const SUPPER_SLOT = DEV_SLOT + DEV_SLOTS;
/** Every desk slot: engines, Output, Input, sequencers, devices, SUPPER. */
const ALL_SLOTS = SUPPER_SLOT + 1;
/** The desk slot of an audio cable end (OUTPUT and INPUT are the host's own ends). */
const deskSlot = (end: number) => (end === OUTPUT ? OUT_SLOT : end === INPUT ? IN_SLOT : end);
/** The audio cable end of a desk slot. */
const cableEnd = (slot: number) => (slot === OUT_SLOT ? OUTPUT : slot === IN_SLOT ? INPUT : slot);
/** The items there is one of, by kind, and their slots. */
const SINGLE: Record<string, number> = { output: OUT_SLOT, input: IN_SLOT, supper: SUPPER_SLOT };
/** Desk items that are not instruments (DK2.1). */
const EXTRA: Record<string, string> = { output: "Output", input: "Input", probe: "Test pass-through", recipe: "Recipe", ferment: "Ferment", timer: "Timer", mididevice: "MIDI device", supper: "Supper" };
/** Sequencers (DK10): desk items with no engine and no audio, run in the host. */
const SEQUENCERS = ["recipe", "ferment", "timer"];
/** The kinds with a manual in docs/manuals (MAN.2). */
const MANUAL_KINDS = ["fivefold", "kettle", "skillet", "colander", "whisk", "curdle", ...SEQUENCERS, "supper", "mididevice"];
/** Each sequencer's check of its saved state (a string says what is wrong). */
const FACE_CHECK: Record<string, (x: unknown) => string | null> = {
  recipe: (x) => {
    const r = cleanRecipe(x);
    return typeof r === "string" ? r : null;
  },
  ferment: (x) => {
    const r = cleanFerment(x);
    return typeof r === "string" ? r : null;
  },
  timer: (x) => {
    const r = cleanTimer(x);
    return typeof r === "string" ? r : null;
  },
  mididevice: (x) => {
    const r = cleanDevice(x);
    return typeof r === "string" ? r : null;
  },
  supper: (x) => {
    const r = cleanSupper(x);
    return typeof r === "string" ? r : null;
  },
};
const kindName = (kind: string) => byId(kind)?.name ?? pedalById(kind)?.name ?? EXTRA[kind] ?? kind;
const kindOk = (kind: unknown, slot: number) =>
  typeof kind === "string" &&
  (SEQUENCERS.includes(kind)
    ? slot >= SEQ_SLOT && slot < DEV_SLOT
    : kind === "mididevice"
      ? slot >= DEV_SLOT && slot < SUPPER_SLOT
    : kind in SINGLE
      ? slot === SINGLE[kind]
      : slot < SLOTS && (!!byId(kind) || !!pedalById(kind) || kind === "probe"));
/** An item's audio jacks: instruments and Input have an out, Output an in, the
 * pass-through and pedals both. */
function audioEnds(m: SlotModule | undefined): End[] {
  if (m instanceof OutputModule) return ["in"];
  if (m instanceof InputModule) return ["out"];
  if (m instanceof PedalModule && (m.info.ports ?? 1) > 1) return ["out"]; // its face has the ins (DK7.3)
  if (m instanceof ProbeModule || m instanceof PedalModule) return ["in", "out"];
  return playable(m) ? ["out"] : [];
}
const themeOk = (v: unknown, extra?: string): v is string => typeof v === "string" && (v === extra || !!themeById(v));

// ---- Saved state. ----
function readJson(key: string): unknown {
  try {
    return JSON.parse(localStorage.getItem(key) ?? "null");
  } catch {
    return null;
  }
}
/** True when the saved desk predates DK8.5: its panels have grown since, so items that
 * now overlap are spread out once (DK8.9). */
let grown = false;
/** Items saved without a place (a desk file written by hand or by a test): arranged two by
 * two once their sizes are known, and the view fits them (M6). */
const unplaced: number[] = [];
/** True when the saved desk predates DK2.6, when an item with no audio cable out played
 * straight into the mix: it is wired to OUTPUT once (wireUnwired). */
let unwiredHeard = false;
function loadDesk(): Saved {
  const raw = readJson(KEY) as Partial<Saved> | null;
  if (raw && Array.isArray(raw.items)) {
    grown = raw.v !== 2 && raw.v !== 3;
    unwiredHeard = raw.v !== 3;
    const used = new Set<number>();
    const items = raw.items.filter((it): it is ItemState => {
      const ok =
        typeof it === "object" &&
        it !== null &&
        Number.isInteger(it.slot) &&
        it.slot >= 0 &&
        it.slot < ALL_SLOTS &&
        !used.has(it.slot) &&
        kindOk(it.kind, it.slot) &&
        ((Number.isFinite(it.x) && Number.isFinite(it.y)) || (it.x === undefined && it.y === undefined));
      if (ok) used.add(it.slot);
      return ok;
    });
    for (const it of items) {
      if (it.x === undefined) {
        unplaced.push(it.slot);
        it.x = it.y = 0;
      }
      if (!midiOk(it.midi)) it.midi = "off";
      if (!themeOk(it.theme, "desk")) it.theme = "desk";
      if (it.bay !== "left") delete it.bay;
      if (it.clock !== "desk") delete it.clock;
      if (it.extra !== true) delete it.extra;
    }
    return { items, theme: themeOk(raw.theme) ? raw.theme : "black" };
  }
  return { items: [], theme: "black" };
}

const desk = loadDesk();
const items = new Map<number, ItemState>(desk.items.map((it) => [it.slot, it]));
const save = () => localStorage.setItem(KEY, JSON.stringify({ v: 3, items: [...items.values()], theme: desk.theme } satisfies Saved));

// ---- Page. ----
const app = document.querySelector<HTMLElement>("#app")!;
let ctx: AudioContext | undefined;
let master: GainNode | undefined;
let host: EngineHost | undefined;
let midiStarted = false;
const router = new NoteRouter();
const keyboard = new ComputerKeyboard(router);
keyboard.setMap(loadKeyMap());
keyboard.attach();

const button = (cls: string, text: string, label?: string) => {
  const b = document.createElement("button");
  b.type = "button";
  b.className = cls;
  b.textContent = text;
  if (label) b.setAttribute("aria-label", label);
  return b;
};
const heading = document.createElement("h1");
heading.textContent = "Desk";
const start = button("start-audio", "Start audio");
const status = document.createElement("p");
status.id = "audio-status";
status.textContent = "Audio: off";
const midiStatus = document.createElement("p");
midiStatus.id = "midi-status";
midiStatus.textContent = "MIDI: starts with audio";
const kbdToggle = button("kbd-toggle", "Keyboard");
const help = document.createElement("p");
help.className = "help";
help.textContent =
  "Drag the empty desk to move around; the wheel zooms, Shift + wheel in small steps (over a knob it turns the knob). Add instruments, drag them by their grip. " +
  "Computer keys play the instrument marked Keys (the last one touched) while its sequencer is stopped. Drag from a jack to a jack on another instrument to patch between them. " +
  "Audio: click an OUT, then an IN (or drag between them); only what is patched into the Output is heard.";

// Add menu: every module, placed in the middle of the view, in groups (DK8.2).
const add = document.createElement("details");
add.className = "desk-add";
const addSummary = document.createElement("summary");
addSummary.textContent = "Add";
const addList = document.createElement("div");
addList.className = "desk-add-list";
addList.setAttribute("role", "group");
addList.setAttribute("aria-label", "Add to the desk");
const addGroup = (name: string): HTMLElement => {
  const g = document.createElement("div");
  g.className = "desk-add-group";
  g.setAttribute("role", "group");
  g.setAttribute("aria-label", name);
  const h = document.createElement("h3");
  h.textContent = name;
  const list = document.createElement("div");
  list.className = "desk-add-buttons";
  g.append(h, list);
  addList.append(g);
  return list;
};
const addInstruments = addGroup("Instruments");
const addPedals = {
  effect: addGroup("Effects"),
  recorder: addGroup("Recorders"),
  looper: addGroup("Loopers and samplers"),
};
const addSequencers = addGroup("Sequencers");
const addGear = addGroup("Outside gear");
const addDesk = addGroup("Desk");
{
  const b = button("", "", "Add MIDI device");
  b.dataset.add = "mididevice";
  b.innerHTML = `<span class="pick-name">MIDI device</span><span class="pick-kind">gear on a MIDI port: sequencers play it, knobs send CCs</span>`;
  b.addEventListener("click", () => {
    add.open = false;
    addItem("mididevice");
  });
  addGear.append(b);
}
{
  const b = button("", "", "Add Recipe");
  b.dataset.add = "recipe";
  b.innerHTML = `<span class="pick-name">Recipe</span><span class="pick-kind">step sequencer: eight tracks, locks on any knob</span>`;
  b.addEventListener("click", () => {
    add.open = false;
    addItem("recipe");
  });
  addSequencers.append(b);
  const f = button("", "", "Add Ferment");
  f.dataset.add = "ferment";
  f.innerHTML = `<span class="pick-name">Ferment</span><span class="pick-kind">algorithmic sequencer: seven modes, takes notes in</span>`;
  f.addEventListener("click", () => {
    add.open = false;
    addItem("ferment");
  });
  addSequencers.append(f);
  const tm = button("", "", "Add Timer");
  tm.dataset.add = "timer";
  tm.innerHTML = `<span class="pick-name">Timer</span><span class="pick-kind">step-order clock: plays Kettle's steps in other orders</span>`;
  tm.addEventListener("click", () => {
    add.open = false;
    addItem("timer");
  });
  addSequencers.append(tm);
  const sp = button("", "", "Add Supper");
  sp.dataset.add = "supper";
  sp.innerHTML = `<span class="pick-name">Supper</span><span class="pick-kind">song arranger: sections of sounds, patterns and changes, played in turn</span>`;
  sp.addEventListener("click", () => {
    add.open = false;
    addItem("supper");
  });
  addSequencers.append(sp);
}
for (const info of MODULES) {
  const b = button("", "", `Add ${info.name}`);
  b.dataset.add = info.id;
  b.innerHTML = `<span class="pick-name"></span><span class="pick-kind"></span>`;
  b.querySelector(".pick-name")!.textContent = info.name;
  b.querySelector(".pick-kind")!.textContent = info.kind;
  b.addEventListener("click", () => {
    add.open = false;
    addItem(info.id);
  });
  addInstruments.append(b);
}
// Pedals (DK3.1): those the Add menu offers (not the test pedal).
for (const info of PEDALS.filter((p) => !p.hidden)) {
  const b = button("", "", `Add ${info.name}`);
  b.dataset.add = info.id;
  b.innerHTML = `<span class="pick-name"></span><span class="pick-kind"></span>`;
  b.querySelector(".pick-name")!.textContent = info.name;
  b.querySelector(".pick-kind")!.textContent = info.def.pedal?.tagline ?? "";
  b.addEventListener("click", () => {
    add.open = false;
    addItem(info.id);
  });
  addPedals[info.group ?? "effect"].append(b);
}
const addOutput = button("", "", "Add Output");
addOutput.dataset.add = "output";
addOutput.innerHTML = `<span class="pick-name">Output</span><span class="pick-kind">the desk's mix (one per desk)</span>`;
addOutput.addEventListener("click", () => {
  add.open = false;
  addItem("output");
});
const addInput = button("", "", "Add Input");
addInput.dataset.add = "input";
addInput.innerHTML = `<span class="pick-name">Input</span><span class="pick-kind">a mic or line in (one per desk)</span>`;
addInput.addEventListener("click", () => {
  add.open = false;
  addItem("input");
});
addDesk.append(addOutput, addInput);
const showAddOutput = () => {
  addOutput.disabled = items.has(OUT_SLOT);
  addInput.disabled = items.has(IN_SLOT);
};
add.append(addSummary, addList);

// Zoom controls.
const zoomBar = document.createElement("div");
zoomBar.className = "desk-zoom";
zoomBar.setAttribute("role", "group");
zoomBar.setAttribute("aria-label", "Zoom");
const zoomOut = button("", "−", "Zoom out");
const zoomIn = button("", "+", "Zoom in");
const zoom100 = button("", "100 %", "Zoom to 100 %");
const zoomFit = button("", "Fit", "Fit every item in view");
const zoomShow = document.createElement("output");
zoomShow.className = "desk-zoom-value";
zoomBar.append(zoomOut, zoomShow, zoomIn, zoom100, zoomFit);

const topbar = document.createElement("header");
topbar.className = "topbar";

// Themes (R4): one for the desk, and any item may take its own.
function themeSelect(label: string, value: string, withDesk: boolean, onPick: (v: string) => void): HTMLSelectElement {
  const sel = document.createElement("select");
  sel.className = "theme-select";
  sel.setAttribute("aria-label", label);
  if (withDesk) sel.add(new Option("Desk theme", "desk"));
  for (const t of THEMES) sel.add(new Option(t.name, t.id));
  sel.value = value;
  sel.addEventListener("change", () => onPick(sel.value));
  return sel;
}
const deskTheme = themeSelect("Desk theme", desk.theme, false, (v) => {
  desk.theme = v;
  save();
  for (const slot of items.keys()) paint(slot);
});

const viewport = document.createElement("div");
viewport.className = "desk-viewport";
viewport.setAttribute("aria-label", "Desk");
const surface = document.createElement("div");
surface.className = "desk-surface";
viewport.append(surface);
const empty = document.createElement("p");
empty.className = "desk-empty";
empty.textContent = "The desk is empty: Add an instrument.";
app.append(topbar, viewport, empty);

const view = new DeskView(viewport, surface);
const showZoom = () => (zoomShow.textContent = `${Math.round(view.view.zoom * 100)} %`);
zoomOut.addEventListener("click", () => view.zoomBy(1 / 1.25));
zoomIn.addEventListener("click", () => view.zoomBy(1.25));
zoom100.addEventListener("click", () => {
  const r = viewport.getBoundingClientRect();
  view.zoomAt(r.left + r.width / 2, r.top + r.height / 2, 1);
});
zoomFit.addEventListener("click", () => view.fit(rects()));

// Slots 0..SLOTS-1 are engines; OUT_SLOT is the Output item, IN_SLOT the Input item, then
// the sequencers' slots.
const filled: (SlotModule | undefined)[] = Array(ALL_SLOTS).fill(undefined);
const cells: (HTMLElement | undefined)[] = Array(ALL_SLOTS).fill(undefined);
const nameOf = (slot: number) => {
  if (slot === OUT_SLOT || slot === OUTPUT) return "Output";
  if (slot === IN_SLOT || slot === INPUT) return "Input";
  if (slot === SUPPER_SLOT) return "Supper";
  const it = items.get(slot);
  // An outside device by the name it was given (DK12.2).
  const dm = filled[slot];
  if (dm instanceof DeviceModule && dm.state.name) return dm.state.name;
  // Sequencers and devices count from 1 in their own slots.
  const n = slot >= DEV_SLOT ? slot - DEV_SLOT + 1 : slot >= SEQ_SLOT ? slot - SEQ_SLOT + 1 : slot + 1;
  return it ? `${kindName(it.kind)} ${n}` : `Item ${n}`;
};

function paint(slot: number): void {
  const m = filled[slot];
  const it = items.get(slot);
  // A pedal keeps its own enclosure colour (DK3.1).
  if (!m || !it || m instanceof PedalModule) return;
  const id = it.theme === "desk" ? desk.theme : it.theme;
  applyTheme(themeById(id) ?? THEMES[0], m.panel.root, m.bay?.root);
  // The header's audio jacks take the bay's socket colour (DK8.9).
  const cell = cells[slot];
  const socket = m.bay ? getComputedStyle(m.bay.root).getPropertyValue("--pb-socket").trim() : "";
  if (cell) {
    if (socket) cell.style.setProperty("--pb-socket", socket);
    else cell.style.removeProperty("--pb-socket");
  }
}

// MIDI in per item (R3): "off", "all" or a channel "1".."16".
function midiIn(data: Uint8Array | number[]): void {
  const d = data instanceof Uint8Array ? data : Uint8Array.from(data);
  // MIDI clock and START / STOP / CONTINUE run the desk transport (DK4.3a); song
  // position sets it while stopped. Items see them too, as before.
  if (d[0] === 0xf8 || d[0] === 0xfa || d[0] === 0xfb || d[0] === 0xfc) void host?.transport({ realtime: d[0] });
  else if (d[0] === 0xf2 && d.length >= 3) void host?.transport({ songPosition: d[1] | (d[2] << 7) });
  // An outside device's knob may be learning its CC (DK12.2).
  for (const m of filled) if (m instanceof DeviceModule) m.heard(d);
  for (const [slot, it] of items) {
    const m = filled[slot];
    if (!midied(m) || it.midi === "off") continue;
    // An item on the desk clock takes its clock from the host only (DK8.14).
    if (it.clock === "desk" && d[0] >= 0xf8) continue;
    // An item's MIDI IN light shows any MIDI data reaching it, every channel (D-125).
    if ("midiActivity" in m && typeof m.midiActivity === "function") m.midiActivity();
    handleMidi(m.router, d, it.midi === "all" ? 0 : Number(it.midi));
  }
}
const midi = new MidiInput();
midi.onMessage = midiIn;
midi.onUnplug = () => filled.forEach((m) => midied(m) && m.router.allOff("midi"));

function midiSelect(slot: number): HTMLSelectElement {
  const sel = document.createElement("select");
  sel.className = "slot-midi";
  sel.setAttribute("aria-label", `MIDI channel for ${nameOf(slot)}`);
  const opts: [string, string][] = [
    ["off", "MIDI off"],
    ["all", "MIDI all"],
    ...Array.from({ length: 16 }, (_, k): [string, string] => [String(k + 1), `MIDI ch ${k + 1}`]),
  ];
  for (const [v, t] of opts) sel.add(new Option(t, v));
  sel.value = items.get(slot)?.midi ?? "off";
  sel.addEventListener("change", () => {
    const m = filled[slot];
    if (midied(m)) m.router.allOff("midi");
    const it = items.get(slot);
    if (it) it.midi = sel.value;
    save();
  });
  return sel;
}

// The floating keyboard (R3): plays the item marked Keys, like the computer keys.
const kbd = document.createElement("aside");
kbd.className = "desk-kbd";
kbd.setAttribute("aria-label", "Keyboard");
const kbdTarget = document.createElement("p");
kbdTarget.className = "desk-kbd-target";
const strip = new KeyboardStrip(router);
linkKeyboards(keyboard, strip);
kbd.append(kbdTarget, strip.root);
document.body.append(kbd);
let kbdOn = false;
function showKeyboard(on: boolean): void {
  kbdOn = on;
  kbd.hidden = !on;
  kbdToggle.setAttribute("aria-pressed", String(on));
  localStorage.setItem(KBD_KEY, on ? "1" : "0");
}
kbdToggle.addEventListener("click", () => showKeyboard(!kbdOn));

// ---- Settings: knob values and the computer keys (DK8.12). ----
let deskSettings = loadDeskSettings();
/** An instrument item (its knobs follow the Knob values setting; effects show theirs). */
const instrumentItem = (m: SlotModule | undefined) => playable(m) || m instanceof PreviewModule;
function showValues(m: SlotModule | undefined): void {
  if (instrumentItem(m)) m!.panel.showValues(deskSettings.values === "always");
}
const settingsSheet = new DeskSettingsSheet(
  deskSettings,
  (s) => {
    deskSettings = s;
    filled.forEach(showValues);
  },
  keyboard.map,
  (m) => keyboard.setMap(m),
);
document.body.append(settingsSheet.dialog);

// ---- CV cables between items (R2c, DK1.3). ----
/** An engine is running in `slot` (cables to it go to the host). */
const sounding = (slot: number) => {
  if (slot === INPUT) return items.has(IN_SLOT);
  const m = filled[slot];
  return (playable(m) || m instanceof ProbeModule || m instanceof PedalModule) && !!m.synth;
};
const cables = new DeskCables(
  surface,
  {
    jacks: (slot) => filled[slot]?.jacks,
    socket: (slot, id) => cells[slot]?.querySelector<HTMLElement>(`[data-jack="${CSS.escape(id)}"]`) ?? null,
    changed: (list) => {
      for (const cell of cells) cell?.querySelectorAll<HTMLElement>("[data-desk-cable]").forEach((el) => delete el.dataset.deskCable);
      for (const c of list) {
        // An input takes one plug: a desk cable replaces the item's own cable there.
        const bay = filled[c.to]?.bay;
        if (bay && c.inp in bay.get()) bay.disconnect(c.inp);
        for (const [slot, id] of [
          [c.from, c.out],
          [c.to, c.inp],
        ] as const) {
          const el = cells[slot]?.querySelector<HTMLElement>(`[data-jack="${CSS.escape(id)}"]`);
          if (el) el.dataset.deskCable = "true";
        }
      }
      void host?.setCables(cables.forHost(sounding));
      for (const m of filled) m?.bay?.externalChanged();
    },
  },
  {
    key: "desk.cables.v1",
    noun: "Desk",
    slotName: nameOf,
    scale: () => view.view.zoom,
    hint: "Drag from a jack to a jack on another instrument, or select one and then the other.",
  },
);
// ---- The Output item's LEVEL, the limiter and the meters (DK2.3). ----
const LEVEL_KEY = "desk.output.v1";
let levelDb = (() => {
  const v = (readJson(LEVEL_KEY) as { level?: unknown } | null)?.level;
  return typeof v === "number" && Number.isFinite(v) ? Math.min(6, Math.max(-60, v)) : 0;
})();
/** The meters' taps on the host's output (after the limiter), once audio runs. */
let taps: [AnalyserNode, AnalyserNode] | undefined;
/** LEVEL applies while there is an Output item; the limiter is always on the mix. */
function applyOutput(): void {
  void host?.output({ level: items.has(OUT_SLOT) ? levelGain(levelDb) : 1, limit: true });
}
function meterOutput(): void {
  const m = filled[OUT_SLOT];
  if (taps && m instanceof OutputModule) m.meter(...taps);
}

// ---- Audio cables between items (DK2.1). ----
const audioJack = (slot: number, end: End, port = 0) =>
  cells[deskSlot(slot)]?.querySelector<HTMLElement>(`[data-audio-jack="${end}"][data-port="${port}"]`) ?? null;
/** An item's name, or with `port` the name of that audio in of an item with several
 * ("Reel 3 · Bass", DK7.3). */
const portedName = (slot: number, port?: number) => {
  const m = filled[deskSlot(slot)];
  const p = port !== undefined && m instanceof PedalModule ? m.portName(port) : undefined;
  return p ? `${nameOf(slot)} · ${p}` : nameOf(slot);
};
const audio = new DeskAudio(
  surface,
  {
    jack: audioJack,
    name: portedName,
    changed: () => {
      sendAudio();
      for (const m of filled) if (m instanceof PedalModule) m.cablesChanged();
    },
  },
  { slots: SLOTS, key: "desk.audio.v1", scale: () => view.view.zoom },
);
/** Give the host the audio cables between running engines; a refusal (which the page's
 * own check should have caught) is shown. */
function sendAudio(): void {
  void host?.setAudio(audio.forHost(sounding)).then((r) => {
    if (r) audio.message.textContent = `The audio host refused the cables: ${r}.`;
  });
}
function drawCables(): void {
  cables.draw();
  audio.draw();
}
view.onChange = () => {
  showZoom();
  drawCables();
  // A bay sizes its drawing from its on-screen box, so a new zoom needs a redraw: else
  // the cable in the hand of a jack drag is drawn at the old scale.
  for (const m of filled) m?.bay?.draw();
};

// ---- The desk clock to the instruments (DK8.14): the transport as MIDI clock. ----
const clockMenu = document.createElement("details");
clockMenu.className = "desk-clock-menu";
const clockSummary = document.createElement("summary");
const clockBox = document.createElement("div");
clockBox.className = "desk-clock-box";
clockMenu.append(clockSummary, clockBox);
/** The items that can follow the desk clock, in slot order. */
const clockable = () => [...items.keys()].sort((a, b) => a - b).filter((k) => filled[k]?.followClock);
function setClock(slots: number[], on: boolean): void {
  for (const k of slots) {
    const it = items.get(k);
    if (!it) continue;
    if (on) it.clock = "desk";
    else delete it.clock;
  }
  save();
  applyClock();
}
/** Tell the items and the host who follows the desk clock; show it in the menu and on
 * each item's toggle. */
function applyClock(): void {
  const can = clockable();
  for (const k of can) {
    const on = items.get(k)?.clock === "desk";
    filled[k]!.followClock!(on);
    cells[k]?.querySelector(".desk-clock-toggle")?.setAttribute("aria-pressed", String(on));
  }
  void host?.clockFollow(can.filter((k) => items.get(k)?.clock === "desk" && sounding(k)));
  const n = can.filter((k) => items.get(k)?.clock === "desk").length;
  clockSummary.textContent = `Clock: ${n} of ${can.length}`;
  clockSummary.title = "Which instruments follow the desk clock (PLAY / STOP and the tempo)";
  clockBox.replaceChildren();
  const help = document.createElement("p");
  help.className = "desk-clock-help";
  help.textContent = can.length
    ? "Ticked instruments run on the desk's PLAY / STOP and tempo (as MIDI clock, 24 a beat), each at its own clock division."
    : "No instrument here can follow a clock.";
  clockBox.append(help);
  for (const k of can) {
    const label = document.createElement("label");
    const box = document.createElement("input");
    box.type = "checkbox";
    box.checked = items.get(k)?.clock === "desk";
    box.addEventListener("change", () => setClock([k], box.checked));
    label.append(box, ` ${nameOf(k)}`);
    clockBox.append(label);
  }
  if (can.length) {
    const row = document.createElement("div");
    const all = button("desk-clock-all", "All", "Every instrument follows the desk clock");
    all.addEventListener("click", () => setClock(can, true));
    const none = button("desk-clock-none", "None", "Every instrument keeps its own clock");
    none.addEventListener("click", () => setClock(can, false));
    row.append(all, none);
    clockBox.append(row);
  }
  clockPortsMenu();
  // Sequencers show which of their targets run their own sequencer (DK10.6).
  itemsChanged();
}

// ---- Clock out to outside gear (DK12.3): SEND CLOCK per MIDI output port. ----
const CLOCK_OUT_KEY = "desk.clockout.v1";
const clockPorts = new Set<string>(
  ((): string[] => {
    const v = readJson(CLOCK_OUT_KEY);
    return Array.isArray(v) ? v.filter((x): x is string => typeof x === "string").slice(0, 32) : [];
  })(),
);
/** The ports in the Clock menu, and the host and sender told who gets the clock. None
 * while the desk itself follows MIDI clock (no loop back to the gear it comes from). */
function clockPortsMenu(): void {
  const follows = tempo.tempo.source === "midi";
  const names = midiOut ? outputs().map((o) => o.name ?? o.id) : undefined;
  const box = document.createElement("div");
  box.className = "desk-clock-ports";
  box.setAttribute("role", "group");
  box.setAttribute("aria-label", "Send clock to MIDI ports");
  const h = document.createElement("p");
  h.className = "desk-clock-help";
  h.textContent = follows
    ? "The desk follows MIDI clock, so it sends none to the ports."
    : names === undefined
      ? "Start audio to reach the MIDI ports and send them the desk's clock."
      : names.length
        ? "Ticked ports get the desk's clock (24 a beat), START, STOP and CONTINUE: set the gear to receive clock."
        : midiOutOk === null
          ? "This browser has no Web MIDI."
          : "No MIDI output ports.";
  box.append(h);
  for (const name of names ?? []) {
    const label = document.createElement("label");
    const b = document.createElement("input");
    b.type = "checkbox";
    b.checked = clockPorts.has(name);
    b.disabled = follows;
    b.addEventListener("change", () => {
      if (b.checked) clockPorts.add(name);
      else clockPorts.delete(name);
      localStorage.setItem(CLOCK_OUT_KEY, JSON.stringify([...clockPorts]));
      clockPortsMenu();
    });
    label.append(b, ` Send clock to ${name}`);
    // LINE UP (DK12.4): how long the gear on this port takes to be heard.
    const heard = document.createElement("input");
    heard.type = "number";
    heard.min = "0";
    heard.max = "150";
    heard.step = "1";
    heard.value = String(portHeard(name));
    heard.setAttribute("aria-label", `${name} heard after (ms)`);
    heard.title = "How long this gear takes from a MIDI message to its sound in your speakers (through the desk's Input if you hear it there). LINE UP uses it.";
    heard.addEventListener("change", () => {
      const v = Math.round(Number(heard.value));
      portSettings[name] = { heard: Number.isFinite(v) ? Math.max(0, Math.min(150, v)) : 0 };
      localStorage.setItem(PORTS_KEY, JSON.stringify(portSettings));
      heard.value = String(portHeard(name));
      applyLineUp();
    });
    const heardLabel = document.createElement("label");
    heardLabel.className = "desk-port-heard";
    heardLabel.append("heard after ", heard, " ms");
    // MEASURE (DK12.5): a note out, its onset in the Input item.
    const measure = button("desk-port-measure", "Measure", `Measure ${name}`);
    measure.title = "Send the gear a note five times and time its sound coming back through the Input item.";
    measure.disabled = measuring;
    measure.addEventListener("click", () => void measurePort(name));
    const msg = document.createElement("span");
    msg.className = "desk-port-msg";
    msg.setAttribute("role", "status");
    msg.setAttribute("aria-label", `${name} measure`);
    msg.textContent = measureMsg[name] ?? "";
    const row = document.createElement("div");
    row.className = "desk-port-row";
    row.append(label, heardLabel, measure, msg);
    box.append(row);
  }
  clockBox.querySelector(".desk-clock-ports")?.remove();
  clockBox.append(box);
  const to: MidiPort[] = follows ? [] : outputs().filter((o) => clockPorts.has(o.name ?? o.id)).map((o) => portOf(o));
  devSender?.setClockPorts(to);
  void host?.clockOut(to.length > 0);
  applyLineUp();
}

// ---- MEASURE (DK12.5): a port's HEARD AFTER from a note's onset in the Input item. ----
let measuring = false;
const measureMsg: Record<string, string> = {};
async function measurePort(name: string): Promise<void> {
  const say = (t: string) => {
    measureMsg[name] = t;
    clockPortsMenu();
  };
  const o = outputs().find((x) => (x.name ?? x.id) === name);
  if (!ctx || !host || !o) return say("Start audio first.");
  if (!(filled[IN_SLOT] instanceof InputModule)) return say("Add an Input item with the gear's audio coming in first.");
  // The channel of a device on this port, else 1.
  const dev = filled.find((m): m is DeviceModule => m instanceof DeviceModule && m.state.port === name);
  const channel = dev?.state.channel ?? 1;
  measuring = true;
  say("Measuring…");
  const c = ctx;
  const h = host;
  const r = await measureHeard(
    {
      ctx: c,
      onset: (t, from, until) => h.onset(t, from, until),
      send: (data, at) => o.send(data, at),
      now: () => performance.now(),
      wait: (ms) => new Promise((res) => setTimeout(res, ms)),
    },
    { channel },
  );
  measuring = false;
  if ("error" in r) {
    return say(
      r.error === "no-onset"
        ? `No sound came back within 0.5 s: check the gear plays a sound on channel ${channel} and its audio reaches the Input item.`
        : "The input is not quiet: stop the gear and the desk, then measure again.",
    );
  }
  portSettings[name] = { heard: Math.max(0, Math.min(150, Math.round(r.ms))) };
  localStorage.setItem(PORTS_KEY, JSON.stringify(portSettings));
  const spread = Math.round(r.spread * 10) / 10;
  say(`${Math.round(r.ms)} ms (spread ${spread} ms)${r.spread > 5 ? ": uneven, so measure again or set it by ear" : ""}`);
}

// ---- LINE UP (DK12.4): the desk's own instruments delayed to meet outside gear. ----
const PORTS_KEY = "desk.ports.v1";
const LINEUP_KEY = "desk.lineup.v1";
/** Each MIDI port's HEARD AFTER (ms), by name. */
const portSettings: Record<string, { heard: number }> = ((): Record<string, { heard: number }> => {
  const v = readJson(PORTS_KEY);
  const out: Record<string, { heard: number }> = {};
  if (v && typeof v === "object" && !Array.isArray(v))
    for (const [k, x] of Object.entries(v as Record<string, unknown>)) {
      const h = (x as { heard?: unknown } | null)?.heard;
      if (typeof h === "number" && Number.isFinite(h)) out[k] = { heard: Math.max(0, Math.min(150, Math.round(h))) };
    }
  return out;
})();
const portHeard = (name: string) => portSettings[name]?.heard ?? 0;
/** LINE UP: true or false as the player set it; undefined, on once a port in use has a
 * HEARD AFTER. */
let lineUpSet: boolean | undefined = ((): boolean | undefined => {
  const v = readJson(LINEUP_KEY) as { on?: unknown } | null;
  return typeof v?.on === "boolean" ? v.on : undefined;
})();
const lineUpBtn = button("desk-lineup", "LINE UP", "Line up: delay the desk's instruments to meet outside gear");
lineUpBtn.title = "LINE UP: delay the desk's own instruments so outside gear (its MIDI sent early) is heard with them. Set each port's HEARD AFTER in the Clock menu.";
const lineUpOut = document.createElement("output");
lineUpOut.className = "desk-lineup-ms";
lineUpOut.setAttribute("aria-label", "Desk delay");
lineUpBtn.addEventListener("click", () => {
  lineUpSet = !lineUp().on;
  localStorage.setItem(LINEUP_KEY, JSON.stringify({ on: lineUpSet }));
  applyLineUp();
});
/** The ports in use: the devices' and the clock's. */
function portsInUse(): string[] {
  const names = new Set<string>();
  for (const m of filled) if (m instanceof DeviceModule && m.state.port !== null) names.add(m.state.port);
  if (tempo.tempo.source !== "midi") for (const n of clockPorts) names.add(n);
  return [...names];
}
/** What LINE UP does now: on or not, the delay (ms, frames) and the engines it delays (the
 * instruments: an audio out and no audio in). */
function lineUp(): { on: boolean; ms: number; frames: number; slots: number[] } {
  const heard = portsInUse().map(portHeard);
  const longest = Math.max(0, ...heard);
  const on = lineUpSet ?? longest > 0;
  const out = ctx ? (ctx.outputLatency || ctx.baseLatency || 0) * 1000 : 0;
  const ms = on ? Math.min(150, Math.max(0, Math.round(longest + 5 - out))) : 0;
  const slots = [...items.keys()].filter((k) => k < SLOTS && sounding(k) && audioEnds(filled[k]).join() === "out");
  return { on, ms, frames: ctx ? Math.round((ms * ctx.sampleRate) / 1000) : 0, slots };
}
function applyLineUp(): void {
  const l = lineUp();
  lineUpBtn.setAttribute("aria-pressed", String(l.on));
  lineUpOut.textContent = l.on ? `+${l.ms} ms` : "";
  lineUpOut.hidden = !l.on;
  void host?.lineUp(l.frames, l.slots);
  // Each port's messages go out at their heard time + the delay − its HEARD AFTER.
  for (const o of outputs()) portOf(o).shift = l.ms - portHeard(o.name ?? o.id);
}

// ---- The transport (DK4.3a): tempo, source, PLAY / STOP; kept with the desk. ----
const TEMPO_KEY = "desk.tempo.v1";
function savedTempo(): Tempo {
  try {
    const t: unknown = JSON.parse(localStorage.getItem(TEMPO_KEY) ?? "null");
    return t !== null && tempoProblem(t) === null ? (t as Tempo) : TEMPO_DEFAULT;
  } catch {
    return TEMPO_DEFAULT;
  }
}
const tempo = new TempoBar(
  {
    transport: (t) => host?.transport(t),
    state: () => host?.transportState(),
    changed: (t) => {
      localStorage.setItem(TEMPO_KEY, JSON.stringify(t));
      // Following MIDI clock turns clock out off (DK12.3).
      clockPortsMenu();
    },
  },
  savedTempo(),
);
topbar.append(heading, start, status, midiStatus, tempo.root, lineUpBtn, lineUpOut, clockMenu, add, todoMenu(), zoomBar, kbdToggle, settingsSheet.button, deskTheme, cables.list, audio.list, audio.message, help);

/** The jack selected in one item's bay: a tap on another item's jack of the other
 * direction makes a desk cable between them (DK8.11). */
let picked: { slot: number; jack: JackDef } | undefined;
function hooks(slot: number) {
  return {
    foreignDrop: (from: JackDef, el: HTMLElement) => cables.dropped(slot, from, el),
    ownCables: (own: Record<string, string>) => {
      for (const inp of Object.keys(own)) cables.freeInput(slot, inp);
    },
    external: () => cables.touching(slot),
    pick: (j: JackDef | undefined) => {
      if (j) {
        // One selection on the desk at a time.
        if (picked && picked.slot !== slot) filled[picked.slot]?.bay?.clearSelection();
        picked = { slot, jack: j };
      } else if (picked?.slot === slot) picked = undefined;
    },
    foreignPick: (j: JackDef) => {
      const p = picked;
      if (!p || p.slot === slot || p.jack.direction === j.direction) return false;
      filled[p.slot]?.bay?.clearSelection();
      cables.connect(p.jack.direction === "out" ? { from: p.slot, out: p.jack.id, to: slot, inp: j.id } : { from: slot, out: j.id, to: p.slot, inp: p.jack.id });
      return true;
    },
  };
}

// ---- The Input item's GAIN and channels (DK6.1); its device is chosen each load. ----
const INPUT_KEY = "desk.input.v1";
const inputSettings = ((): InputSettings => {
  const v = readJson(INPUT_KEY) as Partial<InputSettings> | null;
  const gain = typeof v?.gain === "number" && Number.isFinite(v.gain) ? Math.min(24, Math.max(-60, v.gain)) : 0;
  const channels = typeof v?.channels === "string" && /^\d{1,2}(\+\d{1,2})?$/.test(v.channels) ? v.channels : "1+2";
  return { gain, channels };
})();
/** Audio runs: the Input item feeds the host node's input. */
function connectInput(): void {
  const m = filled[IN_SLOT];
  if (ctx && host && m instanceof InputModule) m.connect(ctx, host.node);
}

// ---- Outside MIDI devices (DK12.2): their ports, and the sender once audio runs. ----
let midiOut: MIDIAccess | undefined;
/** null: this browser has no Web MIDI (or refused it). */
let midiOutOk: boolean | null = true;
let devSender: DeviceSender | undefined;
/** Each device's port, kept before audio runs and given to the sender when it does. */
const devPorts: (MidiPort | undefined)[] = Array(DEV_SLOTS).fill(undefined);
const outputs = (): MIDIOutput[] => (midiOut ? [...midiOut.outputs.values()] : []);
/** One sender port per Web MIDI output (the same object each time: the sender compares). */
const portsByOutput = new WeakMap<MIDIOutput, MidiPort>();
function portOf(o: MIDIOutput): MidiPort {
  let p = portsByOutput.get(o);
  if (!p) {
    p = { send: (data, at) => o.send(data, at) };
    portsByOutput.set(o, p);
  }
  return p;
}
/** Ask for Web MIDI's outputs once (Start audio, or a device added). */
async function startMidiOut(): Promise<void> {
  if (midiOut || midiOutOk === null) return;
  if (typeof navigator.requestMIDIAccess !== "function") {
    midiOutOk = null;
  } else {
    try {
      midiOut = await navigator.requestMIDIAccess({ sysex: false });
      midiOut.addEventListener("statechange", () => {
        for (const m of filled) if (m instanceof DeviceModule) m.portsChanged();
        clockPortsMenu();
      });
    } catch {
      midiOutOk = null;
    }
  }
  for (const m of filled) if (m instanceof DeviceModule) m.portsChanged();
  clockPortsMenu();
}
/** A device's name shows on its item once given. */
function paintNames(): void {
  for (let k = DEV_SLOT; k < SUPPER_SLOT; k++) {
    const c = cells[k];
    if (!c) continue;
    c.setAttribute("aria-label", nameOf(k));
    const h = c.querySelector(".slot-head h2");
    if (h) h.textContent = nameOf(k);
  }
}
function deviceEnv(slot: number): ConstructorParameters<typeof DeviceModule>[1] {
  const device = slot - DEV_SLOT;
  return {
    device,
    ports: () => (midiOutOk === null ? null : midiOut ? outputs().map((o) => o.name ?? o.id) : undefined),
    port: (name) => {
      const o = outputs().find((x) => (x.name ?? x.id) === name);
      return o ? portOf(o) : undefined;
    },
    setPort: (p) => {
      devPorts[device] = p;
      devSender?.setPort(device, p);
    },
    changed: () => {
      soonSaveSounds();
      paintNames();
      itemsChanged();
      applyLineUp();
    },
  };
}

function make(id: string, slot: number): SlotModule {
  if (id === "input")
    return new InputModule(inputSettings, (s) => {
      Object.assign(inputSettings, s);
      localStorage.setItem(INPUT_KEY, JSON.stringify(s));
    });
  if (id === "output")
    return new OutputModule(levelDb, (db) => {
      levelDb = db;
      localStorage.setItem(LEVEL_KEY, JSON.stringify({ level: db }));
      applyOutput();
    });
  if (id === "probe") return new ProbeModule(slot);
  if (id === "recipe") return new RecipeModule(slot, recipeEnv(slot));
  if (id === "ferment") return new FermentModule(slot, recipeEnv(slot));
  if (id === "timer") return new TimerModule(slot, timerEnv(recipeEnv(slot)));
  if (id === "supper") return new SupperModule(slot, supperEnv(slot));
  if (id === "mididevice") return new DeviceModule(slot, deviceEnv(slot));
  const pedal = pedalById(id);
  if (pedal)
    return new PedalModule(pedal, slot, {
      library: () => library,
      name: () => nameOf(slot),
      jack: (el, port) => {
        audio.bind(el, slot, "in", port);
        queueMicrotask(() => audio.refresh());
      },
      unplug: (port) => audio.freePort(slot, port),
      sources: (port) => audio.sources(slot, port).map((s) => nameOf(s)),
      relabel: () => audio.refresh(),
    });
  if (id === "fivefold") return new FivefoldModule(slot);
  if (id === "kettle") return new KettleModule(slot, hooks(slot));
  if (id === "skillet") return new SkilletModule(slot, hooks(slot));
  if (id === "colander") return new ColanderModule(slot, hooks(slot));
  if (id === "whisk") return new WhiskModule(slot, hooks(slot));
  if (id === "curdle") return new CurdleModule(slot);
  return new PreviewModule(id, byId(id)!, slot, hooks(slot));
}

// ---- Sequencers (DK10): what RECIPE reaches of the desk. ----
/** Whether the chain of targets from `from` (one FERMENT playing the next) comes back to
 * `own`: aiming `own` at `from` would make a loop (DK11.7). */
function loopsBack(from: number, own: number): boolean {
  let k = from;
  for (let hops = 0; hops < SEQ_SLOTS + 1; hops++) {
    const target = filled[k]?.hook.target;
    if (!target) return false;
    const t = target();
    if (t === null || t === undefined) return false;
    if (t === own) return true;
    k = t;
  }
  return true;
}

function recipeEnv(own: number): RecipeEnv {
  return {
    items: () =>
      [...items.keys()]
        .filter((k) => k !== own && !!filled[k] && (k < SLOTS || filled[k]!.hook.plays) && !loopsBack(k, own))
        .sort((a, b) => a - b)
        .map((k): DeskItem => {
          const h = filled[k]!.hook;
          const it: DeskItem = { slot: k, name: nameOf(k), notes: h.plays, controls: h.controls() };
          if (h.channel) it.channel = h.channel();
          return it;
        }),
    resolver: {
      plays: (k) => {
        const h = filled[k]?.hook;
        return !!h && h.plays && h.running() && !loopsBack(k, own);
      },
      aim: (k, ch) => filled[k]?.hook.aim?.(ch) ?? k,
      dest: (k, id, ch) => filled[k]?.hook.dest(id, ch),
    },
    sink: (k) => {
      const h = filled[k]?.hook;
      return h?.plays ? h.keys?.() : undefined;
    },
    clocked: (k) => items.get(k)?.clock === "desk" && !!filled[k]?.followClock,
    unclock: (k) => setClock([k], false),
    transport: { running: () => tempo.running, toggle: () => tempo.toggle(), bpm: () => tempo.bpm },
    changed: () => {
      soonSaveSounds();
      // A FERMENT aimed elsewhere: the others' lists change (a loop is left out, DK11.7).
      const m = filled[own];
      const target = m?.hook.target?.();
      if (target !== undefined && fermentAims.get(own) !== target) {
        fermentAims.set(own, target);
        for (const o of filled) if (o?.hook.target && o !== m) o.hook.itemsChanged?.();
      }
    },
  };
}
function timerEnv(r: RecipeEnv): TimerEnv {
  return {
    targets: () =>
      [...items.keys()]
        .filter((k) => k < SLOTS && !!filled[k]?.hook.steps)
        .sort((a, b) => a - b)
        .map((k): TimerTarget => ({ slot: k, name: nameOf(k), ...filled[k]!.hook.steps! })),
    resolver: r.resolver,
    clocked: r.clocked,
    unclock: r.unclock,
    changed: r.changed,
  };
}
/** What SUPPER reaches of the desk (DK14.4): every item with a sound, through its hook. */
function supperEnv(own: number): SupperEnv {
  return {
    items: () =>
      [...items.keys()]
        .filter((k) => k !== own && !!filled[k] && filled[k]!.hook !== QUIET_HOOK)
        .sort((a, b) => a - b)
        .map((k) => ({ slot: k, name: nameOf(k), hook: filled[k]!.hook })),
    transport: { running: () => tempo.running },
    tempo: (bpm) => {
      if (Math.abs(bpm - tempo.tempo.bpm) > 1e-6 && tempo.tempo.source !== "midi") tempo.set({ bpm });
    },
    muted: (slot, on) => {
      const c = cells[slot];
      if (c) c.dataset.muted = String(on);
    },
    changed: () => soonSaveSounds(),
    play: (on) => {
      if (tempo.running !== on) tempo.toggle();
    },
    scenes: () => scenesView.sceneNames(),
    loadScene: (name) => loadSceneKeepingSupper(name),
  };
}
/** A desk scene loaded from SUPPER (DK14.5): SUPPER stays where it is with its song as it is
 * now (a SUPPER saved in the scene is left out); resolves with the SUPPER on the new desk
 * once every item with an engine or a host part runs (at most 10 s). */
async function loadSceneKeepingSupper(name: string): Promise<SupperModule | undefined> {
  const keep = items.get(SUPPER_SLOT);
  const song = filled[SUPPER_SLOT]?.hook.sound();
  const ok = await scenesView.loadNamed(name, (sc) => {
    const list = sc.desk.items.filter((it) => it.slot !== SUPPER_SLOT);
    const states = { ...sc.states };
    delete states[SUPPER_SLOT];
    if (keep) list.push({ ...keep });
    if (keep && song) states[SUPPER_SLOT] = song;
    return { ...sc, desk: { ...sc.desk, items: list }, states };
  });
  if (!ok) return undefined;
  const ready = () => [...items.keys()].every((k) => !filled[k]?.attach || !host || filled[k]!.hook === QUIET_HOOK || filled[k]!.hook.running() || filled[k] instanceof PreviewModule);
  for (let t = 0; t < 200 && !ready(); t++) await new Promise((r) => setTimeout(r, 50));
  const m = filled[SUPPER_SLOT];
  return m instanceof SupperModule ? m : undefined;
}
/** Each FERMENT's target as the others last saw it. */
const fermentAims = new Map<number, number | null>();
/** The desk's items changed (or started, or their clocks): sequencers aim anew. */
function itemsChanged(): void {
  for (const m of filled) m?.hook.itemsChanged?.();
}

/** The item the computer keys play: the playable one last touched (R3a). */
let keysSlot = -1;
function aim(slot: number): void {
  const m = filled[slot];
  if (!noted(m)) return;
  keysSlot = slot;
  cells.forEach((c, i) => c && (c.dataset.keys = String(i === slot)));
  router.attach(keysOf(m));
  kbdTarget.textContent = `Plays ${nameOf(slot)}`;
}
function aimFirst(): void {
  const i = filled.findIndex((m) => noted(m));
  if (i >= 0) aim(i);
  else {
    keysSlot = -1;
    router.attach(undefined);
    cells.forEach((c) => c && (c.dataset.keys = "false"));
    kbdTarget.textContent = "Nothing to play";
  }
}

// ---- Items. ----
// Front to back, the last touched on top; z-index 1..n stays under the cable layer (desk.css).
const stack: number[] = [];
function raise(slot: number): void {
  const at = stack.indexOf(slot);
  if (at >= 0) stack.splice(at, 1);
  if (cells[slot]) stack.push(slot);
  stack.forEach((s, k) => {
    const cell = cells[s];
    if (cell) cell.style.zIndex = String(k + 1);
  });
}
function place(slot: number): void {
  const it = items.get(slot);
  const cell = cells[slot];
  if (!it || !cell) return;
  cell.style.left = `${it.x}px`;
  cell.style.top = `${it.y}px`;
}
/** Every item's box in desk units. */
function rects(): Rect[] {
  return [...items.values()].flatMap((it) => {
    const cell = cells[it.slot];
    return cell ? [{ x: it.x, y: it.y, w: cell.offsetWidth, h: cell.offsetHeight }] : [];
  });
}
function grow(): void {
  view.grow(rects());
  empty.hidden = items.size > 0;
}

function addItem(kind: string): number {
  const single = SINGLE[kind];
  const seq = SEQUENCERS.includes(kind);
  const dev = kind === "mididevice";
  const free = (from: number, n: number) => [...Array(n).keys()].map((k) => from + k).find((k) => !items.has(k));
  const slot = single !== undefined ? (items.has(single) ? undefined : single) : seq ? free(SEQ_SLOT, SEQ_SLOTS) : dev ? free(DEV_SLOT, DEV_SLOTS) : free(0, SLOTS);
  if (slot === undefined) {
    help.textContent =
      single !== undefined
        ? `The desk has its ${kindName(kind)} already.`
        : seq
          ? `The desk holds ${SEQ_SLOTS} sequencers at most.`
          : dev
            ? `The desk holds ${DEV_SLOTS} MIDI devices at most.`
            : `The desk holds ${SLOTS} instruments at most.`;
    return -1;
  }
  const c = view.centre();
  items.set(slot, { slot, kind, x: Math.round(c.x), y: Math.round(c.y), midi: "off", theme: "desk" });
  build(slot);
  // Centre it in the view now its size is known.
  const it = items.get(slot)!;
  const cell = cells[slot]!;
  it.x = Math.round(c.x - cell.offsetWidth / 2);
  it.y = Math.round(c.y - cell.offsetHeight / 2);
  place(slot);
  raise(slot);
  save();
  grow();
  if (slot === keysSlot || keysSlot < 0) aimFirst();
  const m = filled[slot];
  if (m?.attach && host) void m.attach(host).then(() => wire(m));
  if (kind === "output") {
    applyOutput();
    meterOutput();
  }
  if (kind === "input") connectInput();
  if (dev) void startMidiOut();
  showAddOutput();
  audio.refresh();
  applyClock();
  return slot;
}

function removeItem(slot: number): void {
  if (picked?.slot === slot) picked = undefined;
  cables.freeSlot(slot);
  audio.freeSlot(cableEnd(slot));
  filled[slot]?.dispose();
  filled[slot] = undefined;
  cells[slot]?.remove();
  cells[slot] = undefined;
  raise(slot); // drops it from the stack
  items.delete(slot);
  save();
  grow();
  if (slot === keysSlot) aimFirst();
  if (slot === OUT_SLOT) applyOutput();
  showAddOutput();
  audio.refresh();
  applyClock();
}

// ---- Scenes (DK2.4). ----
/** Each instrument's definition, to check a scene's patches before the desk changes. */
const DEFS: Record<string, InstrumentDef<unknown>> = { fivefold: FIVEFOLD, kettle: KETTLE, skillet: SKILLET, colander: COLANDER, whisk: WHISK, curdle: CURDLE };
/** An item kind's controls (for a scene's values) and CV jacks (for its desk cables). */
const controlsOf = (kind: string): Map<string, ControlDef> =>
  new Map((DEFS[kind]?.controls ?? pedalById(kind)?.def.controls ?? (kind === "probe" ? PROBE_CONTROLS : [])).map((c) => [c.id, c]));
const cvJacks = (kind: string): readonly JackDef[] => DEFS[kind]?.jacks ?? byId(kind)?.def?.jacks ?? [];
/** An item kind's audio jacks (audioEnds, by kind). */
const kindEnds = (kind: string): End[] =>
  kind === "output" ? ["in"] : kind === "input" ? ["out"] : kind === "probe" || pedalById(kind) ? ["in", "out"] : byId(kind)?.playable ? ["out"] : [];
/** How far from the origin an item may be placed (desk units). */
const REACH = 1e6;
const sceneRules: SceneRules = {
  item: (it) =>
    !Number.isInteger(it.slot) || it.slot < 0 || it.slot >= ALL_SLOTS
      ? "no such slot"
      : !kindOk(it.kind, it.slot)
        ? "not something the desk has"
        : !(Math.abs(it.x) <= REACH && Math.abs(it.y) <= REACH)
          ? "no place on the desk"
          : !midiOk(it.midi)
            ? "unknown MIDI channel"
            : !themeOk(it.theme, "desk")
              ? "unknown theme"
              : null,
  theme: (id) => themeOk(id),
  sound: (kind, s) => {
    if (kind === "output") return "Output keeps no sound (its LEVEL is the scene's)";
    if (kind === "input") return "Input keeps no sound (its device and GAIN are this browser's)";
    const def = DEFS[kind];
    if (s.patch !== undefined) {
      if (!def) return "a patch for an item without programs";
      try {
        fromDict(s.patch, def);
      } catch (e) {
        return `a broken patch (${e instanceof Error ? e.message : String(e)})`;
      }
    }
    if (s.values !== undefined) {
      if (typeof s.values !== "object" || s.values === null || Array.isArray(s.values)) return "broken control values";
      const controls = controlsOf(kind);
      for (const [id, v] of Object.entries(s.values)) {
        const c = controls.get(id);
        if (!c) return `no control ${id}`;
        // Knobs and wheels hold numbers, switches on/off, buttons either (a step) (DK2.5a).
        const num = typeof v === "number" && Number.isFinite(v);
        const ok = c.kind === "knob" || c.kind === "wheel" ? num : c.kind === "button" ? num || typeof v === "boolean" : typeof v === "boolean";
        if (!ok) return `a broken value for ${id}`;
      }
    }
    if (s.program !== undefined && typeof s.program !== "string") return "a broken program id";
    if (s.face !== undefined && FACE_CHECK[kind]) {
      const why = FACE_CHECK[kind](s.face);
      if (why) return why;
    } else if (s.face !== undefined) {
      const check = pedalById(kind)?.faceState;
      if (!check) return "a face state for an item without one";
      const why = check(s.face);
      if (why) return why;
    }
    return null;
  },
  cable: (c, kindAt) => {
    const from = kindAt.get(c.from);
    const to = kindAt.get(c.to);
    if (from === undefined || to === undefined) return "an end on no item";
    if (c.from === c.to) return "both ends on one item";
    const o = cvJacks(from).find((j) => j.id === c.out);
    const i = cvJacks(to).find((j) => j.id === c.inp);
    if (!o || o.direction !== "out" || o.cable === false) return `${kindName(from)} has no output ${c.out}`;
    if (!i || i.direction !== "in" || i.cable === false) return `${kindName(to)} has no input ${c.inp}`;
    return null;
  },
  audio: (list, kindAt) => {
    for (const c of list) {
      const from = kindAt.get(deskSlot(c.from));
      const to = kindAt.get(deskSlot(c.to));
      const what = `${c.from} → ${c.to}`;
      if (c.from === OUT_SLOT || c.to === OUT_SLOT) return `${what} names the Output's slot (it is ${OUTPUT})`;
      if (c.from === IN_SLOT || c.to === IN_SLOT) return `${what} names the Input's slot (it is ${INPUT})`;
      if (c.to === INPUT) return `${what} ends on no audio in`;
      if (from === undefined || !kindEnds(from).includes("out")) return `${what} starts on no audio out`;
      if (to === undefined || !kindEnds(to).includes("in")) return `${what} ends on no audio in`;
      const port = c.port ?? 0;
      if (!Number.isInteger(port) || port < 0 || port >= (pedalById(to)?.ports ?? 1)) return `${what} ends on no audio in ${port}`;
      if (!(c.gain >= 0 && c.gain <= 2)) return `${what} has a send level outside 0–200 %`;
    }
    const r = audioOrder(SLOTS, list);
    return "refused" in r ? r.refused : null;
  },
};
/** An item's sound: its program snapshot, or its control values (and a pedal face's own
 * state, DK5.1). */
/** Put a (checked) sound back on the item in `slot`. */
function restoreSound(slot: number, st: ItemSound): void {
  filled[slot]?.hook.restore(st);
}

// ---- Each item's sound over a reload (DK2.4a): saved when the page is hidden or left,
// put back at start through the same checks as a scene. ----
const SOUNDS_KEY = "desk.sounds.v1";
function saveSounds(): void {
  const all: Record<string, ItemSound> = {};
  for (const slot of items.keys()) {
    const st = filled[slot]?.hook.sound();
    if (st) all[slot] = st;
  }
  localStorage.setItem(SOUNDS_KEY, JSON.stringify(all));
}
let soundsTimer = 0;
/** Save the sounds a moment after a change (a sequencer's edits). */
function soonSaveSounds(): void {
  window.clearTimeout(soundsTimer);
  soundsTimer = window.setTimeout(saveSounds, 300);
}
function loadSounds(): void {
  const raw = readJson(SOUNDS_KEY);
  if (typeof raw !== "object" || raw === null || Array.isArray(raw)) return;
  for (const [key, st] of Object.entries(raw as Record<string, unknown>)) {
    const slot = Number(key);
    const kind = items.get(slot)?.kind;
    if (String(slot) !== key || !kind || typeof st !== "object" || st === null) continue;
    if (sceneRules.sound(kind, st as ItemSound) !== null) continue; // broken: that item starts from Init
    try {
      restoreSound(slot, st as ItemSound);
    } catch {
      // as above
    }
  }
}

function capture(name: string): Scene {
  const states: Record<string, ItemSound> = {};
  for (const slot of items.keys()) {
    const st = filled[slot]?.hook.sound();
    if (st) states[slot] = st;
  }
  return scene(name, {
    desk: { items: [...items.values()].map((it) => ({ ...it })), theme: desk.theme },
    cables: cables.get().map((c) => ({ ...c })),
    audio: audio.all.map((c) => ({ ...c })),
    output: { level: levelDb },
    states,
    transport: tempo.tempo,
  });
}
/** Put a checked scene on the desk: the items, then their sounds, then the cables. Running
 * audio keeps running: the new items start in the engine host. All or nothing: should
 * anything fail part way, the desk as it was goes back. */
function applyScene(sc: Scene): void {
  const before = capture("");
  const keys = [KEY, "desk.cables.v1", "desk.audio.v1", LEVEL_KEY, TEMPO_KEY];
  const raw = keys.map((k) => localStorage.getItem(k));
  try {
    putScene(sc);
  } catch (e) {
    putScene(before);
    // Byte for byte: a key the desk had not written stays unwritten (DK2.5a).
    keys.forEach((k, i) => (raw[i] === null ? localStorage.removeItem(k) : localStorage.setItem(k, raw[i]!)));
    throw e;
  }
}
function putScene(sc: Scene): void {
  for (const slot of [...items.keys()]) removeItem(slot);
  desk.theme = sc.desk.theme;
  deskTheme.value = sc.desk.theme;
  levelDb = sc.output.level;
  localStorage.setItem(LEVEL_KEY, JSON.stringify({ level: levelDb }));
  // A scene from before DK4.3a has no tempo: the desk keeps its own.
  if (sc.transport) tempo.set(sc.transport);
  for (const it of sc.desk.items) {
    items.set(it.slot, { ...it });
    build(it.slot);
    raise(it.slot);
    const st = sc.states[it.slot];
    if (st) restoreSound(it.slot, st);
  }
  save();
  grow();
  applyClock();
  cables.replace(sc.cables);
  audio.replace(sc.audio);
  if (sc.wireUnwired) wireUnwired();
  aimFirst();
  showAddOutput();
  applyOutput();
  meterOutput();
  if (host) for (const slot of items.keys()) {
    const m = filled[slot];
    if (m?.attach) void m.attach(host).then(() => wire(m));
  }
}
const scenesView = new ScenesView({
  capture,
  apply: applyScene,
  empty: () => scene("", { desk: { items: [], theme: desk.theme }, cables: [], audio: [], output: { level: levelDb }, states: {} }),
  rules: sceneRules,
});
add.after(scenesView.root);

// ---- The sample library (DK4.2): shared by every item; scenes refer to samples by id. ----
const library = new SampleLibrary();
const samplesView = new SamplesView(library);
scenesView.root.after(samplesView.root);

/** Put library sample `id` into sample slot `k` of the item in `slot` (its engine must
 * be running). */
async function loadSample(slot: number, k: number, id: number): Promise<void> {
  const synth = (filled[slot] as { synth?: Synth } | undefined)?.synth;
  if (!synth) throw new Error(`no running engine in slot ${slot}`);
  const s = await library.get(id);
  if (!s) throw new Error(`sample ${id} is gone`);
  await synth.setSample(k, s);
}

function wire(m: SlotModule): void {
  const i = filled.indexOf(m);
  if (i === keysSlot) aim(i);
  void host?.setCables(cables.forHost(sounding));
  sendAudio();
  applyClock();
}


/** Drag an item by its grip (pointer), or move it with the arrow keys on the grip. */
function grip(slot: number, el: HTMLElement): void {
  let last: { x: number; y: number } | undefined;
  el.addEventListener("pointerdown", (e) => {
    if (e.pointerType === "mouse" && e.button !== 0) return;
    e.preventDefault();
    el.setPointerCapture(e.pointerId);
    last = { x: e.clientX, y: e.clientY };
    el.dataset.dragging = "true";
  });
  el.addEventListener("pointermove", (e) => {
    const it = items.get(slot);
    if (!last || !it) return;
    const z = view.view.zoom;
    it.x = Math.round(it.x + (e.clientX - last.x) / z);
    it.y = Math.round(it.y + (e.clientY - last.y) / z);
    last = { x: e.clientX, y: e.clientY };
    place(slot);
    drawCables();
  });
  const end = () => {
    if (!last) return;
    last = undefined;
    delete el.dataset.dragging;
    save();
    grow();
  };
  el.addEventListener("pointerup", end);
  el.addEventListener("pointercancel", end);
  el.addEventListener("keydown", (e) => {
    const step = e.shiftKey ? 100 : 20;
    const d: Record<string, [number, number]> = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] };
    const it = items.get(slot);
    if (!d[e.key] || !it) return;
    e.preventDefault();
    it.x += d[e.key][0];
    it.y += d[e.key][1];
    place(slot);
    save();
    grow();
    drawCables();
  });
}

/** Remove asks once more on the same button: "Remove?" then removes. */
function removeButton(slot: number): HTMLButtonElement {
  const name = nameOf(slot);
  const b = button("slot-remove", "Remove", `Remove ${name}`);
  let timer = 0;
  const reset = () => {
    window.clearTimeout(timer);
    delete b.dataset.confirm;
    b.textContent = "Remove";
    b.setAttribute("aria-label", `Remove ${name}`);
  };
  b.addEventListener("click", () => {
    if (b.dataset.confirm) {
      reset();
      removeItem(slot);
      return;
    }
    b.dataset.confirm = "true";
    b.textContent = "Remove? Click again";
    b.setAttribute("aria-label", `Confirm: remove ${name} from the desk`);
    timer = window.setTimeout(reset, 4000);
  });
  b.addEventListener("blur", reset);
  return b;
}

function build(slot: number): void {
  const it = items.get(slot)!;
  const m = (filled[slot] = make(it.kind, slot));
  showValues(m);
  // A control moved by the player: sequencers recording take it as a lock (DK10.5).
  m.panel.listen((id, v) => {
    for (const r of filled) if (r instanceof RecipeModule) r.knob(slot, id, v);
  });
  const cell = document.createElement("section");
  cell.className = "slot desk-item";
  cell.dataset.slot = String(slot);
  cell.dataset.module = it.kind;
  cell.setAttribute("aria-label", nameOf(slot));
  cell.addEventListener("pointerdown", () => {
    raise(slot);
    aim(slot);
  }, { capture: true });
  cell.addEventListener("focusin", () => aim(slot));
  cells[slot] = cell;
  const head = document.createElement("div");
  head.className = "slot-head";
  const handle = button("desk-grip", "⠿", `Move ${nameOf(slot)} (drag, or arrow keys)`);
  grip(slot, handle);
  const title = document.createElement("h2");
  title.textContent = nameOf(slot);
  head.append(handle, title);
  if (midied(m)) head.append(midiSelect(slot));
  if (!(m instanceof PedalModule))
    head.append(
      themeSelect(`Theme for ${nameOf(slot)}`, it.theme, true, (v) => {
        it.theme = v;
        save();
        paint(slot);
      }),
    );
  head.append(...m.header);
  const ends = audioEnds(m);
  if (ends.length) {
    const box = document.createElement("span");
    box.className = "desk-audio-jacks";
    for (const end of ends) {
      const j = button("desk-audio-jack", end === "in" ? "IN" : "OUT", `Audio ${end} of ${nameOf(slot)}`);
      audio.bind(j, cableEnd(slot), end);
      box.append(j);
    }
    head.append(box);
  }
  const body = document.createElement("div");
  const side = () => {
    body.className = `slot-body ${it.bay === "left" ? "bay-left" : "bay-right"}`;
  };
  side();
  if (m.bay) {
    // DK8.4: the bay on either side of the panel, one click.
    const flip = button("desk-bay-side", "", "");
    const label = () => {
      const to = it.bay === "left" ? "right" : "left";
      flip.textContent = to === "left" ? "⇤ Bay" : "Bay ⇥";
      flip.setAttribute("aria-label", `Patch bay to the ${to}`);
      flip.title = `Move the patch bay to the ${to} of the panel`;
    };
    label();
    flip.addEventListener("click", () => {
      if (it.bay === "left") delete it.bay;
      else it.bay = "left";
      side();
      label();
      save();
      m.bay?.draw();
      drawCables();
    });
    head.append(flip);
  }
  if (!(m instanceof PedalModule) && m.followClock) {
    // DK8.14: on the desk clock or its own, one click (also in the top bar's Clock menu).
    const t = button("desk-clock-toggle", "⏱ Desk clock", `${nameOf(slot)} follows the desk clock`);
    t.setAttribute("aria-pressed", String(it.clock === "desk"));
    t.title = "Run on the desk's PLAY / STOP and tempo";
    t.addEventListener("click", () => setClock([slot], it.clock !== "desk"));
    head.append(t);
  }
  const x = m instanceof PedalModule ? undefined : m.extra;
  if (x) {
    // CU1.11: an item's extra view (Curdle's dish), shown or hidden, one click; kept.
    const t = button("desk-extra-toggle", x.label, `${nameOf(slot)}: show ${x.name}`);
    t.title = `Show or hide ${x.name}`;
    const show = (on: boolean) => {
      t.setAttribute("aria-pressed", String(on));
      x.show(on);
    };
    show(!!it.extra);
    t.addEventListener("click", () => {
      if (it.extra) delete it.extra;
      else it.extra = true;
      show(!!it.extra);
      save();
      drawCables();
    });
    head.append(t);
  }
  if (MANUAL_KINDS.includes(it.kind)) {
    // Its manual, in a new tab (MAN.2).
    const a = document.createElement("a");
    a.className = "slot-manual";
    a.href = `${import.meta.env.BASE_URL}manual/?m=${it.kind}`;
    a.target = "_blank";
    a.rel = "noopener";
    a.textContent = "?";
    a.title = `${kindName(it.kind)} manual`;
    a.setAttribute("aria-label", `${nameOf(slot)}: manual`);
    head.append(a);
  }
  head.append(removeButton(slot));
  body.append(m.panel.root);
  if (m.bay) body.append(m.bay.root);
  cell.append(head, body);
  surface.append(cell);
  // A placed panel is as wide as its face (a size container, invisible to max-content).
  const face = m.panel.root.querySelector<HTMLElement>(".panel-face");
  if (m.panel.root.classList.contains("placed") && face) m.panel.root.style.width = `${face.offsetWidth}px`;
  place(slot);
  paint(slot);
  requestAnimationFrame(() => {
    m.bay?.draw();
    drawCables();
  });
}

/** Place the `slots` two by two in slot order, by their measured sizes. */
function arrange(slots: number[]): void {
  const sorted = [...slots].sort((a, b) => a - b);
  const w = (k: number) => cells[sorted[k]!]?.offsetWidth ?? 0;
  const h = (k: number) => cells[sorted[k]!]?.offsetHeight ?? 0;
  const colX = Math.max(0, ...sorted.map((_, k) => (k % 2 === 0 ? w(k) : 0))) + GAP;
  let y = 0;
  for (let k = 0; k < sorted.length; k += 2) {
    for (const j of [k, k + 1]) {
      const it = items.get(sorted[j] ?? -1);
      if (!it) continue;
      it.x = j % 2 === 0 ? 0 : colX;
      it.y = y;
      place(it.slot);
    }
    y += Math.max(h(k), h(k + 1)) + GAP;
  }
  save();
}

/** Desks and scenes from before DK2.6 played an item with no audio cable out straight
 * into the mix; the desk now plays only what is wired to OUTPUT (D-200). Such a desk gets
 * a cable to OUTPUT at gain 1 (what the mix did) from each of those items, and an Output
 * item beside the others if it had none, so it sounds as before. */
function wireUnwired(): void {
  const wired = new Set(audio.all.map((c) => c.from));
  const loose = [...items.values()].filter(
    (it) => it.kind !== "input" && kindEnds(it.kind).includes("out") && !wired.has(cableEnd(it.slot)),
  );
  if (!loose.length) return;
  if (!items.has(OUT_SLOT)) {
    const all = [...items.values()];
    const x = Math.max(...all.map((it) => it.x + (cells[it.slot]?.offsetWidth ?? 0))) + GAP;
    const y = Math.min(...all.map((it) => it.y));
    items.set(OUT_SLOT, { slot: OUT_SLOT, kind: "output", x, y, midi: "off", theme: "desk" });
    build(OUT_SLOT);
    raise(OUT_SLOT);
    save();
    grow();
    showAddOutput();
    applyOutput();
  }
  audio.replace([...audio.all, ...loose.map((it) => ({ from: cableEnd(it.slot), to: OUTPUT, gain: 1 }))]);
}

/** Spread out items that overlap, once, for a desk saved before its panels grew (DK8.9):
 * top to bottom, left to right, an item moves below one it overlaps that starts above
 * it, else to the right of it, so rows and columns keep their order. */
function spread(): void {
  const placed: { it: ItemState; w: number; h: number }[] = [];
  const list = [...items.values()].sort((a, b) => a.y - b.y || a.x - b.x);
  for (const it of list) {
    const w = cells[it.slot]?.offsetWidth ?? 0;
    const h = cells[it.slot]?.offsetHeight ?? 0;
    for (let k = 0; k < 64; k++) {
      const o = placed.find((p) => it.x < p.it.x + p.w && p.it.x < it.x + w && it.y < p.it.y + p.h && p.it.y < it.y + h);
      if (!o) break;
      if (o.it.y + o.h / 2 <= it.y) it.y = o.it.y + o.h + GAP;
      else it.x = o.it.x + o.w + GAP;
    }
    placed.push({ it, w, h });
    place(it.slot);
  }
  save();
}

for (const slot of [...items.keys()].sort((a, b) => a - b)) build(slot);
applyClock();
if (grown) spread();
if (unplaced.length) arrange(unplaced);
if (unwiredHeard) {
  wireUnwired();
  save(); // as version 3, so it is wired once
}
cables.refresh();
grow();
if (unplaced.length) view.fit(rects());
loadSounds();
// The sequencers' lists, now every item's sound is back (a FERMENT's target among them).
itemsChanged();
// A saved cable into an in its item lacks (an edited or stale desk) is dropped (DK7.6).
audio.keepPorts((slot) => {
  const m = filled[slot];
  return m instanceof PedalModule ? (m.info.ports ?? 1) : 1;
});
audio.refresh();
showAddOutput();
showZoom();
showKeyboard(localStorage.getItem(KBD_KEY) === "1");
aimFirst();

start.addEventListener("click", async () => {
  if (!ctx) {
    ctx = new AudioContext({ latencyHint: "interactive" });
    master = ctx.createGain();
    master.connect(ctx.destination);
    host = await EngineHost.create(ctx, SLOTS, "silent"); // only what is wired to OUTPUT is heard (DK2.6)
    host.node.connect(master);
    // MIDI out to outside devices, timed by the browser (DK12.1).
    const sender = new DeviceSender(ctx);
    devSender = sender;
    host.onMidi = (d, n) => sender.take(d, n);
    devPorts.forEach((p, k) => sender.setPort(k, p));
    clockPortsMenu();
    // The meters read the host's output, after its limiter.
    const split = ctx.createChannelSplitter(2);
    host.node.connect(split);
    const tap = (k: number) => {
      const a = ctx!.createAnalyser();
      a.fftSize = 2048;
      split.connect(a, k);
      return a;
    };
    taps = [tap(0), tap(1)];
    applyOutput();
    meterOutput();
    connectInput();
    tempo.started();
    const c = ctx;
    c.onstatechange = () => show(c);
  }
  await ctx.resume();
  await startMidiOut();
  for (const m of filled) if (m?.attach) await m.attach(host!), wire(m);
  show(ctx);
  if (!midiStarted) {
    midiStarted = true;
    const s = await midi.start();
    midiStatus.textContent = !s.supported
      ? "MIDI: not supported in this browser"
      : s.error
        ? `MIDI: ${s.error}`
        : `MIDI: ${s.inputs.length ? s.inputs.join(", ") : "no inputs"}`;
  }
});

function show(c: AudioContext): void {
  status.textContent = `Audio: ${c.state} · ${c.sampleRate / 1000} kHz`;
  status.dataset.state = c.state;
}
window.addEventListener("pagehide", () => {
  devSender?.silenceAll();
  view.save();
  saveSounds();
});
document.addEventListener("visibilitychange", () => {
  if (document.visibilityState === "hidden") saveSounds();
});

declare global {
  interface Window {
    desk: {
      items: () => ItemState[];
      slots: (SlotModule | undefined)[];
      add: typeof addItem;
      remove: typeof removeItem;
      view: DeskView;
      rects: typeof rects;
      ctx: () => AudioContext | undefined;
      master: () => GainNode | undefined;
      /** The host's output: the mix after LEVEL and the limiter (DK2.3). */
      out: () => AudioNode | undefined;
      cables: DeskCables;
      midiIn: (data: number[]) => void;
      keys: NoteRouter;
      hostCables: () => ReturnType<DeskCables["forHost"]>;
      audio: DeskAudio;
      hostAudio: () => ReturnType<DeskAudio["forHost"]>;
      /** Put a scene on the desk, unchecked (tests: the rollback, DK2.5a). */
      applyScene: typeof applyScene;
      scenes: ScenesView;
      /** The sample library and its list (DK4.2). */
      tempo: TempoBar;
      /** The host's transport now (DK4.3a). */
      transportState: () => Promise<{ bpm: number; beat: number; running: boolean }>;
      samples: SampleLibrary;
      samplesView: SamplesView;
      loadSample: typeof loadSample;
      /** The audio cables the host plays (DK2.2 debug read). */
      hostState: () => Promise<{ from: number; to: number; gain: number }[]>;
      /** The engine host, once audio runs (tests read sequencer locks through it). */
      host: () => EngineHost | undefined;
      /** LINE UP now (DK12.4). */
      lineup: typeof lineUp;
    };
  }
}
window.desk = {
  items: () => [...items.values()].map((it) => ({ ...it })),
  slots: filled,
  add: addItem,
  remove: removeItem,
  view,
  rects,
  ctx: () => ctx,
  master: () => master,
  out: () => host?.node,
  cables,
  midiIn,
  keys: router,
  hostCables: () => cables.forHost(sounding),
  audio,
  hostAudio: () => audio.forHost(sounding),
  hostState: () => host?.audioState() ?? Promise.resolve([]),
  host: () => host,
  applyScene,
  scenes: scenesView,
  tempo,
  transportState: () => host?.transportState() ?? Promise.reject(new Error("audio is off")),
  samples: library,
  samplesView,
  loadSample,
  lineup: lineUp,
};
