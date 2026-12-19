// DK11.2 (D-183): FERMENT on the desk, an algorithmic sequencer. Its knobs are a kit panel
// (the desk's look); above them the mode, what it plays, MOD's destination, DICE / UNDO and
// a strip of the notes it played. It runs in the desk host (kit/seq/gen.ts); notes come in
// from its MIDI channel, the computer keys, or a RECIPE track aimed at it.

import type { EngineHost } from "../../kit/audio/host";
import type { ControlDef, SectionDef } from "../../kit/instrument";
import { NoteRouter, type NoteSink } from "../../kit/input/notes";
import { GenClient } from "../../kit/seq/client";
import type { GenReport } from "../../kit/seq/gen-core";
import { ARP_ORDER_NAMES, GEN_MODE_NAMES, GEN_RATE_NAMES, GEN_RATES, genProgram, MOD_SOURCE_NAMES, SCALE_NAMES, type GenProgram } from "../../kit/seq/gen";
import type { Dest } from "../../kit/seq/model";
import { Panel, type Value } from "../../kit/ui/panel";
import type { SlotModule } from "../slot";
import { modulable, type DeskItem } from "../recipe/face";
import type { Resolver } from "../recipe/state";
import { noteName } from "../recipe/state";
import "./ferment.css";
import { stateHook, type ItemHook } from "../hook";

/** What FERMENT uses of the desk. */
export interface FermentEnv {
  items(): DeskItem[];
  resolver: Resolver;
  transport: { running(): boolean; toggle(): void };
  changed(): void;
}

const SECTIONS: readonly SectionDef[] = [
  { id: "time", label: "Time" },
  { id: "notes", label: "Notes" },
  { id: "feel", label: "Feel" },
  { id: "walk", label: "Walk" },
  { id: "euclid", label: "Euclid" },
  { id: "cells", label: "Cells" },
  { id: "echo", label: "Echo" },
  { id: "arp", label: "Arp" },
  { id: "mod", label: "Mod" },
];
const knob = (id: string, label: string, section: string, min: number, max: number, def: number, levels?: number, bipolar?: boolean): ControlDef => ({
  id,
  label,
  section,
  kind: "knob",
  scope: "patch",
  programmable: false,
  min,
  max,
  default: def,
  ...(levels ? { levels } : {}),
  ...(bipolar ? { bipolar } : {}),
});
const sw = (id: string, label: string, section: string, def: boolean): ControlDef => ({ id, label, section, kind: "switch", scope: "patch", programmable: false, default: def });
const D = genProgram();
export const FERMENT_CONTROLS: readonly ControlDef[] = [
  knob("rate", "Rate", "time", 0, GEN_RATES.length - 1, D.rate, GEN_RATES.length),
  knob("length", "Length", "time", 1, 32, D.length, 32),
  sw("hold", "Hold", "time", D.hold),
  knob("scale", "Scale", "notes", 0, SCALE_NAMES.length - 1, D.scale, SCALE_NAMES.length),
  knob("root", "Root", "notes", 0, 11, D.root, 12),
  knob("octave", "Octave", "notes", 0, 7, D.octave, 8),
  knob("range", "Range", "notes", 1, 4, D.range, 4),
  sw("follow", "Follow", "notes", D.follow),
  knob("density", "Density", "feel", 0, 1, D.density),
  knob("change", "Change", "feel", 0, 1, D.change),
  knob("velocity", "Velocity", "feel", 1, 127, D.vel, 127),
  knob("vel_spread", "Spread", "feel", 0, 1, D.velSpread),
  knob("gate", "Gate", "feel", 0.05, 4, D.gate),
  sw("thru", "Thru", "feel", D.thru),
  knob("spread", "Step", "walk", 1, 7, D.spread, 7),
  knob("hits_a", "Hits A", "euclid", 0, 32, D.hitsA, 33),
  knob("rot_a", "Rotate A", "euclid", 0, 31, D.rotA, 32),
  knob("hits_b", "Hits B", "euclid", 0, 32, D.hitsB, 33),
  knob("rot_b", "Rotate B", "euclid", 0, 31, D.rotB, 32),
  knob("rule", "Rule", "cells", 0, 255, D.rule, 256),
  sw("one_cell", "One cell", "cells", D.oneCell),
  knob("delay", "Delay", "echo", 1, 16, D.delay, 16),
  knob("repeats", "Repeats", "echo", 1, 8, D.repeats, 8),
  knob("interval", "Interval", "echo", -7, 7, D.interval, 15, true),
  sw("invert", "Invert", "echo", D.invert),
  knob("order", "Order", "arp", 0, ARP_ORDER_NAMES.length - 1, D.order, ARP_ORDER_NAMES.length),
  knob("octaves", "Octaves", "arp", 1, 4, D.octaves, 4),
  knob("ratchet", "Ratchet", "arp", 0, 1, D.ratchet),
  knob("mod_depth", "Depth", "mod", -1, 1, D.modDepth, undefined, true),
];
const NOTE_NAMES = ["C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B"];
const int = (v: Value) => Math.round(Number(v));
const pct = (v: number) => `${Math.round(v * 100)} %`;
/** Readouts for the stepped knobs. */
function format(c: ControlDef, v: number): string | undefined {
  switch (c.id) {
    case "rate":
      return GEN_RATE_NAMES[int(v)];
    case "scale":
      return SCALE_NAMES[int(v)];
    case "root":
      return NOTE_NAMES[int(v)];
    case "octave":
      return `${int(v)} (${NOTE_NAMES[0]}${int(v)})`;
    case "order":
      return ARP_ORDER_NAMES[int(v)];
    case "density":
    case "change":
    case "vel_spread":
    case "ratchet":
      return pct(v);
    case "mod_depth":
      return `${v > 0 ? "+" : ""}${Math.round(v * 100)} %`;
    case "gate":
      return `${v.toFixed(2)} step`;
    case "interval":
      return `${int(v) > 0 ? "+" : ""}${int(v)} deg`;
    case "length":
    case "delay":
      return `${int(v)} step${int(v) === 1 ? "" : "s"}`;
    default:
      return c.levels ? String(int(v)) : undefined;
  }
}
/** The sections each mode uses, after the common ones. */
const MODE_SECTIONS: readonly string[][] = [[], ["walk"], ["euclid"], ["cells"], ["echo"], [], ["arp"]];

