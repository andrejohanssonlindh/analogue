// The rack (D-075): four slots, two by two, for one wide screen. Fill a slot with an
// instrument from MODULES; each slot is the instrument's panel and patch bay, the bays
// of the left column on their right and those of the right column on their left, so
// they face each other across the middle. One audio context and one engine host for
// every playable module; cables between slots (R2c) run across the middle (D-085).

// Every rack module passes its own instrument definition to the kit (S5.1a), so the
// page-global one (the last instrument module imported) is not used.
import { ensureIsolation } from "../kit/app/coi";
import { EngineHost } from "../kit/audio/host";
import type { JackDef } from "../kit/instrument";
import { ComputerKeyboard, KeyboardStrip, linkKeyboards } from "../kit/input/keyboard";
import { loadKeyMap } from "../kit/input/keymap";
import { handleMidi, MidiInput } from "../kit/input/midi";
import { NoteRouter } from "../kit/input/notes";
import { RackCables } from "./cables";
import { KettleModule } from "./kettle";
import { SkilletModule } from "./skillet";
import { ColanderModule } from "./colander";
import { WhiskModule } from "./whisk";
import { MODULES, byId } from "./modules";
import { PreviewModule, type SlotModule } from "./slot";
import { applyTheme, THEMES, themeById } from "./themes";
import "./rack.css";

ensureIsolation();

const SLOTS = 4;

/** A module with an engine: its own note router (MIDI and computer keys reach it). */
type Playable = KettleModule | SkilletModule | ColanderModule | WhiskModule;
const playable = (m: SlotModule | undefined): m is Playable =>
  m instanceof KettleModule || m instanceof SkilletModule || m instanceof ColanderModule || m instanceof WhiskModule;
const KEY = "rack.slots.v1";
const MIDI_KEY = "rack.midi.v1";
const KBD_KEY = "rack.keyboard.v1";
const THEME_KEY = "rack.theme.v1";
const app = document.querySelector<HTMLElement>("#app")!;

let ctx: AudioContext | undefined;
let master: GainNode | undefined;
let host: EngineHost | undefined;
let midiStarted = false;
const router = new NoteRouter();
const keyboard = new ComputerKeyboard(router);
keyboard.setMap(loadKeyMap());
keyboard.attach();

const heading = document.createElement("h1");
heading.textContent = "Rack";
const start = document.createElement("button");
start.type = "button";
start.className = "start-audio";
start.textContent = "Start audio";
const status = document.createElement("p");
status.id = "audio-status";
status.textContent = "Audio: off";
const midiStatus = document.createElement("p");
midiStatus.id = "midi-status";
midiStatus.textContent = "MIDI: starts with audio";
const kbdToggle = document.createElement("button");
kbdToggle.type = "button";
kbdToggle.className = "kbd-toggle";
kbdToggle.textContent = "Keyboard";
const help = document.createElement("p");
help.className = "help";
help.textContent =
  "Fill a slot with an instrument. Left slots have their patch bay on the right, right slots on the left. " +
  "Computer keys play the instrument marked Keys (the last one touched) while its sequencer is stopped. " +
  "Drag from a jack to a jack in another slot to patch between instruments (control voltages, clocks and gates; audio between instruments is stepped).";
