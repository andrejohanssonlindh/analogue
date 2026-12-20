// DK10.3–DK10.6 (D-182): RECIPE on the desk. Eight tracks, each aimed at an item that
// plays notes; sixteen patterns; per-step notes, conditions, micro-timing, retrigs and
// locks on any control of any item; two LFOs a track; live and step recording. The
// sequencer itself runs in the desk host (kit/seq); this is its face and its state.

import type { EngineHost } from "../../kit/audio/host";
import type { ControlDef } from "../../kit/instrument";
import { NoteRouter, type NoteSink } from "../../kit/input/notes";
import { euclid, Rng, LFO_MODE_NAMES, MAX_LANES, MAX_LFOS, MAX_NOTES, MAX_STEPS, MICRO, SPEED_NAMES, stepBeats, WAVE_NAMES } from "../../kit/seq/model";
import { SeqClient } from "../../kit/seq/client";
import type { SeqReport } from "../../kit/seq/core";
import type { SeqProgram } from "../../kit/seq/model";
import { formatValue } from "../../kit/ui/format";
import { Panel } from "../../kit/ui/panel";
import type { SlotModule } from "../slot";
import {
  CHANCES,
  cleanRecipe,
  compile,
  condName,
  CONDITIONS,
  GATES,
  gateName,
  noteName,
  parseNote,
  PATTERNS,
  patternState,
  RATIOS,
  recipeState,
  TRACKS,
  type DestState,
  type LfoState,
  type PatternState,
  type RecipeState,
  type Resolver,
  type StepState,
  type TrackPattern,
} from "./state";
import "./recipe.css";
import { stateHook, type ItemHook } from "../hook";

/** An item RECIPE can reach: its slot and name, whether it plays notes, its controls. */
export interface DeskItem {
  slot: number;
  name: string;
  notes: boolean;
  controls: readonly ControlDef[];
  /** An outside device (DK12.2): a track aimed at it picks a MIDI channel; its own here. */
  channel?: number;
}

/** What RECIPE uses of the desk. */
export interface RecipeEnv {
  items(): DeskItem[];
  resolver: Resolver;
  /** The note sink of the item in `slot` (to hear notes played into RECIPE). */
  sink(slot: number): NoteSink | undefined;
  /** The item in `slot` runs its own sequencer on the desk clock (it ignores notes then). */
  clocked(slot: number): boolean;
  unclock(slot: number): void;
  transport: { running(): boolean; toggle(): void; bpm(): number };
  /** RECIPE's state changed (save it). */
  changed(): void;
}

const EMPTY_DEF = { sections: [], controls: [], jacks: [] };
const STEPS_PER_PAGE = 16;
const RATES = [1, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64, 96, 128, 256];

/** Controls a lane may lock: knobs, wheels, switches and parameter buttons. */
export const lockable = (c: ControlDef) => !c.hidden && (c.kind === "knob" || c.kind === "wheel" || c.kind === "switch" || (c.kind === "button" && !!c.button));
/** Controls an LFO may move: knobs and wheels. */
export const modulable = (c: ControlDef) => !c.hidden && (c.kind === "knob" || c.kind === "wheel");
const range = (c: ControlDef): [number, number] => (typeof c.default === "boolean" || c.kind === "switch" ? [0, 1] : [c.min ?? 0, c.max ?? (c.button?.mode === "cycle" ? 1 : 1)]);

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
function field(label: string, input: HTMLElement, cls = ""): HTMLLabelElement {
  const l = el("label", `recipe-field ${cls}`);
  l.append(el("span", "recipe-field-name", label), input);
  return l;
}
function select(options: [string, string][], value: string, label: string, on: (v: string) => void): HTMLSelectElement {
  const s = el("select");
  s.setAttribute("aria-label", label);
  for (const [v, t] of options) s.add(new Option(t, v));
  s.value = value;
  s.addEventListener("change", () => on(s.value));
  return s;
}
function number(value: number, min: number, max: number, label: string, on: (v: number) => void, step = 1): HTMLInputElement {
  const i = el("input");
  i.type = "number";
  i.min = String(min);
  i.max = String(max);
  i.step = String(step);
  i.value = String(value);
  i.setAttribute("aria-label", label);
  i.addEventListener("change", () => {
    const v = Number(i.value);
    if (Number.isFinite(v)) on(Math.min(max, Math.max(min, v)));
  });
  return i;
}
function slider(value: number, min: number, max: number, step: number | "any", label: string, on: (v: number) => void): HTMLInputElement {
  const i = el("input");
  i.type = "range";
  i.min = String(min);
  i.max = String(max);
  i.step = String(step);
  i.value = String(value);
  i.setAttribute("aria-label", label);
  i.addEventListener("input", () => on(Number(i.value)));
  return i;
}

export class RecipeModule implements SlotModule {
  private ownHook?: ItemHook;
  /** What it can do, for scenes, sequencers and SUPPER (DK14.1). */
  get hook(): ItemHook {
    return (this.ownHook ??= stateHook({ keys: () => this.input, plays: false, running: () => true, state: () => this.saveState(), restore: (s) => this.restoreState(s), itemsChanged: () => this.itemsChanged(), patterns: { count: PATTERNS, cue: (i) => this.cue(i) } }));
  }
  readonly id = "recipe";
  readonly jacks = [];
  readonly panel: Panel;
  readonly header: HTMLElement[] = [];
  /** Notes from its MIDI channel and the computer keys: heard on the selected track's item,
   * recorded with REC. */
  readonly router = new NoteRouter();
  /** The notes in (the router's sink, and the computer keys' when RECIPE is aimed). */
  readonly input: NoteSink;
  state: RecipeState = recipeState();
  private client?: SeqClient;
  private host?: EngineHost;
  private report?: SeqReport;
  /** Each track's step when it last changed, and when (ms), to place recorded notes. */
  private readonly stepAt = new Float64Array(TRACKS);
  private readonly stepWas = new Int16Array(TRACKS).fill(-1);
  private sel = 0;
  private selStep: number | null = null;
  private page = 0;
  private tab: "track" | "step" | "locks" | "lfos" = "step";
  private rec = false;
  private fillLatched = false;
  private clip: { kind: "track" | "pattern" | "page"; data: unknown } | undefined;
  /** Notes held in step recording (a chord goes in one step). */
  private readonly heldIn = new Map<number, { at: number; step: number }>();
  private stepChordOpen = false;
  private sendQueued = false;
  /** Vary velocity's numbers: seeded (each press gives new ones, the same from a fresh page). */
  private readonly rng = new Rng(0x5eed);
  private readonly root: HTMLElement;
  private readonly bar: HTMLElement;
  private readonly grid: HTMLElement;
  private readonly editor: HTMLElement;
  private readonly hint: HTMLElement;
  private readonly cells: HTMLButtonElement[][] = [];
  private readonly patButtons: HTMLButtonElement[] = [];
  private playBtn!: HTMLButtonElement;
  private fillBtn!: HTMLButtonElement;
  private recBtn!: HTMLButtonElement;
  private chainIn!: HTMLInputElement;
  private readonly pageBtns: HTMLButtonElement[] = [];
  private status!: HTMLElement;