export interface FermentState {
  v: 1;
  mode: number;
  /** The desk slot it plays; null none. */
  target: number | null;
  mod: { slot: number; control: string } | null;
  modSource: number;
  seed: number;
  /** Earlier seeds, for UNDO (the last is the newest). */
  seeds: number[];
  values: Record<string, number | boolean>;
}

export function fermentState(): FermentState {
  return { v: 1, mode: 0, target: null, mod: null, modSource: 0, seed: 1, seeds: [], values: Object.fromEntries(FERMENT_CONTROLS.map((c) => [c.id, c.default!])) };
}

const obj = (v: unknown): v is Record<string, unknown> => typeof v === "object" && v !== null && !Array.isArray(v);
const slotOrNull = (v: unknown) => (typeof v === "number" && Number.isInteger(v) && v >= 0 && v < 64 ? v : null);
const seedOk = (v: unknown): v is number => typeof v === "number" && Number.isInteger(v) && v >= 1 && v <= 0x7fffffff;

/** A saved or imported state, checked and repaired; a string says why it cannot be read. */
export function cleanFerment(x: unknown): FermentState | string {
  if (!obj(x) || x.v !== 1) return "not a Ferment state";
  const s = fermentState();
  if (typeof x.mode === "number" && Number.isInteger(x.mode) && x.mode >= 0 && x.mode < GEN_MODE_NAMES.length) s.mode = x.mode;
  s.target = slotOrNull(x.target);
  if (obj(x.mod) && typeof x.mod.control === "string" && slotOrNull(x.mod.slot) !== null) s.mod = { slot: x.mod.slot as number, control: x.mod.control };
  if (typeof x.modSource === "number" && Number.isInteger(x.modSource) && x.modSource >= 0 && x.modSource < MOD_SOURCE_NAMES.length) s.modSource = x.modSource;
  if (seedOk(x.seed)) s.seed = x.seed;
  if (Array.isArray(x.seeds)) s.seeds = x.seeds.filter(seedOk).slice(-32);
  if (obj(x.values))
    for (const c of FERMENT_CONTROLS) {
      const v = x.values[c.id];
      if (c.kind === "switch") {
        if (typeof v === "boolean") s.values[c.id] = v;
      } else if (typeof v === "number" && Number.isFinite(v)) s.values[c.id] = Math.min(c.max!, Math.max(c.min!, v));
    }
  return s;
}

const NO_DEST: Dest = { slot: -1, param: -1, min: 0, max: 1 };

