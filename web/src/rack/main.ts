// The rack (D-075): four slots, two by two, for one wide screen. Fill a slot with an
// instrument from MODULES; each slot is the instrument's panel and patch bay, the bays
// of the left column on their right and those of the right column on their left, so
// they face each other across the middle. One audio context for every playable module.
// Cables between modules come later (R2); so do MIDI and several Kettles.

import "../instruments/kettle/instrument"; // registers Kettle: its programs and engine
import { ensureIsolation } from "../kit/app/coi";
import { ComputerKeyboard } from "../kit/input/keyboard";
import { loadKeyMap } from "../kit/input/keymap";
import { NoteRouter } from "../kit/input/notes";
import { KettleModule } from "./kettle";
import { MODULES, byId } from "./modules";
import { PreviewModule, type SlotModule } from "./slot";
import "./rack.css";

ensureIsolation();

const SLOTS = 4;
const KEY = "rack.slots.v1";
const app = document.querySelector<HTMLElement>("#app")!;

let ctx: AudioContext | undefined;
let master: GainNode | undefined;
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
const help = document.createElement("p");
help.className = "help";
help.textContent =
  "Fill a slot with an instrument. Left slots have their patch bay on the right, right slots on the left. " +
  "Computer keys play the instrument marked Keys (the last one touched) while its sequencer is stopped.";
const topbar = document.createElement("header");
topbar.className = "topbar";
topbar.append(heading, start, status, help);

const grid = document.createElement("div");
grid.className = "rack";
app.append(topbar, grid);

const filled: (SlotModule | undefined)[] = Array(SLOTS).fill(undefined);
const cells: HTMLElement[] = [];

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
  return info.playable ? new KettleModule(slot) : new PreviewModule(id, info, slot);
}

/** The slot the computer keys play: the playable module last touched (R3a). */
let keysSlot = -1;
function aim(slot: number): void {
  if (!(filled[slot] instanceof KettleModule)) return;
  keysSlot = slot;
  cells.forEach((c, i) => (c.dataset.keys = String(i === slot)));
  const m = filled[slot] as KettleModule;
  router.attach(m.synth);
}
function aimFirst(): void {
  const i = filled.findIndex((m) => m instanceof KettleModule);
  if (i >= 0) aim(i);
  else {
    keysSlot = -1;
    router.attach(undefined);
    cells.forEach((c) => (c.dataset.keys = "false"));
  }
}

function fill(slot: number, id: string | null): void {
  filled[slot]?.dispose();
  filled[slot] = id ? make(id, slot) : undefined;
  if (slot === keysSlot || keysSlot < 0) aimFirst();
  render(slot);
  save();
  const m = filled[slot];
  if (m?.attach && ctx && master) void m.attach(ctx, master).then(() => wire(m));
}

function wire(m: SlotModule): void {
  const i = filled.indexOf(m);
  if (i === keysSlot) aim(i);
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
    head.append(...m.header, remove);
    const body = document.createElement("div");
    body.className = `slot-body bay-${side === "left" ? "right" : "left"}`;
    body.append(m.panel.root, m.bay.root);
    cell.append(head, body);
    requestAnimationFrame(() => m.bay.draw());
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
aimFirst();

start.addEventListener("click", async () => {
  if (!ctx) {
    ctx = new AudioContext({ latencyHint: "interactive" });
    master = ctx.createGain();
    master.connect(ctx.destination);
    const c = ctx;
    c.onstatechange = () => show(c);
  }
  await ctx.resume();
  for (const m of filled) if (m?.attach) await m.attach(ctx, master!), wire(m);
  show(ctx);
});

function show(c: AudioContext): void {
  status.textContent = `Audio: ${c.state} · ${c.sampleRate / 1000} kHz`;
  status.dataset.state = c.state;
}

declare global {
  interface Window {
    rack: { slots: (SlotModule | undefined)[]; fill: typeof fill; ctx: () => AudioContext | undefined; master: () => GainNode | undefined };
  }
}
window.rack = { slots: filled, fill, ctx: () => ctx, master: () => master };