  constructor(
    readonly slot: number,
    private readonly env: RecipeEnv,
  ) {
    this.panel = new Panel({ def: EMPTY_DEF, look: "scale", values: false, place: false });
    this.root = el("div", "recipe");
    this.root.setAttribute("role", "group");
    this.root.setAttribute("aria-label", "Recipe sequencer");
    this.bar = el("div", "recipe-bar");
    this.grid = el("div", "recipe-grid");
    this.grid.setAttribute("role", "grid");
    this.grid.setAttribute("aria-label", "Tracks and steps");
    this.hint = el("p", "recipe-hint");
    this.editor = el("div", "recipe-editor");
    this.root.append(this.bar, this.grid, this.hint, this.editor);
    this.panel.root.classList.add("recipe-panel");
    this.panel.root.append(this.root);
    this.buildBar();
    this.render();
    this.input = this.noteSink();
    this.router.attach(this.input);
  }

  // ---- The state. ----

  /** The pattern being edited (the one chosen). */
  private get pat(): PatternState {
    const i = this.state.pattern;
    return (this.state.patterns[i] ??= patternState());
  }
  private get tp(): TrackPattern {
    return this.pat.tracks[this.sel];
  }

  /** Something changed: redraw, send the program, save. */
  private changed(redraw = true): void {
    if (redraw) this.render();
    this.send();
    this.env.changed();
  }

  /** Compile and post the program (once per task, however many changes). */
  send(): void {
    if (this.sendQueued) return;
    this.sendQueued = true;
    queueMicrotask(() => {
      this.sendQueued = false;
      this.client?.program(this.program());
    });
  }

  /** The program the host plays, from the state now. */
  program(): SeqProgram {
    const p = compile(this.state, this.env.resolver);
    p.fill = this.fillLatched || this.fillHeld;
    return p;
  }

  /** The host's last report: running, each track's step (tests and the playhead). */
  get position(): SeqReport | undefined {
    return this.report;
  }

  /** For scenes and the saved desk. */
  /** Pattern `i` chosen (a song cued it in the host, DK14.4): as a click on its button. */
  cue(i: number): void {
    if (i < 0 || i >= PATTERNS || (this.state.pattern === i && !this.state.chain.length)) return;
    this.state.pattern = i;
    this.state.chain = [];
    this.selStep = null;
    this.changed();
  }

  saveState(): RecipeState {
    return JSON.parse(JSON.stringify(this.state)) as RecipeState;
  }

  restoreState(x: unknown): void {
    const r = cleanRecipe(x);
    if (typeof r === "string") return;
    this.state = r;
    this.sel = 0;
    this.selStep = null;
    this.page = 0;
    this.changed(true);
  }

  /** The desk's items changed (added, removed, started): targets and lanes resolve anew. */
  itemsChanged(): void {
    // A track aimed at an item that is gone plays nothing until aimed again.
    const slots = new Set(this.env.items().map((i) => i.slot));
    for (const t of this.state.tracks) if (t.target !== null && !slots.has(t.target)) t.target = null;
    this.render();
    this.send();
  }

  // ---- Audio. ----

  async attach(host: EngineHost): Promise<void> {
    if (this.host === host && this.client) return;
    this.host = host;
    this.client = await SeqClient.create(host, this.slot, "step");
    this.client.onReport = (r) => this.onReport(r);
    this.send();
  }

  /** Wait until the host has the program (tests). */
  async synced(): Promise<void> {
    await new Promise((r) => queueMicrotask(() => r(undefined)));
    await this.client?.sync();
  }

  dispose(): void {
    void this.client?.dispose();
    this.client = undefined;
    this.router.allOff();
  }

  private onReport(r: SeqReport): void {
    const now = performance.now();
    for (let k = 0; k < TRACKS; k++) {
      if (r.steps[k] !== this.stepWas[k]) {
        this.stepWas[k] = r.steps[k];
        this.stepAt[k] = now;
      }
    }
    this.report = r;
    this.showPlay();
  }

  // ---- Notes in: heard, and recorded with REC. ----

  private noteSink(): NoteSink {
    return {
      noteOn: (n, v) => this.noteIn(n, v),
      noteOff: (n) => this.noteOut(n),
      set: () => {},
    };
  }

  private targetSink(): NoteSink | undefined {
    const t = this.state.tracks[this.sel].target;
    return t === null ? undefined : this.env.sink(t);
  }

  /** Where the selected track plays now, in steps (fractional), from the last report. */
  private playPos(): number | undefined {
    const r = this.report;
    if (!r?.running || r.steps[this.sel] < 0) return undefined;
    const stepMs = (stepBeats(this.tp.speed) * 60000) / this.env.transport.bpm();
    const into = Math.min(0.999, (performance.now() - this.stepAt[this.sel]) / stepMs);
    return r.steps[this.sel] + into;
  }

  private noteIn(note: number, vel: number): void {
    this.targetSink()?.noteOn(note, vel);
    if (!this.rec) return;
    const tp = this.tp;
    const pos = this.playPos();
    if (pos !== undefined) {
      // Live: the nearest step, the rest as micro-timing.
      const near = Math.round(pos);
      const i = ((near % tp.len) + tp.len) % tp.len;
      const micro = Math.max(-MICRO, Math.min(MICRO, Math.round((pos - near) * 24)));
      const s = (tp.steps[i] ??= {});
      const fresh = !this.heldIn.size || ![...this.heldIn.values()].some((h) => h.step === i);
      s.n = fresh ? [note] : [...(s.n ?? []), note].slice(0, MAX_NOTES);
      s.v = vel;
      if (micro) s.m = micro;
      else delete s.m;
      delete s.t;
      this.heldIn.set(note, { at: pos, step: i });
      this.changed();
      return;
    }
    // Step recording: the selected step (or the first), a chord while keys are held.
    const i = this.selStep ?? 0;
    const s = (tp.steps[i] ??= {});
    s.n = this.stepChordOpen ? [...(s.n ?? []), note].slice(0, MAX_NOTES) : [note];
    s.v = vel;
    delete s.t;
    this.stepChordOpen = true;
    this.heldIn.set(note, { at: -1, step: i });
    this.selStep = i;
    this.changed();
  }

