// DK14.4 (D-202): SUPPER on the desk, the song arranger. A song is sections (what changes
// at a section's first beat: sounds taken from the desk, stored programs, mutes, RECIPE
// patterns, any control set, pressed or ramped, the tempo) played through a list of entries
// (SONG) or launched by hand (LIVE). It reaches items only through their hooks (hook.ts):
// the page compiles the song into host operations (kit/seq/song.ts) whenever the song or
// the desk changes, the host applies them on the beat, and when a section starts the page
// shows the new sounds (reflect) and does what only it can (a sequencer's own state, a
// RECIPE pattern on its face, an item's mute mark).

import type { EngineHost } from "../../kit/audio/host";
import type { NoteSink } from "../../kit/input/notes";
import { NoteRouter } from "../../kit/input/notes";
import { SongClient } from "../../kit/seq/client";
import { MAX_RAMPS, NEXT, SongOp, STOP, type SongPlace, type SongProgram, type SongRamp, type SongSection, type SongStep } from "../../kit/seq/song";
import type { SongReport } from "../../kit/seq/song-core";
import { Panel } from "../../kit/ui/panel";
import { stateHook, type ItemHook } from "../hook";
import type { ItemSound } from "../scenes";
import type { SlotModule } from "../slot";
import "./supper.css";

/** What a section does to an item at its start. */
export type ChangeKind = "sound" | "program" | "mute" | "unmute" | "cue" | "set" | "press" | "ramp" | "pc" | "scene";

export interface SupperChange {
  slot: number;
  kind: ChangeKind;
  /** "sound": the item's whole sound, taken from the desk. */
  sound?: ItemSound;
  /** "program": a stored program's id (a link: editing the program changes the song). */
  program?: string;
  /** "set", "press", "ramp": the control. */
  control?: string;
  /** "set": the value; "cue": the pattern (0-based); "pc": the program number; "ramp": from. */
  value?: number;
  /** "scene": a stored desk scene loaded first (the desk stops, changes, starts again). */
  scene?: string;
  /** "ramp": to, over `bars` (0: the section), shaped by `curve` (−2..2, 0 straight). */
  to?: number;
  bars?: number;
  curve?: number;
}

export interface SupperSection {
  name: string;
  /** Its colour (an index into COLOURS). */
  colour: number;
  bars: number;
  changes: SupperChange[];
  /** The tempo at its start (0 keeps it), one it moves to (0 none) over `tempoBars`. */
  tempo: number;
  tempoTo: number;
  tempoBars: number;
}

export interface SupperEntry {
  section: number;
  repeats: number;
  /** NEXT, STOP or an entry's index. */
  next: number;
  once: boolean;
}

export type Quantize = "bar" | "beat" | "end" | "now";

export interface SupperState {
  v: 1;
  mode: "song" | "live";
  beatsPerBar: number;
  quantize: Quantize;
  loop: boolean;
  /** SONG: the entry START plays first; LIVE: the section. */
  start: number;
  sections: SupperSection[];
  entries: SupperEntry[];
}

export const MAX_SECTIONS = 32;
export const MAX_ENTRIES = 128;
const MAX_CHANGES = 256;
export const COLOURS = ["#d9822b", "#3f8f6b", "#4a6fb5", "#a8516e", "#8c7a2e", "#6b5aa6", "#2e8a99", "#b0493c"];
const KINDS: ChangeKind[] = ["sound", "program", "mute", "unmute", "cue", "set", "press", "ramp", "pc", "scene"];
const QUANTIZE: Quantize[] = ["bar", "beat", "end", "now"];

export function section(name: string, colour = 0): SupperSection {
  return { name, colour, bars: 4, changes: [], tempo: 0, tempoTo: 0, tempoBars: 0 };
}

export function supperState(): SupperState {
  return {
    v: 1,
    mode: "song",
    beatsPerBar: 4,
    quantize: "bar",
    loop: false,
    start: 0,
    sections: [section("A", 0), section("B", 1)],
    entries: [
      { section: 0, repeats: 1, next: NEXT, once: false },
      { section: 1, repeats: 1, next: NEXT, once: false },
    ],
  };
}

const isObj = (x: unknown): x is Record<string, unknown> => typeof x === "object" && x !== null && !Array.isArray(x);
const isInt = (x: unknown, lo: number, hi: number): x is number => typeof x === "number" && Number.isInteger(x) && x >= lo && x <= hi;
const isNum = (x: unknown): x is number => typeof x === "number" && Number.isFinite(x);

/** A saved song, checked (a string says what is wrong). Sounds inside are checked by the
 * desk when a section applies them (as a scene's are). */