/** The program the host plays. */
export function compileFerment(s: FermentState, z: Resolver): GenProgram {
  const v = s.values;
  const n = (id: string) => Number(v[id]);
  const b = (id: string) => v[id] === true;
  return {
    mode: s.mode,
    slot: s.target !== null && z.plays(s.target) ? (z.aim?.(s.target, null) ?? s.target) : -1,
    rate: int(n("rate")),
    length: int(n("length")),
    density: n("density"),
    change: n("change"),
    scale: int(n("scale")),
    root: int(n("root")),
    octave: int(n("octave")),
    range: int(n("range")),
    vel: int(n("velocity")),
    velSpread: n("vel_spread"),
    gate: n("gate"),
    seed: s.seed,
    hold: b("hold"),
    follow: b("follow"),
    thru: b("thru"),
    spread: int(n("spread")),
    hitsA: int(n("hits_a")),
    rotA: int(n("rot_a")),
    hitsB: int(n("hits_b")),
    rotB: int(n("rot_b")),
    rule: int(n("rule")),
    oneCell: b("one_cell"),
    delay: int(n("delay")),
    repeats: int(n("repeats")),
    interval: int(n("interval")),
    invert: b("invert"),
    order: int(n("order")),
    octaves: int(n("octaves")),
    ratchet: n("ratchet"),
    mod: (s.mod && z.dest(s.mod.slot, s.mod.control)) || NO_DEST,
    modSource: s.modSource,
    modDepth: n("mod_depth"),
  };
}

function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls = "", text = ""): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text) e.textContent = text;
  return e;
}
function btn(cls: string, text: string, label?: string, title?: string): HTMLButtonElement {
  const b = el("button", cls, text);
  b.type = "button";
  if (label) b.setAttribute("aria-label", label);
  if (title) b.title = title;
  return b;
}
function select(options: [string, string][], value: string, label: string, on: (v: string) => void): HTMLSelectElement {
  const s = el("select");
  s.setAttribute("aria-label", label);
  for (const [v, t] of options) s.add(new Option(t, v));
  s.value = value;
  s.addEventListener("change", () => on(s.value));
  return s;
}

const MODE_HELP = [
  "DRIFT: a looping melody in the scale; CHANGE rewrites a step now and then.",
  "WALK: steps up and down the scale, at most STEP degrees at a time.",
  "EUCLID: rhythm A plays the root and the fifth, rhythm B a melody; hits spread evenly.",
  "CELLS: a row of cells, a new generation each loop by RULE; live cells play, their place is the pitch.",
  "ECHO: play notes in; each comes back DELAY steps later, INTERVAL degrees higher, REPEATS times.",
  "CHAIN: play a tune in; it plays on in the same style (only the intervals and gaps it heard).",
  "ARP: hold notes (keys, MIDI or a RECIPE track); they play as an arpeggio. HOLD latches them.",
];

export class FermentModule implements SlotModule {
  private ownHook?: ItemHook;
  /** What it can do, for scenes, sequencers and SUPPER (DK14.1). */
  get hook(): ItemHook {
    return (this.ownHook ??= stateHook({ keys: () => this.input, plays: true, running: () => this.attached, state: () => this.saveState(), restore: (s) => this.restoreState(s), itemsChanged: () => this.itemsChanged(), target: () => this.state.target ?? null }));
  }
  readonly id = "ferment";
  readonly jacks = [];
  readonly panel: Panel;
  readonly header: HTMLElement[] = [];
  /** Notes from its MIDI channel and the computer keys. */
  readonly router = new NoteRouter();
  readonly input: NoteSink;
  state: FermentState = fermentState();
  private client?: GenClient;
  private host?: EngineHost;
  private report?: GenReport;
  private sendQueued = false;
  private readonly top: HTMLElement;
  private readonly modes: HTMLButtonElement[] = [];
  private readonly targetBox: HTMLElement;
  private readonly modBox: HTMLElement;
  private readonly strip: HTMLElement;
  private readonly cellsEl: HTMLElement[] = [];
  private readonly help: HTMLElement;
  private readonly status: HTMLElement;
  private playBtn!: HTMLButtonElement;
  private undoBtn!: HTMLButtonElement;
  private forgetBtn!: HTMLButtonElement;