  private noteOut(note: number): void {
    this.targetSink()?.noteOff(note);
    const h = this.heldIn.get(note);
    this.heldIn.delete(note);
    if (!h) return;
    const tp = this.tp;
    if (h.at >= 0) {
      // Its gate: how long it was held, at least a sixteenth of a step.
      const pos = this.playPos();
      const s = tp.steps[h.step];
      if (pos !== undefined && s) {
        let len = pos - h.at;
        if (len < 0) len += tp.len;
        s.g = Math.max(1 / 16, Math.round(len * 8) / 8);
        this.changed();
      }
    } else if (!this.heldIn.size) {
      // Step recording moves on once every key is up.
      this.stepChordOpen = false;
      this.selStep = ((h.step + 1) % tp.len);
      this.page = Math.floor(this.selStep / STEPS_PER_PAGE);
      this.render();
    }
  }

  /** A control of the item in `slot` moved on its panel: with REC on while running, a
   * lock on the selected track's playing step (a lane made for it if needed). */
  knob(slot: number, id: string, value: number | boolean): void {
    if (!this.rec || slot === this.slot) return;
    const pos = this.playPos();
    if (pos === undefined) return;
    const item = this.env.items().find((i) => i.slot === slot);
    const c = item?.controls.find((x) => x.id === id);
    if (!c || !lockable(c)) return;
    const tp = this.tp;
    const own = this.state.tracks[this.sel].target;
    let lane = tp.lanes.findIndex((l) => (l.slot ?? own) === slot && l.control === id);
    if (lane < 0) {
      if (tp.lanes.length >= MAX_LANES) return;
      tp.lanes.push({ slot: slot === own ? null : slot, control: id });
      lane = tp.lanes.length - 1;
    }
    const i = Math.floor(pos) % tp.len;
    const s = (tp.steps[i] ??= { t: 2 });
    (s.l ??= {})[lane] = typeof value === "boolean" ? Number(value) : value;
    this.changed();
  }

  // ---- The top bar. ----

  private buildBar(): void {
    const b = this.bar;
    this.playBtn = btn("recipe-play", "▶", "Play or stop the desk", "PLAY / STOP: the desk's transport (every sequencer and clocked item)");
    this.playBtn.addEventListener("click", () => this.env.transport.toggle());
    const pats = el("div", "recipe-patterns");
    pats.setAttribute("role", "group");
    pats.setAttribute("aria-label", "Patterns");
    for (let i = 0; i < PATTERNS; i++) {
      const p = btn("recipe-pat", String(i + 1), `Pattern ${i + 1}`, "Choose a pattern: at once while stopped, at the end of the playing one while running. Shift-click: copy the chosen pattern here.");
      p.addEventListener("click", (e) => {
        if (e.shiftKey) {
          this.state.patterns[i] = JSON.parse(JSON.stringify(this.pat)) as PatternState;
          this.status.textContent = `Pattern ${this.state.pattern + 1} copied to ${i + 1}.`;
        }
        this.state.pattern = i;
        this.state.chain = [];
        this.selStep = null;
        this.changed();
      });
      this.patButtons.push(p);
      pats.append(p);
    }
    this.chainIn = el("input", "recipe-chain");
    this.chainIn.placeholder = "e.g. 1 1 2 3";
    this.chainIn.setAttribute("aria-label", "Chain: patterns played in turn");
    this.chainIn.title = "Chain: pattern numbers played in turn, each to its end (empty: the chosen pattern repeats)";
    this.chainIn.addEventListener("change", () => {
      this.state.chain = this.chainIn.value
        .split(/[\s,]+/)
        .map(Number)
        .filter((n) => Number.isInteger(n) && n >= 1 && n <= PATTERNS)
        .map((n) => n - 1);
      if (this.state.chain.length) this.state.pattern = this.state.chain[0];
      this.changed();
    });
    this.fillBtn = btn("recipe-fill", "FILL", "Fill", "FILL: hold for fill steps (conditions FILL / NOT FILL); double-click to latch");
    this.fillBtn.addEventListener("pointerdown", () => this.setFill(true));
    for (const ev of ["pointerup", "pointercancel", "pointerleave"]) this.fillBtn.addEventListener(ev, () => this.setFill(false));
    this.fillBtn.addEventListener("dblclick", () => {
      this.fillLatched = !this.fillLatched;
      this.showFill();
      this.send();
    });
    this.fillBtn.addEventListener("keydown", (e) => {
      if (e.key === " " || e.key === "Enter") {
        e.preventDefault();
        this.fillLatched = !this.fillLatched;
        this.showFill();
        this.send();
      }
    });
    this.recBtn = btn("recipe-rec", "● REC", "Record", "REC: while playing, notes you play (keys or MIDI) go into the selected track and knob moves become locks; while stopped, a played note goes into the selected step and moves on");
    this.recBtn.setAttribute("aria-pressed", "false");
    this.recBtn.addEventListener("click", () => {
      this.rec = !this.rec;
      this.recBtn.setAttribute("aria-pressed", String(this.rec));
    });
    const pages = el("div", "recipe-pages");
    pages.setAttribute("role", "group");
    pages.setAttribute("aria-label", "Step pages");
    for (let k = 0; k < MAX_STEPS / STEPS_PER_PAGE; k++) {
      const p = btn("recipe-page", `${k * 16 + 1}–${k * 16 + 16}`, `Steps ${k * 16 + 1} to ${k * 16 + 16}`);
      p.addEventListener("click", () => {
        this.page = k;
        this.render();
      });
      this.pageBtns.push(p);
      pages.append(p);
    }
    this.status = el("span", "recipe-status");
    this.status.setAttribute("aria-live", "polite");
    b.append(this.playBtn, pats, field("Chain", this.chainIn, "recipe-chain-field"), this.fillBtn, this.recBtn, pages, this.status);
  }

  private fillHeld = false;
  private setFill(on: boolean): void {
    if (this.fillHeld === on) return;
    this.fillHeld = on;
    this.showFill();
    this.client?.fill(on || this.fillLatched);
  }
  private showFill(): void {
    const on = this.fillHeld || this.fillLatched;
    this.fillBtn.setAttribute("aria-pressed", String(on));
    this.fillBtn.classList.toggle("latched", this.fillLatched);
  }

  // ---- Drawing. ----

  render(): void {
    this.renderBar();
    this.renderGrid();
    this.renderHint();
    this.renderEditor();
  }

  private renderBar(): void {
    this.patButtons.forEach((b, i) => {
      b.classList.toggle("chosen", i === this.state.pattern);
      b.classList.toggle("filled", !!this.state.patterns[i] && this.state.patterns[i]!.tracks.some((t) => Object.keys(t.steps).length > 0));
      b.setAttribute("aria-pressed", String(i === this.state.pattern));
    });
    if (document.activeElement !== this.chainIn) this.chainIn.value = this.state.chain.map((n) => n + 1).join(" ");
    const pages = Math.ceil(Math.max(...this.pat.tracks.map((t) => t.len)) / STEPS_PER_PAGE);
    this.pageBtns.forEach((b, k) => {
      b.hidden = k >= pages && k !== this.page;
      b.setAttribute("aria-pressed", String(k === this.page));
    });
    this.showPlay();
  }