export function cleanSupper(x: unknown): SupperState | string {
  if (!isObj(x) || x.v !== 1) return "not a song";
  if (x.mode !== "song" && x.mode !== "live") return "unknown mode";
  if (!isInt(x.beatsPerBar, 1, 16)) return "beats a bar must be 1–16";
  if (!QUANTIZE.includes(x.quantize as Quantize)) return "unknown quantize";
  if (typeof x.loop !== "boolean") return "broken loop";
  if (!Array.isArray(x.sections) || x.sections.length < 1 || x.sections.length > MAX_SECTIONS) return "1–32 sections";
  if (!Array.isArray(x.entries) || x.entries.length > MAX_ENTRIES) return "too many entries";
  const nS = x.sections.length;
  const nE = x.entries.length;
  const sections: SupperSection[] = [];
  for (const s of x.sections as unknown[]) {
    if (!isObj(s) || typeof s.name !== "string" || s.name.length > 40) return "a broken section";
    if (!isInt(s.colour, 0, COLOURS.length - 1) || !isInt(s.bars, 1, 64)) return "a broken section";
    if (!isNum(s.tempo) || !isNum(s.tempoTo) || !isInt(s.tempoBars, 0, 64)) return "a broken section tempo";
    if ((s.tempo !== 0 && (s.tempo < 20 || s.tempo > 300)) || (s.tempoTo !== 0 && (s.tempoTo < 20 || s.tempoTo > 300))) return "a tempo out of 20–300";
    if (!Array.isArray(s.changes) || s.changes.length > MAX_CHANGES) return "a section's changes are broken";
    if ((s.changes as { kind?: unknown }[]).filter((c) => isObj(c) && c.kind === "ramp").length > MAX_RAMPS) return `more than ${MAX_RAMPS} ramps in a section`;
    const changes: SupperChange[] = [];
    for (const c of s.changes as unknown[]) {
      if (!isObj(c) || !isInt(c.slot, 0, 63) || !KINDS.includes(c.kind as ChangeKind)) return "a broken change";
      const k = c.kind as ChangeKind;
      if (k === "sound" && !isObj(c.sound)) return "a change without its sound";
      if (k === "program" && typeof c.program !== "string") return "a change without its program";
      if ((k === "set" || k === "press" || k === "ramp") && typeof c.control !== "string") return "a change without its control";
      if ((k === "set" || k === "ramp") && !isNum(c.value)) return "a change without its value";
      if (k === "cue" && !isInt(c.value, 0, 63)) return "a broken pattern";
      if (k === "pc" && !isInt(c.value, 0, 127)) return "a broken program number";
      if (k === "scene" && (typeof c.scene !== "string" || !c.scene)) return "a change without its scene";
      if (k === "ramp" && (!isNum(c.to) || !isInt(c.bars ?? 0, 0, 64) || !isNum(c.curve ?? 0) || Math.abs((c.curve as number | undefined) ?? 0) > 2)) return "a broken ramp";
      changes.push(c as unknown as SupperChange);
    }
    sections.push({ name: s.name, colour: s.colour, bars: s.bars, changes, tempo: s.tempo, tempoTo: s.tempoTo, tempoBars: s.tempoBars });
  }
  const entries: SupperEntry[] = [];
  for (const e of x.entries as unknown[]) {
    if (!isObj(e) || !isInt(e.section, 0, nS - 1) || !isInt(e.repeats, 1, 64) || typeof e.once !== "boolean") return "a broken entry";
    if (!isInt(e.next, STOP, nE - 1)) return "an entry goes nowhere";
    entries.push({ section: e.section, repeats: e.repeats, next: e.next, once: e.once });
  }
  const start = x.start;
  if (!isInt(start, 0, Math.max(0, x.mode === "live" ? nS - 1 : nE - 1))) return "a broken start";
  return { v: 1, mode: x.mode, beatsPerBar: x.beatsPerBar, quantize: x.quantize as Quantize, loop: x.loop, start, sections, entries };
}

/** An item SUPPER can change. */
export interface SupperItem {
  slot: number;
  name: string;
  hook: ItemHook;
}

/** What the page does when a section starts: show sounds the host applied, put back those
 * only the page can, cue a pattern on its face, mark a mute. */
export type PageOp =
  | { what: "reflect"; slot: number; sound: ItemSound }
  | { what: "restore"; slot: number; sound: ItemSound }
  | { what: "cue"; slot: number; pattern: number }
  | { what: "mute"; slot: number; on: boolean }
  /** A desk scene first: the rest waits for it (they apply on the new desk). */
  | { what: "scene"; name: string };

/** Host engine slots (a mute reaches only these). */
const ENGINE_SLOTS = 16;

/** The song as the host plays it, and per section what the page does at its start. With no
 * engine running (audio off) every sound is the page's. */
export function compileSupper(s: SupperState, items: SupperItem[]): { program: SongProgram; page: PageOp[][] } {
  const by = new Map(items.map((it) => [it.slot, it.hook]));
  const bpb = s.beatsPerBar;
  const page: PageOp[][] = [];
  const sections: SongSection[] = s.sections.map((sec) => {
    const ops: SongStep[] = [];
    const ramps: SongRamp[] = [];
    const todo: PageOp[] = [];
    const sound = (slot: number, h: ItemHook, st: ItemSound) => {
      let e;
      try {
        e = h.compile?.(st);
      } catch {
        return; // a broken patch: the section leaves the item as it is
      }
      if (!e) {
        todo.push({ what: "restore", slot, sound: st });
        return;
      }
      for (const [a, b] of e.sets) ops.push({ op: SongOp.Set, slot, a, b });
      for (const [a, b] of e.cables) ops.push({ op: SongOp.Cable, slot, a, b });
      for (const d of e.data) ops.push({ op: SongOp.Data, slot, a: d.k, b: 0, values: Float32Array.from(d.values) });
      todo.push({ what: "reflect", slot, sound: st });
    };
    const scene = sec.changes.find((c) => c.kind === "scene");
    if (scene?.scene) todo.push({ what: "scene", name: scene.scene });
    for (const c of sec.changes) {
      const h = by.get(c.slot);
      if (!h || c.kind === "scene") continue;
      switch (c.kind) {
        case "sound":
          if (c.sound) sound(c.slot, h, c.sound);
          break;
        case "program": {
          const st = c.program === undefined ? undefined : h.program?.(c.program);
          if (st) sound(c.slot, h, st);
          break;
        }
        case "mute":
        case "unmute":
          if (c.slot < ENGINE_SLOTS && h.running()) ops.push({ op: SongOp.Mute, slot: c.slot, a: 0, b: c.kind === "mute" ? 1 : 0 });
          todo.push({ what: "mute", slot: c.slot, on: c.kind === "mute" });
          break;
        case "cue":
          ops.push({ op: SongOp.Cue, slot: c.slot, a: c.value ?? 0, b: 0 });
          todo.push({ what: "cue", slot: c.slot, pattern: c.value ?? 0 });
          break;
        case "set": {
          const d = h.dest(c.control ?? "");
          if (d) ops.push({ op: SongOp.Set, slot: d.slot, a: d.param, b: c.value ?? 0 });
          const flag = h.controls().find((x) => x.id === c.control);
          const v = flag && (flag.kind === "switch" || typeof flag.default === "boolean") ? (c.value ?? 0) !== 0 : (c.value ?? 0);
          todo.push({ what: d ? "reflect" : "restore", slot: c.slot, sound: { values: { [c.control ?? ""]: v } } });
          break;
        }
        case "press": {
          const d = h.dest(c.control ?? "");
          if (d) ops.push({ op: SongOp.Action, slot: d.slot, a: d.param, b: 0 });
          break;
        }
        case "ramp": {
          const d = h.dest(c.control ?? "");
          if (d) ramps.push({ slot: d.slot, param: d.param, from: c.value ?? 0, to: c.to ?? 0, beats: (c.bars || sec.bars) * bpb, curve: c.curve ?? 0 });
          break;
        }
        case "pc":
          ops.push({ op: SongOp.Program, slot: h.aim?.(null) ?? c.slot, a: c.value ?? 0, b: 0 });
          break;
      }
    }
    page.push(todo);
    return { beats: sec.bars * bpb, ops, ramps, tempo: sec.tempo, tempoTo: sec.tempoTo, tempoBeats: (sec.tempoBars || sec.bars) * bpb };
  });
  const quantize = s.quantize === "bar" ? bpb : s.quantize === "beat" ? 1 : s.quantize === "end" ? -1 : 0;
  const program: SongProgram = {
    sections,
    entries: s.mode === "live" ? [] : s.entries.map((e) => ({ ...e })),
    live: s.mode === "live",
    start: s.start,
    loop: s.loop,
    quantize,
  };
  return { program, page };
}