const topbar = document.createElement("header");
topbar.className = "topbar";
// Themes (R4): one for the rack, and any slot may take its own ("rack" = the rack's).
const themes = (() => {
  const ok = (v: unknown, extra?: string) => typeof v === "string" && (v === extra || !!themeById(v));
  try {
    const raw = JSON.parse(localStorage.getItem(THEME_KEY) ?? "{}") as { rack?: unknown; slots?: unknown[] };
    return {
      rack: ok(raw.rack) ? (raw.rack as string) : "black",
      slots: Array.from({ length: SLOTS }, (_, i) => (ok(raw.slots?.[i], "rack") ? (raw.slots![i] as string) : "rack")),
    };
  } catch {
    return { rack: "black", slots: Array<string>(SLOTS).fill("rack") };
  }
})();
const saveThemes = () => localStorage.setItem(THEME_KEY, JSON.stringify(themes));
function themeSelect(label: string, value: string, withRack: boolean, onPick: (v: string) => void): HTMLSelectElement {
  const sel = document.createElement("select");
  sel.className = "theme-select";
  sel.setAttribute("aria-label", label);
  if (withRack) sel.add(new Option("Rack theme", "rack"));
  for (const t of THEMES) sel.add(new Option(t.name, t.id));
  sel.value = value;
  sel.addEventListener("change", () => onPick(sel.value));
  return sel;
}
function paint(slot: number): void {
  const m = filled[slot];
  if (!m) return;
  const id = themes.slots[slot] === "rack" ? themes.rack : themes.slots[slot];
  applyTheme(themeById(id) ?? THEMES[0], m.panel.root, m.bay.root);
}
const rackTheme = themeSelect("Rack theme", themes.rack, false, (v) => {
  themes.rack = v;
  saveThemes();
  for (let i = 0; i < SLOTS; i++) paint(i);
});

topbar.append(heading, start, status, midiStatus, kbdToggle, rackTheme, help);

const grid = document.createElement("div");
grid.className = "rack";
app.append(topbar, grid);

const filled: (SlotModule | undefined)[] = Array(SLOTS).fill(undefined);
const cells: HTMLElement[] = [];

// MIDI in per slot (R3): "off", "all" or a channel "1".."16" for each playable slot.
type MidiChoice = string;
const midiChoice: MidiChoice[] = (() => {
  try {
    const raw = JSON.parse(localStorage.getItem(MIDI_KEY) ?? "[]") as unknown[];
    return Array.from({ length: SLOTS }, (_, i) => {
      const v = raw[i];
      return typeof v === "string" && (v === "all" || v === "off" || /^(1[0-6]|[1-9])$/.test(v)) ? v : "off";
    });
  } catch {
    return Array<MidiChoice>(SLOTS).fill("off");
  }
})();
function midiIn(data: Uint8Array | number[]): void {
  const d = data instanceof Uint8Array ? data : Uint8Array.from(data);
  filled.forEach((m, i) => {
    const c = midiChoice[i];
    if (!playable(m) || c === "off") return;
    // A slot's MIDI IN light shows any MIDI data reaching it, every channel (D-125).
    if ("midiActivity" in m) m.midiActivity();
    handleMidi(m.router, d, c === "all" ? 0 : Number(c));
  });
}
const midi = new MidiInput();
midi.onMessage = midiIn;
midi.onUnplug = () => filled.forEach((m) => playable(m) && m.router.allOff("midi"));

function midiSelect(slot: number): HTMLSelectElement {
  const sel = document.createElement("select");
  sel.className = "slot-midi";
  sel.setAttribute("aria-label", `MIDI channel for slot ${slot + 1}`);
  const opts: [string, string][] = [
    ["off", "MIDI off"],
    ["all", "MIDI all"],
    ...Array.from({ length: 16 }, (_, k): [string, string] => [String(k + 1), `MIDI ch ${k + 1}`]),
  ];
  for (const [v, t] of opts) sel.add(new Option(t, v));
  sel.value = midiChoice[slot];
  sel.addEventListener("change", () => {
    const m = filled[slot];
    if (playable(m)) m.router.allOff("midi");
    midiChoice[slot] = sel.value;
    localStorage.setItem(MIDI_KEY, JSON.stringify(midiChoice));
  });
  return sel;
}

// The floating keyboard (R3): plays the slot marked Keys, like the computer keys.
const kbd = document.createElement("aside");
kbd.className = "rack-kbd";
kbd.setAttribute("aria-label", "Keyboard");
const kbdTarget = document.createElement("p");
kbdTarget.className = "rack-kbd-target";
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