  private showPlay(): void {
    const r = this.report;
    const running = !!r?.running;
    this.playBtn.textContent = running ? "■" : "▶";
    this.playBtn.setAttribute("aria-pressed", String(running));
    this.patButtons.forEach((b, i) => {
      b.classList.toggle("playing", running && r!.playing === i);
      b.classList.toggle("queued", running && r!.queued === i && r!.playing !== i);
    });
    for (let k = 0; k < this.cells.length; k++) {
      const at = running ? r!.steps[k] : -1;
      const row = this.cells[k];
      for (let j = 0; j < row.length; j++) row[j].classList.toggle("now", at === this.page * STEPS_PER_PAGE + j);
    }
  }

  private renderGrid(): void {
    const g = this.grid;
    g.replaceChildren();
    this.cells.length = 0;
    const items = this.env.items();
    const nameOf = (slot: number | null) => (slot === null ? "" : (items.find((i) => i.slot === slot)?.name ?? `Item ${slot + 1}`));
    for (let k = 0; k < TRACKS; k++) {
      const ts = this.state.tracks[k];
      const tp = this.pat.tracks[k];
      const row = el("div", "recipe-row");
      row.setAttribute("role", "row");
      row.classList.toggle("selected", k === this.sel);
      row.classList.toggle("muted", ts.mute);
      const pick = btn("recipe-track", String(k + 1), `Track ${k + 1}${ts.target !== null ? `: ${nameOf(ts.target)}` : ""}`, "Select this track to edit it");
      pick.setAttribute("aria-pressed", String(k === this.sel));
      pick.addEventListener("click", () => {
        this.sel = k;
        this.render();
      });
      const target = select(
        [["", "— none —"], ...items.filter((i) => i.notes && i.slot !== this.slot).map((i): [string, string] => [String(i.slot), i.name])],
        ts.target === null ? "" : String(ts.target),
        `Track ${k + 1} plays`,
        (v) => {
          ts.target = v === "" ? null : Number(v);
          this.sel = k;
          this.changed();
        },
      );
      target.className = "recipe-target";
      // A track on an outside device picks its MIDI channel (DK12.2).
      const dev = ts.target === null ? undefined : items.find((i) => i.slot === ts.target && i.channel !== undefined);
      const chan = dev
        ? select(
            [["", `Ch ${dev.channel} (the device's)`], ...Array.from({ length: 16 }, (_, c): [string, string] => [String(c + 1), `Ch ${c + 1}`])],
            ts.channel === null ? "" : String(ts.channel),
            `Track ${k + 1} MIDI channel`,
            (v) => {
              ts.channel = v === "" ? null : Number(v);
              this.sel = k;
              this.changed();
            },
          )
        : undefined;
      if (chan) chan.className = "recipe-channel";
      const mute = btn("recipe-mute", "M", `Mute track ${k + 1}`, "Mute");
      mute.setAttribute("aria-pressed", String(ts.mute));
      mute.addEventListener("click", () => {
        ts.mute = !ts.mute;
        this.changed();
      });
      const solo = btn("recipe-solo", "S", `Solo track ${k + 1}`, "Solo: only soloed tracks play");
      solo.setAttribute("aria-pressed", String(ts.solo));
      solo.addEventListener("click", () => {
        ts.solo = !ts.solo;
        this.changed();
      });
      const steps = el("div", "recipe-steps");
      const cellRow: HTMLButtonElement[] = [];
      for (let j = 0; j < STEPS_PER_PAGE; j++) {
        const i = this.page * STEPS_PER_PAGE + j;
        const c = btn("recipe-step", "");
        c.setAttribute("role", "gridcell");
        c.dataset.track = String(k);
        c.dataset.step = String(i);
        if (j % 4 === 0) c.classList.add("beat");
        if (i >= tp.len) {
          c.disabled = true;
          c.classList.add("off-end");
          c.setAttribute("aria-label", `Track ${k + 1} step ${i + 1}: past the track's length`);
        } else {
          const s = tp.steps[i];
          this.paintCell(c, s, tp, k, i);
          c.addEventListener("click", (e) => this.stepClick(k, i, e));
          c.addEventListener("keydown", (e) => this.stepKey(k, i, e));
        }
        cellRow.push(c);
        steps.append(c);
      }
      this.cells.push(cellRow);
      const len = el("span", "recipe-len", `${tp.len}`);
      len.title = `${tp.len} steps at ${SPEED_NAMES[tp.speed]}`;
      row.append(pick, target, ...(chan ? [chan] : []), mute, solo, steps, len);
      if (ts.target !== null && this.env.clocked(ts.target)) {
        const warn = btn("recipe-clocked", "⏱", `${nameOf(ts.target)} runs its own sequencer`, `${nameOf(ts.target)} follows the desk clock, so its own sequencer runs on PLAY and ignores these notes. Click to take it off the desk clock.`);
        warn.addEventListener("click", () => {
          this.env.unclock(ts.target!);
          this.render();
        });
        row.append(warn);
      }
      g.append(row);
    }
    this.showPlay();
  }

  private paintCell(c: HTMLButtonElement, s: StepState | undefined, tp: TrackPattern, k: number, i: number): void {
    c.classList.toggle("on", !!s && s.t !== 2);
    c.classList.toggle("lock", !!s && s.t === 2);
    c.classList.toggle("sel", k === this.sel && i === this.selStep);
    const marks: string[] = [];
    if (s?.l && Object.keys(s.l).length) marks.push("◆");
    if (s?.c) marks.push(condName(s.c));
    if (s?.r && s.r > 1) marks.push(`×${s.r}`);
    if (s?.s) marks.push("⌒");
    if (s?.n && s.n.length > 1) marks.push(`${s.n.length}♪`);
    c.textContent = marks.join(" ");
    const what = !s ? "empty" : s.t === 2 ? "lock trig" : `${(s.n ?? [tp.note]).map(noteName).join(" ")}, velocity ${s.v ?? tp.vel}`;
    const extra = [s?.c ? `condition ${condName(s.c)}` : "", s?.m ? `micro ${s.m > 0 ? "+" : ""}${s.m}/24` : "", s?.r && s.r > 1 ? `retrig ×${s.r}` : "", s?.s ? "slide" : "", s?.l ? `${Object.keys(s.l).length} lock(s)` : ""].filter(Boolean);
    c.setAttribute("aria-label", `Track ${k + 1} step ${i + 1}: ${what}${extra.length ? `, ${extra.join(", ")}` : ""}`);
    c.setAttribute("aria-pressed", String(!!s));
    if (s?.m) c.style.setProperty("--micro", String(s.m / 24));
    else c.style.removeProperty("--micro");
  }