  constructor(
    readonly slot: number,
    private readonly env: FermentEnv,
  ) {
    this.panel = new Panel({
      def: { sections: SECTIONS, controls: FERMENT_CONTROLS },
      look: "scale",
      place: false,
      format,
      onChange: (id, v) => {
        this.state.values[id] = v;
        this.changed(false);
      },
    });
    this.panel.root.classList.add("ferment-panel");
    this.top = el("div", "ferment-top");
    this.targetBox = el("div", "ferment-target");
    this.modBox = el("div", "ferment-mod");
    this.strip = el("div", "ferment-strip");
    this.strip.setAttribute("aria-label", "Notes played, a box a step");
    this.strip.setAttribute("role", "img");
    this.help = el("p", "ferment-help");
    this.status = el("span", "ferment-status");
    this.status.setAttribute("aria-live", "polite");
    this.buildTop();
    for (let i = 0; i < 32; i++) {
      const c = el("span", "ferment-cell");
      this.cellsEl.push(c);
      this.strip.append(c);
    }
    const head = el("div", "ferment");
    head.setAttribute("role", "group");
    head.setAttribute("aria-label", "Ferment sequencer");
    head.append(this.top, this.targetBox, this.strip, this.help);
    this.panel.root.prepend(head);
    this.panel.root.append(this.modBox);
    this.input = {
      noteOn: (n, v) => this.client?.input(n, v),
      noteOff: (n) => this.client?.input(n, 0),
      set: () => {},
    };
    this.router.attach(this.input);
    this.restoreState(this.state);
  }

  private buildTop(): void {
    this.playBtn = btn("ferment-play", "▶", "Play or stop the desk", "PLAY / STOP: the desk's transport");
    this.playBtn.addEventListener("click", () => this.env.transport.toggle());
    const modes = el("div", "ferment-modes");
    modes.setAttribute("role", "radiogroup");
    modes.setAttribute("aria-label", "Mode");
    GEN_MODE_NAMES.forEach((name, i) => {
      const b = btn("ferment-mode", name);
      b.setAttribute("role", "radio");
      b.title = MODE_HELP[i];
      b.addEventListener("click", () => {
        this.state.mode = i;
        this.changed();
      });
      this.modes.push(b);
      modes.append(b);
    });
    const dice = btn("ferment-dice", "DICE", "Dice: a new seed", "DICE: a new seed (new notes, same settings)");
    dice.addEventListener("click", () => this.dice());
    this.undoBtn = btn("ferment-undo", "UNDO", "Undo: the seed before", "UNDO: back to the seed before the last DICE");
    this.undoBtn.addEventListener("click", () => this.undo());
    this.forgetBtn = btn("ferment-forget", "FORGET", "Forget what CHAIN learnt", "FORGET: CHAIN starts learning again");
    this.forgetBtn.addEventListener("click", () => this.client?.forget());
    this.top.append(this.playBtn, modes, dice, this.undoBtn, this.forgetBtn, this.status);
  }

  /** A new seed; the old one kept for UNDO. Seeded too: the next seed comes from the last. */
  dice(): void {
    const s = this.state;
    s.seeds.push(s.seed);
    if (s.seeds.length > 32) s.seeds.shift();
    let x = (Math.imul(s.seed ^ 0x9e3779b9, 0x85ebca6b) ^ (s.seeds.length * 0x27d4eb2d)) >>> 0;
    x = (x % 0x7ffffffe) + 1;
    s.seed = x === s.seed ? (x % 0x7ffffffe) + 1 : x;
    this.changed();
  }

  undo(): void {
    const prev = this.state.seeds.pop();
    if (prev === undefined) return;
    this.state.seed = prev;
    this.changed();
  }

  /** The program the host plays, from the state now. */
  program(): GenProgram {
    return compileFerment(this.state, this.env.resolver);
  }

  get position(): GenReport | undefined {
    return this.report;
  }

  /** Taken by the host and attached (a RECIPE track can aim at it). */
  get attached(): boolean {
    return !!this.client;
  }

  private changed(redraw = true): void {
    if (redraw) this.render();
    this.send();
    this.env.changed();
  }

  send(): void {
    if (this.sendQueued) return;
    this.sendQueued = true;
    queueMicrotask(() => {
      this.sendQueued = false;
      this.client?.program(this.program());
    });
  }

  saveState(): FermentState {
    this.state.values = Object.fromEntries(this.panel.values());
    return JSON.parse(JSON.stringify(this.state)) as FermentState;
  }

  restoreState(x: unknown): void {
    const r = cleanFerment(x);
    if (typeof r === "string") return;
    this.state = r;
    for (const [id, v] of Object.entries(r.values)) this.panel.set(id, v);
    this.changed();
  }

  itemsChanged(): void {
    const slots = new Set(this.env.items().map((i) => i.slot));
    if (this.state.target !== null && !slots.has(this.state.target)) this.state.target = null;
    if (this.state.mod && !slots.has(this.state.mod.slot)) this.state.mod = null;
    this.render();
    this.send();
  }