/** What SUPPER uses of the desk. */
export interface SupperEnv {
  /** The items it can change (not itself, Output or Input). */
  items(): SupperItem[];
  transport: { running(): boolean };
  /** A song set the tempo: show it. */
  tempo(bpm: number): void;
  /** An item muted or let sound (its mark on the desk). */
  muted(slot: number, on: boolean): void;
  /** SUPPER's song changed (save it). */
  changed(): void;
  /** The transport: started or stopped. */
  play(on: boolean): void;
  /** The stored desk scenes. */
  scenes(): Promise<string[]>;
  /** Load scene `name` with SUPPER kept on the desk (its song as it is now); resolves with
   * the SUPPER now on the desk once every item runs, or undefined (gone or broken). */
  loadScene(name: string): Promise<SupperModule | undefined>;
}

/** A song file (Export / Import). */
export const SONG_FORMAT = "analogue-supper-song";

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
function select(label: string, options: [string, string][], value: string, onChange: (v: string) => void): HTMLSelectElement {
  const s = el("select", "supper-select");
  s.setAttribute("aria-label", label);
  for (const [v, t] of options) s.add(new Option(t, v));
  s.value = value;
  s.addEventListener("change", () => onChange(s.value));
  return s;
}
function number(label: string, value: number, lo: number, hi: number, onChange: (v: number) => void, step = 1): HTMLInputElement {
  const i = el("input", "supper-num");
  i.type = "number";
  i.min = String(lo);
  i.max = String(hi);
  i.step = String(step);
  i.value = String(value);
  i.setAttribute("aria-label", label);
  i.addEventListener("change", () => {
    const v = Number(i.value);
    if (!Number.isFinite(v)) return;
    const c = Math.min(hi, Math.max(lo, step === 1 ? Math.round(v) : v));
    i.value = String(c);
    onChange(c);
  });
  return i;
}

export class SupperModule implements SlotModule {
  readonly id = "supper";
  readonly jacks = [];
  readonly panel: Panel;
  readonly header: HTMLElement[] = [];
  /** Notes from its MIDI channel and the computer keys launch sections (C3 = the first). */
  readonly router = new NoteRouter();
  readonly input: NoteSink;
  state: SupperState = supperState();
  private client?: SongClient;
  private host?: EngineHost;
  private report?: SongReport;
  /** Where the playing song is in the next program sent (an edit while playing, DK14.9). */
  private place?: SongPlace;
  private compiled: PageOp[][] = [];
  private lastStarted = 0;
  private sendQueued = false;
  /** The section whose changes are open, or −1. */
  open = -1;
  /** A section whose scene was just loaded (its start again does not load it twice). */
  private sceneDone = -1;
  /** A scene is loading: launches wait. */
  private loading = false;
  private readonly fileIn: HTMLInputElement;
  private readonly root: HTMLElement;
  private readonly status: HTMLElement;
  private readonly sectionsBox: HTMLElement;
  private readonly songBox: HTMLElement;
  private readonly modeSel: HTMLSelectElement;
  private readonly bpbIn: HTMLInputElement;
  private readonly quantSel: HTMLSelectElement;
  private readonly loopBtn: HTMLButtonElement;
  private ownHook?: ItemHook;

  get hook(): ItemHook {
    return (this.ownHook ??= stateHook({
      keys: () => this.input,
      plays: false,
      running: () => !!this.client,
      state: () => this.saveState(),
      restore: (s) => this.restoreState(s),
      itemsChanged: () => this.itemsChanged(),
    }));
  }