  /** Click: a step on or off (and selected); Alt-click: a lock trig; Ctrl/⌘-click (or a
   * click on the selected step's track while it is on): select only. */
  private stepClick(k: number, i: number, e: MouseEvent): void {
    const tp = this.pat.tracks[k];
    const s = tp.steps[i];
    this.sel = k;
    if (e.ctrlKey || e.metaKey) {
      this.selStep = i;
      this.tab = "step";
      this.render();
      return;
    }
    if (e.altKey) {
      if (s?.t === 2) delete tp.steps[i];
      else tp.steps[i] = { ...(s ?? {}), t: 2 };
    } else if (s) delete tp.steps[i];
    else tp.steps[i] = {};
    this.selStep = tp.steps[i] ? i : null;
    this.changed();
    this.focusCell(k, i);
  }

  private stepKey(k: number, i: number, e: KeyboardEvent): void {
    const move: Record<string, [number, number]> = { ArrowLeft: [0, -1], ArrowRight: [0, 1], ArrowUp: [-1, 0], ArrowDown: [1, 0] };
    const m = move[e.key];
    if (!m) return;
    e.preventDefault();
    const nk = Math.min(TRACKS - 1, Math.max(0, k + m[0]));
    const nj = Math.min(STEPS_PER_PAGE - 1, Math.max(0, (i % STEPS_PER_PAGE) + m[1]));
    this.focusCell(nk, this.page * STEPS_PER_PAGE + nj);
  }

  private focusCell(k: number, i: number): void {
    this.cells[k]?.[i - this.page * STEPS_PER_PAGE]?.focus();
  }

  private renderHint(): void {
    const ts = this.state.tracks[this.sel];
    const items = this.env.items();
    const playable = items.filter((i) => i.notes && i.slot !== this.slot);
    this.hint.textContent = !playable.length
      ? "Add an instrument to the desk, then pick it in a track's menu."
      : ts.target === null
        ? `Track ${this.sel + 1}: pick what it plays in its menu. Click steps to turn them on; Alt-click for a lock trig (locks only); Ctrl-click to edit a step.`
        : `Track ${this.sel + 1} plays ${items.find((i) => i.slot === ts.target)?.name ?? "?"}. Click steps on or off; Alt-click a lock trig; Ctrl-click edits without changing. PLAY runs the desk.`;
  }

  // ---- The editor. ----

  private renderEditor(): void {
    const e = this.editor;
    e.replaceChildren();
    const tabs = el("div", "recipe-tabs");
    tabs.setAttribute("role", "tablist");
    const names: [typeof this.tab, string][] = [
      ["step", "Step"],
      ["track", "Track"],
      ["locks", "Locks"],
      ["lfos", "LFOs"],
    ];
    for (const [id, text] of names) {
      const t = btn("recipe-tab", text);
      t.setAttribute("role", "tab");
      t.setAttribute("aria-selected", String(id === this.tab));
      t.addEventListener("click", () => {
        this.tab = id;
        this.renderEditor();
      });
      tabs.append(t);
    }
    const body = el("div", "recipe-tab-body");
    body.setAttribute("role", "tabpanel");
    e.append(tabs, body);
    if (this.tab === "step") this.stepEditor(body);
    else if (this.tab === "track") this.trackEditor(body);
    else if (this.tab === "locks") this.locksEditor(body);
    else this.lfoEditor(body);
  }

  private stepEditor(body: HTMLElement): void {
    const tp = this.tp;
    const i = this.selStep;
    const s = i === null ? undefined : tp.steps[i];
    if (i === null || !s) {
      body.append(el("p", "recipe-note", `Track ${this.sel + 1}: click a step to turn it on, Ctrl-click one to edit it here.`));
      return;
    }
    body.append(el("h3", "recipe-sub", `Track ${this.sel + 1} · step ${i + 1}`));
    const row = el("div", "recipe-fields");
    row.append(
      field(
        "Trig",
        select(
          [
            ["note", "Note"],
            ["lock", "Lock only"],
          ],
          s.t === 2 ? "lock" : "note",
          "Trig kind",
          (v) => {
            if (v === "lock") s.t = 2;
            else delete s.t;
            this.changed();
          },
        ),
      ),
    );
    const notes = el("input", "recipe-notes");
    notes.value = (s.n ?? [tp.note]).map(noteName).join(" ");
    notes.setAttribute("aria-label", "Notes (up to 4, e.g. C4 E4 G4)");
    notes.title = "Notes: names (C4, F#3) or numbers, up to four for a chord";
    notes.addEventListener("change", () => {
      const n = notes.value
        .split(/[\s,]+/)
        .map(parseNote)
        .filter((x) => !Number.isNaN(x))
        .slice(0, MAX_NOTES);
      if (n.length) s.n = n;
      else delete s.n;
      this.changed();
    });
    row.append(field("Notes", notes));
    row.append(
      field("Velocity", number(s.v ?? tp.vel, 1, 127, "Velocity", (v) => ((s.v = v), this.changed()))),
      field(
        "Gate",
        select(
          [["", `Track (${gateName(tp.gate)})`], ...GATES.map((g): [string, string] => [String(g), gateName(g)])],
          s.g === undefined ? "" : String(s.g),
          "Gate (steps)",
          (v) => {
            if (v === "") delete s.g;
            else s.g = Number(v);
            this.changed();
          },
        ),
      ),
    );
    const micro = slider(s.m ?? 0, -MICRO, MICRO, 1, "Micro-timing (1/24 step)", (v) => {
      if (v) s.m = v;
      else delete s.m;
      microOut.textContent = `${v > 0 ? "+" : ""}${v}/24`;
      this.changed(false);
      this.paintSel();
    });
    const microOut = el("output", "", `${(s.m ?? 0) > 0 ? "+" : ""}${s.m ?? 0}/24`);
    const mf = field("Micro", micro);
    mf.append(microOut);
    row.append(mf);
    const condOpts: [string, string][] = [
      ["", "Always"],
      ...CHANCES.map((c): [string, string] => [`${c}%`, `${c} %`]),
      ...RATIOS.map((r): [string, string] => [r, r]),
      ...CONDITIONS.filter(Boolean).map((c): [string, string] => [c, condName(c)]),
    ];
    row.append(
      field(
        "Condition",
        select(condOpts, s.c ?? "", "Condition", (v) => {
          if (v) s.c = v;
          else delete s.c;
          this.changed();
        }),
      ),
      field(
        "Retrig",
        select(
          [
            ["0", "Off"],
            ...[2, 3, 4, 6, 8].map((r): [string, string] => [String(r), `${r} a step`]),
          ],
          String(s.r ?? 0),
          "Retrig hits a step",
          (v) => {
            if (Number(v) > 1) s.r = Number(v);
            else delete s.r;
            this.changed();
          },
        ),
      ),
      field(
        "Retrig fade",
        slider(Math.round((s.rf ?? 0) * 100), -100, 100, 5, "Retrig velocity fade (%)", (v) => {
          if (v) s.rf = v / 100;
          else delete s.rf;
          this.changed(false);
        }),
      ),
    );
    const slide = el("input");
    slide.type = "checkbox";
    slide.checked = s.s === 1;
    slide.setAttribute("aria-label", "Slide into the next trig");
    slide.addEventListener("change", () => {
      if (slide.checked) s.s = 1;
      else delete s.s;
      this.changed();
    });
    row.append(field("Slide", slide));
    body.append(row);
    // Its locks, one per lane.
    const lanes = tp.lanes;
    const locks = el("div", "recipe-step-locks");
    locks.append(el("h4", "recipe-sub", "Locks on this step"));
    if (!lanes.length) locks.append(el("p", "recipe-note", "No lanes yet: add one under Locks (any control of any item), or turn a knob with REC on while playing."));
    lanes.forEach((lane, l) => {
      const c = this.controlOf(lane);
      const line = el("div", "recipe-lock-line");
      const name = el("span", "recipe-lock-name", this.laneName(lane));
      line.append(name);
      if (!c) {
        line.append(el("span", "recipe-note", "not on the desk"));
        locks.append(line);
        return;
      }
      const [lo, hi] = range(c);
      const has = s.l?.[l] !== undefined;
      const v = has ? s.l![l] : this.baseOf(c);
      const out = el("output", "recipe-lock-value", has ? this.fmt(c, v) : "—");
      const input = slider(v, lo, hi, c.levels ? (hi - lo) / Math.max(1, c.levels - 1) : c.kind === "switch" ? 1 : "any", `Lock ${this.laneName(lane)}`, (x) => {
        (s.l ??= {})[l] = x;
        out.textContent = this.fmt(c, x);
        this.changed(false);
        this.paintSel();
      });
      const clear = btn("recipe-x", "×", `Clear the lock on ${this.laneName(lane)}`);
      clear.disabled = !has;
      clear.addEventListener("click", () => {
        if (s.l) delete s.l[l];
        if (s.l && !Object.keys(s.l).length) delete s.l;
        this.changed();
      });
      line.append(input, out, clear);
      locks.append(line);
    });
    body.append(locks);
  }