const sounding = (slot: number) => {
  const m = filled[slot];
  return playable(m) && !!m.synth;
};
const rackCables = new RackCables(grid, {
  jacks: (slot) => filled[slot]?.jacks,
  socket: (slot, id) => cells[slot]?.querySelector<HTMLElement>(`[data-jack="${CSS.escape(id)}"]`) ?? null,
  changed: (list) => {
    for (const cell of cells) cell.querySelectorAll<HTMLElement>("[data-rack-cable]").forEach((el) => delete el.dataset.rackCable);
    for (const c of list) {
      // An input takes one plug: a rack cable replaces the slot's own cable there.
      const bay = filled[c.to]?.bay;
      if (bay && c.inp in bay.get()) bay.disconnect(c.inp);
      for (const [slot, id] of [
        [c.from, c.out],
        [c.to, c.inp],
      ] as const) {
        const el = cells[slot]?.querySelector<HTMLElement>(`[data-jack="${CSS.escape(id)}"]`);
        if (el) el.dataset.rackCable = "true";
      }
    }
    void host?.setCables(rackCables.forHost(sounding));
    // Each bay lists the rack cables on its jacks (removable there too).
    for (const m of filled) m?.bay.externalChanged();
  },
});
topbar.append(rackCables.list);

function hooks(slot: number) {
  return {
    foreignDrop: (from: JackDef, el: HTMLElement) => rackCables.dropped(slot, from, el),
    ownCables: (own: Record<string, string>) => {
      for (const inp of Object.keys(own)) rackCables.freeInput(slot, inp);
    },
    external: () => rackCables.touching(slot),
  };
}

function load(): (string | null)[] {
  try {
    const raw = JSON.parse(localStorage.getItem(KEY) ?? "[]") as unknown[];
    return Array.from({ length: SLOTS }, (_, i) => (typeof raw[i] === "string" && byId(raw[i] as string) ? (raw[i] as string) : null));
  } catch {
    return Array(SLOTS).fill(null);
  }
}
function save(): void {
  localStorage.setItem(KEY, JSON.stringify(filled.map((m) => m?.id ?? null)));
}

function make(id: string, slot: number): SlotModule {
  const info = byId(id)!;
  if (id === "kettle") return new KettleModule(slot, hooks(slot));
  if (id === "skillet") return new SkilletModule(slot, hooks(slot));
  if (id === "colander") return new ColanderModule(slot, hooks(slot));
  if (id === "whisk") return new WhiskModule(slot, hooks(slot));
  return new PreviewModule(id, info, slot, hooks(slot));
}

/** The slot the computer keys play: the playable module last touched (R3a). */
let keysSlot = -1;
function aim(slot: number): void {
  const m = filled[slot];
  if (!playable(m)) return;
  keysSlot = slot;
  cells.forEach((c, i) => (c.dataset.keys = String(i === slot)));
  router.attach(m.synth);
  kbdTarget.textContent = `Plays slot ${slot + 1}: ${byId(m.id)!.name}`;
}
function aimFirst(): void {
  const i = filled.findIndex((m) => playable(m));
  if (i >= 0) aim(i);
  else {
    keysSlot = -1;
    router.attach(undefined);
    cells.forEach((c) => (c.dataset.keys = "false"));
    kbdTarget.textContent = "No playable slot";
  }
}

function fill(slot: number, id: string | null): void {
  rackCables.freeSlot(slot);
  filled[slot]?.dispose();
  filled[slot] = id ? make(id, slot) : undefined;
  if (slot === keysSlot || keysSlot < 0) aimFirst();
  render(slot);
  save();
  const m = filled[slot];
  if (m?.attach && host) void m.attach(host).then(() => wire(m));
}

function wire(m: SlotModule): void {
  const i = filled.indexOf(m);
  if (i === keysSlot) aim(i);
  void host?.setCables(rackCables.forHost(sounding));
}