  constructor(
    readonly slot: number,
    private readonly env: SupperEnv,
  ) {
    this.panel = new Panel({ def: { sections: [], controls: [] }, look: "scale", place: false });
    this.panel.root.classList.add("supper-panel");
    this.root = el("div", "supper");
    this.root.setAttribute("role", "group");
    this.root.setAttribute("aria-label", "Supper song arranger");

    const top = el("div", "supper-top");
    this.modeSel = select(
      "Supper mode",
      [
        ["song", "SONG"],
        ["live", "LIVE"],
      ],
      "song",
      (v) => {
        this.state.mode = v === "live" ? "live" : "song";
        this.state.start = 0;
        this.changed();
      },
    );
    this.modeSel.title = "SONG: ▶ plays the song's entries in turn. LIVE: ▶ plays a section until another is launched";
    this.bpbIn = number("Beats a bar", 4, 1, 16, (v) => {
      this.state.beatsPerBar = v;
      this.changed();
    });
    this.quantSel = select(
      "Launches wait for",
      [
        ["bar", "Next bar"],
        ["beat", "Next beat"],
        ["end", "Section end"],
        ["now", "At once"],
      ],
      "bar",
      (v) => {
        this.state.quantize = v as Quantize;
        this.changed();
      },
    );
    this.quantSel.title = "When a launched section (LIVE) or a picked entry (SONG) starts while playing";
    this.loopBtn = btn("supper-loop", "LOOP", "Loop the song", "LOOP: after the last entry the song starts again (else the desk stops)");
    this.loopBtn.addEventListener("click", () => {
      this.state.loop = !this.state.loop;
      this.changed();
    });
    const bpbLabel = el("label", "supper-field");
    bpbLabel.append(el("span", "supper-field-name", "Beats a bar"), this.bpbIn);
    const qLabel = el("label", "supper-field");
    qLabel.append(el("span", "supper-field-name", "Launch"), this.quantSel);
    const exp = btn("supper-file", "Export", "Export the song", "Save the song as a file (its sections, changes and entries)");
    exp.addEventListener("click", () => this.exportFile());
    const imp = btn("supper-file", "Import", "Import a song", "Load a song file: it replaces this song");
    this.fileIn = el("input");
    this.fileIn.type = "file";
    this.fileIn.accept = ".json,application/json";
    this.fileIn.hidden = true;
    this.fileIn.setAttribute("aria-label", "Song file");
    imp.addEventListener("click", () => this.fileIn.click());
    this.fileIn.addEventListener("change", () => {
      const f = this.fileIn.files?.[0];
      this.fileIn.value = "";
      if (f) void f.text().then((t) => this.importText(t));
    });
    top.append(this.modeSel, bpbLabel, qLabel, this.loopBtn, exp, imp, this.fileIn);
    this.status = el("p", "supper-status");
    this.status.setAttribute("aria-live", "polite");

    const sTitle = el("h3", "supper-sub", "Sections");
    this.sectionsBox = el("div", "supper-sections");
    this.sectionsBox.setAttribute("role", "group");
    this.sectionsBox.setAttribute("aria-label", "Sections");
    const addSec = btn("supper-add", "+ Section", "Add a section", "A new section: then Take sets it to the desk's sounds now");
    addSec.addEventListener("click", () => {
      if (this.state.sections.length >= MAX_SECTIONS) return;
      const n = this.state.sections.length;
      this.state.sections.push(section(String.fromCharCode(65 + (n % 26)), n % COLOURS.length));
      this.open = n;
      this.changed();
    });
    const songTitle = el("h3", "supper-sub", "Song");
    this.songBox = el("div", "supper-song");
    this.songBox.setAttribute("role", "group");
    this.songBox.setAttribute("aria-label", "Song");
    const addEntry = btn("supper-add", "+ Entry", "Add an entry", "Plays a section after the others");
    addEntry.addEventListener("click", () => {
      if (this.state.entries.length >= MAX_ENTRIES) return;
      this.state.entries.push({ section: 0, repeats: 1, next: NEXT, once: false });
      this.changed();
    });
    const songWrap = el("div", "supper-song-wrap");
    songWrap.append(songTitle, this.songBox, addEntry);
    this.root.append(top, this.status, sTitle, this.sectionsBox, addSec, songWrap);
    this.panel.root.prepend(this.root);

    this.input = {
      // A note launches a section: C3 (48) the first, up by semitones; LIVE or stopped.
      noteOn: (n) => {
        const k = n - 48;
        if (k >= 0 && k < this.state.sections.length) this.play(k);
      },
      noteOff: () => {},
      set: () => {},
      midi: (status, a) => {
        // A program change n plays section n + 1.
        if ((status & 0xf0) === 0xc0 && a < this.state.sections.length) this.play(a);
      },
    };
    this.router.attach(this.input);
    this.render();
  }

  // ---- The song. ----

  private changed(redraw = true): void {
    if (redraw) this.render();
    this.send();
    this.env.changed();
  }

  /** Compile and post the song (once per task, however many changes). */
  send(): void {
    if (this.sendQueued) return;
    this.sendQueued = true;
    queueMicrotask(() => {
      this.sendQueued = false;
      const c = compileSupper(this.state, this.env.items());
      this.compiled = c.page;
      this.client?.program(c.program, this.place);
      this.place = undefined;
    });
  }

  /** The song the host would play now (tests). */
  program(): SongProgram {
    return compileSupper(this.state, this.env.items()).program;
  }

  /** Take section `i`'s sounds from the desk now: every item, or only `slots`. Its other
   * changes for those items stay; their sounds are replaced. */
  take(i: number, slots?: number[]): void {
    const sec = this.state.sections[i];
    if (!sec) return;
    const picked = this.env.items().filter((it) => !slots || slots.includes(it.slot));
    const taken = new Set<number>();
    for (const it of picked) {
      const sound = it.hook.sound();
      if (!sound) continue;
      taken.add(it.slot);
      const at = sec.changes.findIndex((c) => c.kind === "sound" && c.slot === it.slot);
      const c: SupperChange = { slot: it.slot, kind: "sound", sound: JSON.parse(JSON.stringify(sound)) as ItemSound };
      if (at >= 0) sec.changes[at] = c;
      else sec.changes.push(c);
    }
    this.status.textContent = taken.size ? `${sec.name}: took ${taken.size} sound${taken.size === 1 ? "" : "s"} from the desk.` : `${sec.name}: nothing on the desk to take.`;
    this.changed();
  }

  /** Section `i` from the face, a note or a program change: launched (LIVE, playing), the
   * song from its first entry of it (SONG, playing), or applied at once (stopped). */
  play(i: number): void {
    if (i < 0 || i >= this.state.sections.length) return;
    if (!this.env.transport.running()) {
      this.applyNow(i);
      return;
    }
    if (this.state.mode === "live") this.client?.launch(i);
    else {
      const e = this.state.entries.findIndex((x) => x.section === i);
      if (e >= 0) this.client?.jump(e);
      else this.client?.launch(i);
    }
  }