  /** Repaint the selected step's cell (after a change that does not redraw). */
  private paintSel(): void {
    const i = this.selStep;
    if (i === null) return;
    const c = this.cells[this.sel]?.[i - this.page * STEPS_PER_PAGE];
    if (c) this.paintCell(c, this.tp.steps[i], this.tp, this.sel, i);
  }

  private trackEditor(body: HTMLElement): void {
    const tp = this.tp;
    const ts = this.state.tracks[this.sel];
    const p = this.pat;
    body.append(el("h3", "recipe-sub", `Track ${this.sel + 1} in pattern ${this.state.pattern + 1}`));
    const row = el("div", "recipe-fields");
    const note = el("input");
    note.value = noteName(tp.note);
    note.setAttribute("aria-label", "Track note");
    note.addEventListener("change", () => {
      const n = parseNote(note.value);
      if (!Number.isNaN(n)) tp.note = n;
      this.changed();
    });
    row.append(
      field("Length", number(tp.len, 1, MAX_STEPS, "Length (steps)", (v) => ((tp.len = v), this.changed()))),
      field("Speed", select(SPEED_NAMES.map((n, i): [string, string] => [String(i), n]), String(tp.speed), "Speed", (v) => ((tp.speed = Number(v)), this.changed()))),
      field("Note", note),
      field("Velocity", number(tp.vel, 1, 127, "Track velocity", (v) => ((tp.vel = v), this.changed()))),
      field("Gate", select(GATES.map((g): [string, string] => [String(g), gateName(g)]), String(tp.gate), "Track gate", (v) => ((tp.gate = Number(v)), this.changed()))),
      field("Transpose", number(ts.transpose, -48, 48, "Transpose (semitones, every pattern)", (v) => ((ts.transpose = v), this.changed()))),
    );
    // On an outside device: the program it switches to when this pattern starts (DK12.6).
    if (ts.target !== null && this.env.items().some((i) => i.slot === ts.target && i.channel !== undefined))
      row.append(
        field(
          "Program",
          select(
            [["", "— none —"], ...Array.from({ length: 128 }, (_, n): [string, string] => [String(n), String(n + 1)])],
            tp.pc === undefined ? "" : String(tp.pc),
            "Program change when this pattern starts",
            (v) => {
              if (v === "") delete tp.pc;
              else tp.pc = Number(v);
              this.changed();
            },
          ),
        ),
      );
    body.append(row);
    const prow = el("div", "recipe-fields");
    const swingOut = el("output", "", `${p.swing} %`);
    const sw = field(
      "Swing",
      slider(p.swing, 50, 80, 1, "Swing (pattern)", (v) => {
        p.swing = v;
        swingOut.textContent = `${v} %`;
        this.changed(false);
      }),
    );
    sw.append(swingOut);
    prow.append(
      sw,
      field(
        "Pattern length",
        select(
          [["0", "Longest track"], ...[16, 32, 48, 64, 128, 256].map((n): [string, string] => [String(n), `${n} sixteenths`])],
          String(p.cycle),
          "Pattern length (when the next pattern starts)",
          (v) => ((p.cycle = Number(v)), this.changed()),
        ),
      ),
    );
    body.append(prow);
    // Tools.
    const tools = el("div", "recipe-tools");
    const hits = number(4, 0, MAX_STEPS, "Euclid hits", () => {});
    const rot = number(0, 0, MAX_STEPS - 1, "Euclid rotation", () => {});
    const eu = btn("", "Euclid fill", "Fill the track with a Euclidean rhythm", "Spread the hits as evenly as can be over the track's length (steps already on keep their settings)");
    eu.addEventListener("click", () => {
      const r = euclid(Number(hits.value), tp.len, Number(rot.value));
      const old = tp.steps;
      tp.steps = {};
      r.forEach((on, i) => {
        if (on) tp.steps[i] = old[i] ?? {};
      });
      this.changed();
    });
    const shift = (d: number) => {
      const old = tp.steps;
      tp.steps = {};
      for (const [k, v] of Object.entries(old)) if (Number(k) < tp.len) tp.steps[(((Number(k) + d) % tp.len) + tp.len) % tp.len] = v;
      this.changed();
    };
    const left = btn("", "◀ Shift", "Shift the track one step earlier");
    left.addEventListener("click", () => shift(-1));
    const right = btn("", "Shift ▶", "Shift the track one step later");
    right.addEventListener("click", () => shift(1));
    const rev = btn("", "Reverse", "Reverse the track");
    rev.addEventListener("click", () => {
      const old = tp.steps;
      tp.steps = {};
      for (const [k, v] of Object.entries(old)) if (Number(k) < tp.len) tp.steps[tp.len - 1 - Number(k)] = v;
      this.changed();
    });
    const vary = btn("", "Vary velocity", "Give every step a random velocity around the track's");
    vary.addEventListener("click", () => {
      for (const s of Object.values(tp.steps)) s.v = Math.max(1, Math.min(127, Math.round(tp.vel + (this.rng.next() - 0.5) * 50)));
      this.changed();
    });
    const clear = btn("", "Clear track", "Remove every step of this track in this pattern");
    clear.addEventListener("click", () => {
      tp.steps = {};
      this.selStep = null;
      this.changed();
    });
    const copy = btn("", "Copy track");
    copy.addEventListener("click", () => {
      this.clip = { kind: "track", data: JSON.parse(JSON.stringify(tp)) };
      this.status.textContent = `Track ${this.sel + 1} copied.`;
    });
    const paste = btn("", "Paste track");
    paste.addEventListener("click", () => {
      if (this.clip?.kind !== "track") return void (this.status.textContent = "Copy a track first.");
      this.pat.tracks[this.sel] = JSON.parse(JSON.stringify(this.clip.data)) as TrackPattern;
      this.changed();
    });
    const copyPage = btn("", "Copy page", "Copy this page's 16 steps of the track");
    copyPage.addEventListener("click", () => {
      const d: Record<string, StepState> = {};
      for (let j = 0; j < STEPS_PER_PAGE; j++) {
        const s = tp.steps[this.page * STEPS_PER_PAGE + j];
        if (s) d[j] = JSON.parse(JSON.stringify(s)) as StepState;
      }
      this.clip = { kind: "page", data: d };
      this.status.textContent = "Page copied.";
    });
    const pastePage = btn("", "Paste page", "Paste 16 steps onto this page of the track");
    pastePage.addEventListener("click", () => {
      if (this.clip?.kind !== "page") return void (this.status.textContent = "Copy a page first.");
      const d = this.clip.data as Record<string, StepState>;
      for (let j = 0; j < STEPS_PER_PAGE; j++) {
        const i = this.page * STEPS_PER_PAGE + j;
        if (d[j]) tp.steps[i] = JSON.parse(JSON.stringify(d[j])) as StepState;
        else delete tp.steps[i];
      }
      this.changed();
    });
    const clearPat = btn("", "Clear pattern", "Empty the whole pattern (every track)");
    clearPat.addEventListener("click", () => {
      this.state.patterns[this.state.pattern] = patternState();
      this.selStep = null;
      this.changed();
    });
    tools.append(field("Hits", hits), field("Rotate", rot), eu, left, right, rev, vary, copy, paste, copyPage, pastePage, clear, clearPat);
    body.append(tools);
    body.append(el("p", "recipe-note", "Shift-click a pattern number to copy this pattern there."));
  }