function render(slot: number): void {
  const cell = cells[slot];
  const m = filled[slot];
  const side = slot % 2 === 0 ? "left" : "right";
  cell.replaceChildren();
  cell.dataset.module = m?.id ?? "";
  const head = document.createElement("div");
  head.className = "slot-head";
  const title = document.createElement("h2");
  title.textContent = m ? byId(m.id)!.name : `Slot ${slot + 1}`;
  head.append(title);
  if (m) {
    const remove = document.createElement("button");
    remove.type = "button";
    remove.className = "slot-remove";
    remove.textContent = "Remove";
    remove.setAttribute("aria-label", `Remove ${byId(m.id)!.name} from slot ${slot + 1}`);
    remove.addEventListener("click", () => fill(slot, null));
    if (playable(m)) head.append(midiSelect(slot));
    head.append(
      themeSelect(`Theme for slot ${slot + 1}`, themes.slots[slot], true, (v) => {
        themes.slots[slot] = v;
        saveThemes();
        paint(slot);
      }),
    );
    paint(slot);
    head.append(...m.header, remove);
    const body = document.createElement("div");
    body.className = `slot-body bay-${side === "left" ? "right" : "left"}`;
    body.append(m.panel.root, m.bay.root);
    cell.append(head, body);
    requestAnimationFrame(() => {
      m.bay.draw();
      rackCables.draw();
    });
    return;
  }
  const pick = document.createElement("div");
  pick.className = "slot-pick";
  pick.setAttribute("role", "group");
  pick.setAttribute("aria-label", `Fill slot ${slot + 1}`);
  for (const info of MODULES) {
    const b = document.createElement("button");
    b.type = "button";
    b.dataset.fill = info.id;
    b.innerHTML = `<span class="pick-name"></span><span class="pick-kind"></span>`;
    b.querySelector(".pick-name")!.textContent = info.name;
    b.querySelector(".pick-kind")!.textContent = info.kind;
    b.setAttribute("aria-label", `Put ${info.name} in slot ${slot + 1}`);
    b.addEventListener("click", () => fill(slot, info.id));
    pick.append(b);
  }
  cell.append(head, pick);
}

for (let i = 0; i < SLOTS; i++) {
  const cell = document.createElement("section");
  cell.className = `slot slot-${i % 2 === 0 ? "left" : "right"}`;
  cell.dataset.slot = String(i);
  cell.setAttribute("aria-label", `Slot ${i + 1}`);
  const slotIndex = i;
  cell.addEventListener("pointerdown", () => aim(slotIndex));
  cell.addEventListener("focusin", () => aim(slotIndex));
  cells.push(cell);
  grid.append(cell);
}
const saved = load();
saved.forEach((id, i) => (filled[i] = id ? make(id, i) : undefined));
for (let i = 0; i < SLOTS; i++) render(i);
showKeyboard(localStorage.getItem(KBD_KEY) === "1");
aimFirst();
rackCables.refresh();

start.addEventListener("click", async () => {
  if (!ctx) {
    ctx = new AudioContext({ latencyHint: "interactive" });
    master = ctx.createGain();
    master.connect(ctx.destination);
    host = await EngineHost.create(ctx, SLOTS);
    host.node.connect(master);
    const c = ctx;
    c.onstatechange = () => show(c);
  }
  await ctx.resume();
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

declare global {
  interface Window {
    rack: {
      slots: (SlotModule | undefined)[];
      fill: typeof fill;
      ctx: () => AudioContext | undefined;
      master: () => GainNode | undefined;
      cables: RackCables;
      midiIn: (data: number[]) => void;
      keys: NoteRouter;
      hostCables: () => ReturnType<RackCables["forHost"]>;
    };
  }
}
window.rack = {
  slots: filled,
  fill,
  ctx: () => ctx,
  master: () => master,
  cables: rackCables,
  midiIn,
  keys: router,
  hostCables: () => rackCables.forHost(sounding),
};