  async attach(host: EngineHost): Promise<void> {
    if (this.host === host && this.client) return;
    this.host = host;
    this.client = await GenClient.create(host, this.slot);
    this.client.onReport = (r) => this.onReport(r);
    this.send();
  }

  async synced(): Promise<void> {
    await new Promise((r) => queueMicrotask(() => r(undefined)));
    await this.client?.sync();
  }

  dispose(): void {
    void this.client?.dispose();
    this.client = undefined;
    this.router.allOff();
  }

  private onReport(r: GenReport): void {
    this.report = r;
    this.showPlay();
  }

  // ---- Drawing. ----

  render(): void {
    const s = this.state;
    this.modes.forEach((b, i) => b.setAttribute("aria-checked", String(i === s.mode)));
    const use = new Set(["time", "notes", "feel", "mod", ...MODE_SECTIONS[s.mode]]);
    for (const sec of SECTIONS) {
      const e = this.panel.root.querySelector<HTMLElement>(`.panel-section[data-section="${sec.id}"]`);
      if (e) e.hidden = !use.has(sec.id);
    }
    this.undoBtn.disabled = !s.seeds.length;
    this.forgetBtn.hidden = s.mode !== 5;
    this.help.textContent = MODE_HELP[s.mode];
    this.renderTarget();
    this.renderMod();
    this.showPlay();
  }

  private renderTarget(): void {
    const items = this.env.items().filter((i) => i.notes && i.slot !== this.slot);
    const t = select(
      [["", "— none —"], ...items.map((i): [string, string] => [String(i.slot), i.name])],
      this.state.target === null ? "" : String(this.state.target),
      "Ferment plays",
      (v) => {
        this.state.target = v === "" ? null : Number(v);
        this.changed();
      },
    );
    const label = el("label", "ferment-field");
    label.append(el("span", "ferment-field-name", "Plays"), t);
    this.targetBox.replaceChildren(label);
    if (!items.length) this.targetBox.append(el("span", "ferment-note", "Add an instrument to the desk to hear Ferment."));
  }

  private renderMod(): void {
    const items = this.env.items().filter((i) => i.slot !== this.slot && i.controls.some(modulable));
    const m = this.state.mod;
    const item = select(
      [["", "— off —"], ...items.map((i): [string, string] => [String(i.slot), i.name])],
      m ? String(m.slot) : "",
      "Mod: item",
      (v) => {
        if (v === "") this.state.mod = null;
        else {
          const slot = Number(v);
          const c = items.find((i) => i.slot === slot)?.controls.find(modulable);
          this.state.mod = { slot, control: c?.id ?? "" };
        }
        this.changed();
      },
    );
    const parts: HTMLElement[] = [el("span", "ferment-field-name", "Mod to"), item];
    if (m) {
      const cs = items.find((i) => i.slot === m.slot)?.controls.filter(modulable) ?? [];
      const control = select(
        cs.map((c): [string, string] => [c.id, c.label]),
        m.control,
        "Mod: control",
        (v) => {
          m.control = v;
          this.changed();
        },
      );
      const source = select(
        MOD_SOURCE_NAMES.map((n, i): [string, string] => [String(i), n]),
        String(this.state.modSource),
        "Mod: source",
        (v) => {
          this.state.modSource = Number(v);
          this.changed();
        },
      );
      parts.push(control, el("span", "ferment-field-name", "from"), source);
    }
    this.modBox.replaceChildren(...parts);
    this.modBox.setAttribute("role", "group");
    this.modBox.setAttribute("aria-label", "Mod");
  }

  private showPlay(): void {
    const r = this.report;
    const running = !!r?.running;
    this.playBtn.textContent = running ? "■" : "▶";
    this.playBtn.setAttribute("aria-pressed", String(running));
    const len = Math.round(Number(this.state.values.length));
    for (let i = 0; i < this.cellsEl.length; i++) {
      const c = this.cellsEl[i];
      c.hidden = i >= len;
      const n = r?.recent[i] ?? -1;
      c.textContent = n >= 0 ? noteName(n) : "";
      c.classList.toggle("on", n >= 0);
      c.classList.toggle("now", running && r!.step === i);
    }
    const st = this.state.mode === 5 ? `${r?.learnt ?? 0} intervals learnt` : this.state.mode === 6 ? `${r?.held ?? 0} notes held` : "";
    this.status.textContent = st;
  }
}