  private controlOf(d: DestState): ControlDef | undefined {
    const slot = d.slot ?? this.state.tracks[this.sel].target;
    if (slot === null) return undefined;
    return this.env.items().find((i) => i.slot === slot)?.controls.find((c) => c.id === d.control);
  }

  private laneName(d: DestState): string {
    const slot = d.slot ?? this.state.tracks[this.sel].target;
    const item = this.env.items().find((i) => i.slot === slot);
    const c = item?.controls.find((x) => x.id === d.control);
    return `${d.slot === null ? "" : `${item?.name ?? "?"} · `}${c?.label ?? d.control}`;
  }

  private baseOf(c: ControlDef): number {
    const d = c.default;
    return typeof d === "boolean" ? Number(d) : (d ?? range(c)[0]);
  }

  private fmt(c: ControlDef, v: number): string {
    if (c.kind === "switch" || typeof c.default === "boolean") return v >= 0.5 ? "on" : "off";
    try {
      return formatValue(c, v);
    } catch {
      return v.toFixed(2);
    }
  }

  /** An item menu (own target first) and a control menu for a lane or LFO. */
  private destPickers(d: DestState, filter: (c: ControlDef) => boolean, label: string, on: () => void): HTMLElement[] {
    const items = this.env.items().filter((i) => i.slot !== this.slot && i.controls.some(filter));
    const own = this.state.tracks[this.sel].target;
    const item = select(
      [["", own === null ? "Track's item (none)" : "Track's item"], ...items.map((i): [string, string] => [String(i.slot), i.name])],
      d.slot === null ? "" : String(d.slot),
      `${label}: item`,
      (v) => {
        d.slot = v === "" ? null : Number(v);
        const cs = this.controlsAt(d.slot ?? own).filter(filter);
        if (!cs.some((c) => c.id === d.control)) d.control = cs[0]?.id ?? "";
        on();
      },
    );
    const cs = this.controlsAt(d.slot ?? own).filter(filter);
    const control = el("select");
    control.setAttribute("aria-label", `${label}: control`);
    let group: HTMLOptGroupElement | undefined;
    let section = "";
    for (const c of cs) {
      if (c.section !== section || !group) {
        section = c.section;
        group = el("optgroup");
        group.label = section.replace(/_/g, " ");
        control.append(group);
      }
      group.append(new Option(c.label, c.id));
    }
    if (!cs.length) control.add(new Option("— no controls —", ""));
    control.value = d.control;
    control.addEventListener("change", () => {
      d.control = control.value;
      on();
    });
    return [item, control];
  }

  private controlsAt(slot: number | null): readonly ControlDef[] {
    return slot === null ? [] : (this.env.items().find((i) => i.slot === slot)?.controls ?? []);
  }