  /** Section `i` heard at once (stopped): through the host when audio runs, else the page.
   * A section with a scene loads it first. */
  applyNow(i: number): void {
    const scene = this.state.sections[i]?.changes.find((c) => c.kind === "scene")?.scene;
    if (scene && this.sceneDone !== i) {
      void this.loadScene(scene, i, false);
      return;
    }
    this.sceneDone = -1;
    if (this.client) {
      this.client.apply(i);
      return;
    }
    // No audio: the page puts every change of the section back itself.
    const c = compileSupper(this.state, this.env.items());
    this.pageApply(c.page[i] ?? [], true);
    this.status.textContent = `${this.state.sections[i].name} applied.`;
  }

  /** SONG: entry `e` next (playing) or where START begins (stopped). */
  jump(e: number): void {
    if (e < 0 || e >= this.state.entries.length) return;
    if (!this.env.transport.running()) {
      this.state.start = e;
      this.changed();
      return;
    }
    this.client?.jump(e);
  }

  /** The page's part of a section that started (`all`: nothing went through the host). */
  private pageApply(ops: PageOp[], all = false): void {
    const by = new Map(this.env.items().map((it) => [it.slot, it.hook]));
    for (const o of ops) {
      if (o.what === "scene") continue;
      const h = by.get(o.slot);
      if (!h) continue;
      try {
        if (o.what === "reflect" && !all) h.reflect ? h.reflect(o.sound) : h.restore(o.sound);
        else if (o.what === "reflect" || o.what === "restore") h.restore(o.sound);
        else if (o.what === "cue") h.patterns?.cue(o.pattern);
        else this.env.muted(o.slot, o.on);
      } catch {
        // a sound the item refuses: it stays as it is
      }
    }
  }

  private heard(r: SongReport): void {
    this.report = r;
    if (r.started !== this.lastStarted) {
      this.lastStarted = r.started;
      const ops = r.section >= 0 ? (this.compiled[r.section] ?? []) : [];
      const scene = ops.find((o) => o.what === "scene");
      if (scene?.what === "scene" && this.sceneDone !== r.section && !this.loading) {
        void this.loadScene(scene.name, r.section, r.running, r.entry);
        return;
      }
      if (this.sceneDone === r.section) this.sceneDone = -1;
      if (r.section >= 0) this.pageApply(ops);
      if (r.bpm > 0) this.env.tempo(r.bpm);
      this.render();
    } else this.showStatus();
  }

  /** Section `i`'s scene: the desk stops, `name` loads with SUPPER kept, and the new SUPPER
   * plays the section again (from entry `entry` in SONG) without loading it twice; the desk
   * starts again if it was running. */
  private async loadScene(name: string, i: number, running: boolean, entry = -1): Promise<void> {
    this.loading = true;
    if (running) this.env.play(false);
    this.status.textContent = `Loading scene “${name}”…`;
    const next = await this.env.loadScene(name);
    this.loading = false;
    if (!next) {
      this.status.textContent = `Scene “${name}” could not be loaded: the desk stays.`;
      return;
    }
    await next.resume(i, running, entry);
  }

  /** After a scene loaded for section `i`: play it again here (stopped: apply it). */
  async resume(i: number, start: boolean, entry: number): Promise<void> {
    this.sceneDone = i;
    this.send();
    await this.synced();
    if (!start) {
      this.applyNow(i);
      return;
    }
    if (this.state.mode === "song" && entry >= 0) this.client?.jump(entry);
    else this.client?.launch(i);
    await this.client?.sync();
    this.env.play(true);
  }