  private locksEditor(body: HTMLElement): void {
    const tp = this.tp;
    body.append(el("h3", "recipe-sub", `Track ${this.sel + 1}: lock lanes`));
    body.append(el("p", "recipe-note", "A lane is any control of any item. Drag up and down in a step's box to set its value there (a lock trig is made on an empty step); double-click clears. A lock holds until the track's next trig, then the control goes back to its knob."));
    tp.lanes.forEach((lane, l) => {
      const c = this.controlOf(lane);
      const line = el("div", "recipe-lane");
      line.append(
        ...this.destPickers(lane, lockable, `Lane ${l + 1}`, () => {
          // A lane now aimed elsewhere drops the values it had.
          for (const s of Object.values(tp.steps)) if (s.l) delete s.l[l];
          this.changed();
        }),
      );
      const rm = btn("recipe-x", "×", `Remove lane ${l + 1}`);
      rm.addEventListener("click", () => {
        tp.lanes.splice(l, 1);
        for (const s of Object.values(tp.steps)) {
          if (!s.l) continue;
          const next: Record<string, number> = {};
          for (const [k, v] of Object.entries(s.l)) {
            const n = Number(k);
            if (n < l) next[n] = v;
            else if (n > l) next[n - 1] = v;
          }
          s.l = next;
          if (!Object.keys(next).length) delete s.l;
        }
        this.changed();
      });
      line.append(rm);
      const bars = el("div", "recipe-lane-bars");
      for (let j = 0; j < STEPS_PER_PAGE; j++) {
        const i = this.page * STEPS_PER_PAGE + j;
        const box = el("div", "recipe-bar-cell");
        box.dataset.step = String(i);
        if (i >= tp.len || !c) {
          box.classList.add("off-end");
          bars.append(box);
          continue;
        }
        const [lo, hi] = range(c);
        const fill = el("span", "recipe-bar-fill");
        const show = () => {
          const v = tp.steps[i]?.l?.[l];
          box.classList.toggle("set", v !== undefined);
          fill.style.height = v === undefined ? "0" : `${Math.max(4, ((v - lo) / (hi - lo || 1)) * 100)}%`;
          box.title = `Step ${i + 1}: ${v === undefined ? "no lock" : this.fmt(c, v)}`;
        };
        show();
        box.append(fill);
        const setAt = (y: number) => {
          const r = box.getBoundingClientRect();
          let v = lo + (1 - Math.min(1, Math.max(0, (y - r.top) / r.height))) * (hi - lo);
          if (c.levels) v = lo + Math.round(((v - lo) / (hi - lo)) * (c.levels - 1)) * ((hi - lo) / (c.levels - 1));
          if (c.kind === "switch") v = v >= 0.5 ? 1 : 0;
          const s = (tp.steps[i] ??= { t: 2 });
          (s.l ??= {})[l] = v;
          show();
          this.changed(false);
          this.paintCellAt(i);
        };
        box.addEventListener("pointerdown", (e) => {
          e.preventDefault();
          box.setPointerCapture(e.pointerId);
          setAt(e.clientY);
          const move = (m: PointerEvent) => setAt(m.clientY);
          const up = () => {
            box.removeEventListener("pointermove", move);
            box.removeEventListener("pointerup", up);
            this.render();
          };
          box.addEventListener("pointermove", move);
          box.addEventListener("pointerup", up);
        });
        box.addEventListener("dblclick", () => {
          const s = tp.steps[i];
          if (s?.l) {
            delete s.l[l];
            if (!Object.keys(s.l).length) delete s.l;
            // A lock trig with nothing left to lock goes.
            if (s.t === 2 && !s.l) delete tp.steps[i];
          }
          this.changed();
        });
        bars.append(box);
      }
      line.append(bars);
      body.append(line);
    });
    const add = btn("recipe-add-lane", "+ Lane", "Add a lock lane");
    add.disabled = tp.lanes.length >= MAX_LANES;
    add.addEventListener("click", () => {
      const own = this.state.tracks[this.sel].target;
      const first = this.controlsAt(own).find(lockable) ?? this.env.items().flatMap((i) => i.controls).find(lockable);
      const slot = own !== null && this.controlsAt(own).some(lockable) ? null : (this.env.items().find((i) => i.slot !== this.slot && i.controls.some(lockable))?.slot ?? null);
      tp.lanes.push({ slot, control: (slot === null ? first : this.controlsAt(slot).find(lockable))?.id ?? "" });
      this.changed();
    });
    body.append(add);
  }

  private paintCellAt(i: number): void {
    const c = this.cells[this.sel]?.[i - this.page * STEPS_PER_PAGE];
    if (c) this.paintCell(c, this.tp.steps[i], this.tp, this.sel, i);
  }

  private lfoEditor(body: HTMLElement): void {
    const tp = this.tp;
    body.append(el("h3", "recipe-sub", `Track ${this.sel + 1}: LFOs`));
    for (let j = 0; j < MAX_LFOS; j++) {
      const lf = tp.lfos[j];
      const box = el("div", "recipe-lfo");
      const on = el("input");
      on.type = "checkbox";
      on.checked = !!lf;
      on.setAttribute("aria-label", `LFO ${j + 1} on`);
      on.addEventListener("change", () => {
        if (on.checked) {
          const own = this.state.tracks[this.sel].target;
          const c = this.controlsAt(own).find(modulable);
          const other = c ? undefined : this.env.items().find((i) => i.slot !== this.slot && i.controls.some(modulable));
          const nl: LfoState = { slot: c ? null : (other?.slot ?? null), control: (c ?? other?.controls.find(modulable))?.id ?? "", wave: 0, rate: 16, depth: 0.25, mode: 0, phase: 0 };
          tp.lfos[j] = nl;
          tp.lfos = tp.lfos.filter(Boolean);
        } else tp.lfos.splice(j, 1);
        this.changed();
      });
      box.append(field(`LFO ${j + 1}`, on));
      if (lf) {
        const depthOut = el("output", "", `${Math.round(lf.depth * 100)} %`);
        const depth = field(
          "Depth",
          slider(Math.round(lf.depth * 100), -100, 100, 1, `LFO ${j + 1} depth (% of the control's range)`, (v) => {
            lf.depth = v / 100;
            depthOut.textContent = `${v} %`;
            this.changed(false);
          }),
        );
        depth.append(depthOut);
        box.append(
          ...this.destPickers(lf, modulable, `LFO ${j + 1}`, () => this.changed()),
          field("Wave", select(WAVE_NAMES.map((n, i): [string, string] => [String(i), n]), String(lf.wave), `LFO ${j + 1} wave`, (v) => ((lf.wave = Number(v)), this.changed()))),
          field("Cycle", select(RATES.map((r): [string, string] => [String(r), `${r} step${r > 1 ? "s" : ""}`]), String(lf.rate), `LFO ${j + 1} cycle length`, (v) => ((lf.rate = Number(v)), this.changed()))),
          depth,
          field("Mode", select(LFO_MODE_NAMES.map((n, i): [string, string] => [String(i), n]), String(lf.mode), `LFO ${j + 1} mode`, (v) => ((lf.mode = Number(v)), this.changed()))),
          field("Phase", slider(lf.phase, 0, 1, 0.01, `LFO ${j + 1} start phase`, (v) => ((lf.phase = v), this.changed(false)))),
        );
      }
      body.append(box);
      if (!lf) break;
    }
    body.append(el("p", "recipe-note", "Free runs from the pattern's start; Trig restarts on each note; Hold takes a value at each note; One shot runs once from each note. An LFO moves the control around where its knob (or a lock) puts it."));
  }
}