  private exportFile(): void {
    const json = JSON.stringify({ format: SONG_FORMAT, version: 1, song: this.saveState() }, null, 2) + "\n";
    const url = URL.createObjectURL(new Blob([json], { type: "application/json" }));
    const a = document.createElement("a");
    a.href = url;
    a.download = "song.supper.json";
    document.body.append(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
    this.status.textContent = "Exported the song.";
  }

  /** A song file's text: it replaces the song, or is refused with the reason. */
  importText(text: string): boolean {
    let raw: unknown;
    try {
      raw = JSON.parse(text);
    } catch {
      this.status.textContent = "Not a song file (not JSON).";
      return false;
    }
    const o = raw as { format?: unknown; version?: unknown; song?: unknown };
    if (typeof raw !== "object" || raw === null || o.format !== SONG_FORMAT || o.version !== 1) {
      this.status.textContent = "Not a song file.";
      return false;
    }
    const r = cleanSupper(o.song);
    if (typeof r === "string") {
      this.status.textContent = `A broken song: ${r}.`;
      return false;
    }
    this.state = r;
    this.open = -1;
    this.changed();
    this.status.textContent = "Imported the song.";
    return true;
  }

  saveState(): SupperState {
    return JSON.parse(JSON.stringify(this.state)) as SupperState;
  }

  restoreState(x: unknown): void {
    const r = cleanSupper(x);
    if (typeof r === "string") return;
    this.state = r;
    this.open = -1;
    this.changed();
  }

  itemsChanged(): void {
    this.render();
    this.send();
  }

  async attach(host: EngineHost): Promise<void> {
    if (this.host === host && this.client) return;
    this.host = host;
    this.client = await SongClient.create(host, this.slot);
    this.client.onReport = (r) => this.heard(r);
    this.lastStarted = 0;
    this.send();
  }

  get position(): SongReport | undefined {
    return this.report;
  }

  async synced(): Promise<void> {
    await new Promise((r) => queueMicrotask(() => r(undefined)));
    await this.client?.sync();
  }

  dispose(): void {
    // Its mutes end with it (the host lets the engines sound when it goes).
    for (const it of this.env.items()) this.env.muted(it.slot, false);
    void this.client?.dispose();
    this.client = undefined;
    this.router.allOff();
  }

  // ---- Drawing. ----

  private showStatus(): void {
    const r = this.report;
    const s = this.state;
    if (!r || !r.running || r.section < 0) {
      this.status.textContent = s.mode === "song" ? `Stopped. ▶ plays from entry ${s.start + 1}.` : `Stopped. ▶ plays ${s.sections[s.start]?.name ?? "—"}.`;
      return;
    }
    const sec = s.sections[r.section];
    const bar = Math.floor(r.beat / s.beatsPerBar) + 1;
    const rep = r.entry >= 0 ? ` · ${r.rep + 1}/${s.entries[r.entry]?.repeats ?? 1}` : "";
    const at = r.entry >= 0 ? `Entry ${r.entry + 1}: ` : "";
    this.status.textContent = `${at}${sec?.name ?? "—"}${rep} · bar ${bar}/${sec?.bars ?? 0}`;
  }

  render(): void {
    const s = this.state;
    this.modeSel.value = s.mode;
    this.bpbIn.value = String(s.beatsPerBar);
    this.quantSel.value = s.quantize;
    this.loopBtn.setAttribute("aria-pressed", String(s.loop));
    this.loopBtn.hidden = s.mode !== "song";
    this.root.dataset.mode = s.mode;
    this.renderSections();
    this.renderSong();
    this.showStatus();
  }

  private renderSections(): void {
    const s = this.state;
    const playing = this.report?.running ? this.report.section : -1;
    const names = new Map(this.env.items().map((it) => [it.slot, it.name]));
    this.sectionsBox.replaceChildren(
      ...s.sections.map((sec, i) => {
        const row = el("div", "supper-sec");
        row.dataset.index = String(i);
        row.classList.toggle("playing", i === playing);
        row.style.setProperty("--sec", COLOURS[sec.colour]);
        const play = btn("supper-play", "▶", `Play section ${sec.name}`, "Stopped: hear it now. Playing: LIVE launches it; SONG goes to its first entry");
        play.addEventListener("click", () => this.play(i));
        const name = el("input", "supper-name");
        name.value = sec.name;
        name.maxLength = 40;
        name.setAttribute("aria-label", `Section ${i + 1} name`);
        name.addEventListener("change", () => {
          sec.name = name.value.trim() || String(i + 1);
          this.changed();
        });
        const colour = btn("supper-colour", "", `Section ${sec.name} colour`, "Its colour (click for the next)");
        colour.addEventListener("click", () => {
          sec.colour = (sec.colour + 1) % COLOURS.length;
          this.changed();
        });
        const bars = number(`Section ${sec.name} bars`, sec.bars, 1, 64, (v) => {
          sec.bars = v;
          this.changed();
        });
        const barsLabel = el("label", "supper-field");
        barsLabel.append(bars, el("span", "supper-field-name", "bars"));
        const take = btn("supper-take", "Take", `Take section ${sec.name} from the desk`, "Take: every item's sound now becomes this section's");
        take.addEventListener("click", () => this.take(i));
        const edit = btn("supper-edit", `${sec.changes.length} change${sec.changes.length === 1 ? "" : "s"}`, `Edit section ${sec.name}`);
        edit.setAttribute("aria-expanded", String(this.open === i));
        edit.addEventListener("click", () => {
          this.open = this.open === i ? -1 : i;
          this.render();
        });
        const del = btn("supper-del", "✕", `Remove section ${sec.name}`);
        del.disabled = s.sections.length <= 1;
        del.addEventListener("click", () => this.removeSection(i));
        const head = el("div", "supper-sec-head");
        head.append(play, colour, name, barsLabel, take, edit, del);
        row.append(head);
        if (this.open === i) row.append(this.editor(sec, names));
        return row;
      }),
    );
  }

  private removeSection(i: number): void {
    const s = this.state;
    s.sections.splice(i, 1);
    const map: number[] = s.entries.map((e) => (e.section === i ? -1 : 0));
    let n = 0;
    map.forEach((m, k) => (map[k] = m < 0 ? -1 : n++));
    s.entries = s.entries.filter((e) => e.section !== i).map((e) => ({ ...e, section: e.section > i ? e.section - 1 : e.section }));
    this.renumber(map, (x) => (x === i ? -1 : x > i ? x - 1 : x));
    s.start = 0;
    this.open = -1;
    this.changed();
  }

  /** Entries renumbered (`map`: old index → new, −1 removed; `sections` the same for
   * sections): each go-to follows its entry (one removed: then next), and a playing song
   * is told where it now is, so it plays on (DK14.9). */
  private renumber(map: number[], sections: (s: number) => number = (x) => x): void {
    for (const e of this.state.entries)
      if (e.next >= 0) {
        const m = map[e.next] ?? -1;
        e.next = m < 0 ? NEXT : m;
      }
    const r = this.report;
    if (!r?.running || r.section < 0) return;
    const entry = r.entry >= 0 ? (map[r.entry] ?? -1) : -1;
    let next = this.state.mode === "live" ? 0 : this.state.entries.length;
    if (r.entry >= 0) for (let k = r.entry + 1; k < map.length; k++) if (map[k] >= 0) {
      next = map[k];
      break;
    }
    this.place = { section: sections(r.section), entry, next };
  }

  /** A section's changes and the row that adds one. */
  private editor(sec: SupperSection, names: Map<number, string>): HTMLElement {
    const box = el("div", "supper-editor");
    box.setAttribute("role", "group");
    box.setAttribute("aria-label", `Section ${sec.name} changes`);
    const list = el("ul", "supper-changes");
    sec.changes.forEach((c, k) => {
      const li = el("li", "supper-change");
      li.append(el("span", "supper-change-text", this.describe(c, names)));
      const del = btn("supper-del", "✕", `Remove change ${k + 1}`);
      del.addEventListener("click", () => {
        sec.changes.splice(k, 1);
        this.changed();
      });
      li.append(del);
      list.append(li);
    });
    if (!sec.changes.length) list.append(el("li", "supper-change none", "No changes: the desk plays on as it is. Take, or add one below."));
    box.append(list, this.adder(sec), this.tempoRow(sec));
    return box;
  }

  private describe(c: SupperChange, names: Map<number, string>): string {
    const who = names.get(c.slot) ?? `slot ${c.slot + 1} (not on the desk)`;
    switch (c.kind) {
      case "sound":
        return `${who}: its sound${c.sound?.patch && typeof c.sound.patch === "object" && "name" in (c.sound.patch as object) ? ` (${String((c.sound.patch as { name: unknown }).name)})` : ""}`;
      case "program": {
        const p = this.env.items().find((it) => it.slot === c.slot)?.hook.programs?.().find((x) => x.id === c.program);
        return `${who}: program ${p?.name ?? "(gone)"}`;
      }
      case "mute":
        return `${who}: mute`;
      case "unmute":
        return `${who}: unmute`;
      case "cue":
        return `${who}: pattern ${(c.value ?? 0) + 1}`;
      case "set":
        return `${who}: ${c.control} = ${c.value}`;
      case "press":
        return `${who}: press ${c.control}`;
      case "ramp":
        return `${who}: ${c.control} ${c.value} → ${c.to} over ${c.bars || "the section's"} bars${c.curve ? ` (curve ${c.curve})` : ""}`;
      case "pc":
        return `${who}: program change ${(c.value ?? 0) + 1}`;
      case "scene":
        return `Desk scene “${c.scene}” first`;
    }
  }

  /** Item, what, its values, Add. */
  private adder(sec: SupperSection): HTMLElement {
    const row = el("div", "supper-adder");
    const items = this.env.items();
    if (!items.length) {
      row.append(el("span", "supper-note", "Add items to the desk to change them here."));
      return row;
    }
    let slot = items[0].slot;
    let kind: ChangeKind = "sound";
    // The desk itself (slot −1): a scene loaded first.
    const fields = el("span", "supper-fields");
    const itemSel = select(
      "Change which item",
      [...items.map((it): [string, string] => [String(it.slot), it.name]), ["-1", "The desk"]],
      String(slot),
      (v) => {
        slot = Number(v);
        kindSel.replaceChildren(...this.kindsOf(slot).map(([v2, t]) => new Option(t, v2)));
        kind = this.kindsOf(slot)[0][0];
        kindSel.value = kind;
        draw();
      },
    );
    const kindSel = select("Change what", this.kindsOf(slot), kind, (v) => {
      kind = v as ChangeKind;
      draw();
    });
    let read: () => SupperChange | undefined = () => undefined;
    const draw = () => {
      const h = items.find((it) => it.slot === slot)?.hook;
      fields.replaceChildren();
      if (slot < 0) {
        const names = el("select", "supper-select");
        names.setAttribute("aria-label", "Scene");
        void this.env.scenes().then((ns) => {
          names.replaceChildren(...ns.map((n) => new Option(n, n)));
          if (!ns.length) names.add(new Option("— no saved scenes —", ""));
        });
        fields.append(names);
        read = () => (names.value ? { slot: 0, kind: "scene", scene: names.value } : undefined);
        return;
      }
      if (!h) return;
      // Actions are buttons without a value (ADVANCE, RESET); the rest hold a value.
      const action = (c: { kind: string; button?: unknown }) => c.kind === "button" && !c.button;
      const controls = h.controls().filter((c) => !c.hidden && (kind === "press" ? action(c) : kind === "ramp" ? c.kind === "knob" || c.kind === "wheel" : !action(c)));
      const ctl = controls.length ? select("Control", controls.map((c) => [c.id, c.label || c.id]), controls[0].id, () => {}) : undefined;
      const num = (label: string, v: number, lo: number, hi: number, step = 0.01) => number(label, v, lo, hi, () => {}, step);
      if (kind === "sound") {
        fields.append(el("span", "supper-note", "its sound now"));
        read = () => {
          const sound = h.sound();
          return sound ? { slot, kind, sound: JSON.parse(JSON.stringify(sound)) as ItemSound } : undefined;
        };
      } else if (kind === "program") {
        const progs = h.programs?.() ?? [];
        const ps = select("Program", progs.map((p) => [p.id, p.name]), progs[0]?.id ?? "", () => {});
        fields.append(ps);
        read = () => (ps.value ? { slot, kind, program: ps.value } : undefined);
      } else if (kind === "cue") {
        const n = h.patterns?.count ?? 16;
        const ps = select("Pattern", [...Array(n).keys()].map((k) => [String(k), `Pattern ${k + 1}`]), "0", () => {});
        fields.append(ps);
        read = () => ({ slot, kind, value: Number(ps.value) });
      } else if (kind === "pc") {
        const v = num("Program number", 1, 1, 128, 1);
        fields.append(v);
        read = () => ({ slot, kind, value: Number(v.value) - 1 });
      } else if (kind === "set" && ctl) {
        const c0 = () => controls.find((c) => c.id === ctl.value)!;
        const v = num("Value", Number(c0().default ?? 0), -1e6, 1e6);
        ctl.addEventListener("change", () => (v.value = String(Number(c0().default ?? 0))));
        fields.append(ctl, v);
        read = () => ({ slot, kind, control: ctl.value, value: Number(v.value) });
      } else if (kind === "press" && ctl) {
        fields.append(ctl);
        read = () => ({ slot, kind, control: ctl.value });
      } else if (kind === "ramp" && ctl) {
        const c0 = () => controls.find((c) => c.id === ctl.value)!;
        const from = num("From", c0().min ?? 0, -1e6, 1e6);
        const to = num("To", c0().max ?? 1, -1e6, 1e6);
        const bars = num("Over bars (0: the section)", 0, 0, 64, 1);
        const curve = num("Curve", 0, -2, 2, 0.5);
        fields.append(ctl, from, to, bars, curve);
        read = () => ({ slot, kind, control: ctl.value, value: Number(from.value), to: Number(to.value), bars: Number(bars.value), curve: Number(curve.value) });
      } else if (kind === "mute" || kind === "unmute") {
        read = () => ({ slot, kind });
      } else {
        fields.append(el("span", "supper-note", "no controls"));
        read = () => undefined;
      }
    };
    draw();
    const add = btn("supper-add", "Add", "Add the change");
    add.addEventListener("click", () => {
      const c = read();
      if (!c || sec.changes.length >= MAX_CHANGES) return;
      if (c.kind === "ramp" && sec.changes.filter((x) => x.kind === "ramp").length >= MAX_RAMPS) {
        this.status.textContent = `A section moves ${MAX_RAMPS} knobs at most: remove a ramp first.`;
        return;
      }
      // One sound or program an item a section: the new one replaces the old.
      if (c.kind === "sound" || c.kind === "program") sec.changes = sec.changes.filter((x) => !(x.slot === c.slot && (x.kind === "sound" || x.kind === "program")));
      if (c.kind === "scene") sec.changes = sec.changes.filter((x) => x.kind !== "scene");
      sec.changes.push(c);
      this.changed();
    });
    row.append(itemSel, kindSel, fields, add);
    return row;
  }

  /** The changes an item can take. */
  private kindsOf(slot: number): [ChangeKind, string][] {
    if (slot < 0) return [["scene", "Load a desk scene"]];
    const h = this.env.items().find((it) => it.slot === slot)?.hook;
    if (!h) return [];
    const out: [ChangeKind, string][] = [["sound", "Its sound now"]];
    if (h.programs) out.push(["program", "A program"]);
    if (slot < ENGINE_SLOTS) out.push(["mute", "Mute"], ["unmute", "Unmute"]);
    if (h.patterns) out.push(["cue", "A pattern"]);
    if (h.controls().length) out.push(["set", "Set a control"], ["press", "Press a button"], ["ramp", "Ramp a knob"]);
    if (h.aim) out.push(["pc", "Program change (MIDI)"]);
    return out;
  }

  private tempoRow(sec: SupperSection): HTMLElement {
    const row = el("div", "supper-tempo");
    const t = number(`Section ${sec.name} tempo`, sec.tempo, 0, 300, (v) => {
      sec.tempo = v === 0 ? 0 : Math.max(20, v);
      this.changed();
    }, 0.1);
    const to = number(`Section ${sec.name} tempo to`, sec.tempoTo, 0, 300, (v) => {
      sec.tempoTo = v === 0 ? 0 : Math.max(20, v);
      this.changed();
    }, 0.1);
    const over = number(`Section ${sec.name} tempo bars`, sec.tempoBars, 0, 64, (v) => {
      sec.tempoBars = v;
      this.changed();
    });
    const l1 = el("label", "supper-field");
    l1.append(el("span", "supper-field-name", "Tempo (0 keeps)"), t);
    const l2 = el("label", "supper-field");
    l2.append(el("span", "supper-field-name", "to"), to);
    const l3 = el("label", "supper-field");
    l3.append(el("span", "supper-field-name", "over bars (0: the section)"), over);
    row.append(l1, l2, l3);
    return row;
  }

  private renderSong(): void {
    const s = this.state;
    this.songBox.parentElement && (this.songBox.parentElement.hidden = s.mode !== "song");
    const playing = this.report?.running ? this.report.entry : -1;
    const secOpts: [string, string][] = s.sections.map((x, i) => [String(i), x.name]);
    this.songBox.replaceChildren(
      ...s.entries.map((e, i) => {
        const row = el("div", "supper-entry");
        row.dataset.index = String(i);
        row.classList.toggle("playing", i === playing);
        row.classList.toggle("start", i === s.start);
        row.style.setProperty("--sec", COLOURS[s.sections[e.section]?.colour ?? 0]);
        const n = btn("supper-entry-n", String(i + 1), `Entry ${i + 1}: play from here`, "Stopped: ▶ starts here. Playing: goes here (at the launch setting)");
        n.addEventListener("click", () => this.jump(i));
        const sec = select(`Entry ${i + 1} section`, secOpts, String(e.section), (v) => {
          e.section = Number(v);
          this.changed();
        });
        const reps = number(`Entry ${i + 1} repeats`, e.repeats, 1, 64, (v) => {
          e.repeats = v;
          this.changed();
        });
        const repLabel = el("label", "supper-field");
        repLabel.append(el("span", "supper-field-name", "×"), reps);
        const next = select(
          `Entry ${i + 1} then`,
          [
            [String(NEXT), "then next"],
            [String(STOP), "then stop"],
            ...s.entries.map((_, k): [string, string] => [String(k), `then go to ${k + 1}`]),
          ],
          String(e.next),
          (v) => {
            e.next = Number(v);
            this.changed();
          },
        );
        const once = btn("supper-once", "once", `Entry ${i + 1}: go to once`, "ONCE: the go-to is taken the first time only, then the next entry");
        once.setAttribute("aria-pressed", String(e.once));
        once.hidden = e.next < 0;
        once.addEventListener("click", () => {
          e.once = !e.once;
          this.changed();
        });
        const up = btn("supper-move", "↑", `Move entry ${i + 1} up`);
        up.disabled = i === 0;
        up.addEventListener("click", () => this.moveEntry(i, -1));
        const del = btn("supper-del", "✕", `Remove entry ${i + 1}`);
        del.addEventListener("click", () => {
          const map = s.entries.map((_, k) => (k === i ? -1 : k > i ? k - 1 : k));
          s.entries.splice(i, 1);
          this.renumber(map);
          s.start = Math.min(s.start, Math.max(0, s.entries.length - 1));
          this.changed();
        });
        row.append(n, sec, repLabel, next, once, up, del);
        return row;
      }),
    );
  }

  private moveEntry(i: number, d: number): void {
    const s = this.state;
    const j = i + d;
    if (j < 0 || j >= s.entries.length) return;
    const map = s.entries.map((_, k) => (k === i ? j : k === j ? i : k));
    [s.entries[i], s.entries[j]] = [s.entries[j], s.entries[i]];
    this.renumber(map);
    this.changed();
  }
}
