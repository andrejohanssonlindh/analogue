// DK13.2 (D-197): TIMER on the desk, a step-order clock. It drives another item's own step
// sequencer (Kettle's): the host holds the item's RUN off and sends its ADVANCE and TRIGGER
// on TIMER's steps (kit/seq/timer.ts). The face: RUN, RESET, the clock, what it plays, its
// knobs (a kit panel), a row of the eight steps (lit where the target plays, picks the step
// to edit) and the picked step's MICRO and PLAYS; CUSTOM's steps. Notes come in from its
// MIDI channel, the computer keys, or a RECIPE track aimed at it.

import type { EngineHost } from "../../kit/audio/host";
import type { ControlDef, SectionDef } from "../../kit/instrument";
import { NoteRouter, type NoteSink } from "../../kit/input/notes";
import { TimerClient } from "../../kit/seq/client";
import {
  MICRO_MAX,
  PLAYS_MAX,
  TIMER_CUSTOM_MAX,
  TIMER_PATTERN_NAMES,
  TIMER_RATE_NAMES,
  TIMER_STEPS,
  TimerPattern,
  timerProgram,
  type TimerProgram,
} from "../../kit/seq/timer";
import type { TimerReport } from "../../kit/seq/timer-core";
import { Panel, type Value } from "../../kit/ui/panel";
import type { Resolver } from "../recipe/state";
import type { SlotModule } from "../slot";
import "./timer.css";
import { stateHook, type ItemHook } from "../hook";

/** An item TIMER can drive: its step count and the indicator that tells its step. */
export interface TimerTarget {
  slot: number;
  name: string;
  steps: number;
  light: number;
}

/** What TIMER uses of the desk. */
export interface TimerEnv {
  /** The items whose sequencer it can drive. */
  targets(): TimerTarget[];
  resolver: Resolver;
  /** The item in `slot` follows the desk clock (it would start itself at PLAY). */
  clocked(slot: number): boolean;
  unclock(slot: number): void;
  changed(): void;
}

const SECTIONS: readonly SectionDef[] = [
  { id: "clock", label: "Clock" },
  { id: "pattern", label: "Play" },
];
const knob = (id: string, label: string, section: string, min: number, max: number, def: number, levels: number): ControlDef => ({
  id,
  label,
  section,
  kind: "knob",
  scope: "patch",
  programmable: false,
  min,
  max,
  default: def,
  levels,
});
const sw = (id: string, label: string, section: string): ControlDef => ({ id, label, section, kind: "switch", scope: "patch", programmable: false, default: false });
export const TIMER_CONTROLS: readonly ControlDef[] = [
  knob("tempo", "Tempo", "clock", 20, 300, 120, 281),
  knob("rate", "Rate", "clock", 0, TIMER_RATE_NAMES.length - 1, 0, TIMER_RATE_NAMES.length),
  knob("pattern", "Pattern", "pattern", 0, TIMER_PATTERN_NAMES.length - 1, 0, TIMER_PATTERN_NAMES.length),
  knob("length", "Length", "pattern", 1, TIMER_STEPS, TIMER_STEPS, TIMER_STEPS),
  sw("swing", "Swing", "pattern"),
  sw("micro", "Micro", "pattern"),
  sw("multi", "Multi", "pattern"),
];
const int = (v: Value) => Math.round(Number(v));
function format(c: ControlDef, v: number): string | undefined {
  switch (c.id) {
    case "tempo":
      return `${int(v)} BPM`;
    case "rate":
      return TIMER_RATE_NAMES[int(v)];
    case "pattern":
      return TIMER_PATTERN_NAMES[int(v)];
    case "length":
      return `${int(v)} step${int(v) === 1 ? "" : "s"}`;
    default:
      return undefined;
  }
}

export interface TimerState {
  v: 1;
  /** The desk slot it drives; null none. */
  target: number | null;
  /** RUN. */
  on: boolean;
  /** Its own clock (TEMPO), not the desk's. */
  own: boolean;
  seed: number;
  /** Bumped each time SHUFFLE is picked. */
  shuffle: number;
  /** Each step's microtiming (−60..60) and plays (1..8). */
  micro: number[];
  plays: number[];
  /** CUSTOM's steps (0..7), up to 16. */
  custom: number[];
  values: Record<string, number | boolean>;
}

export function timerState(): TimerState {
  return {
    v: 1,
    target: null,
    on: true,
    own: false,
    seed: 1,
    shuffle: 0,
    micro: Array(TIMER_STEPS).fill(0),
    plays: Array(TIMER_STEPS).fill(1),
    custom: [],
    values: Object.fromEntries(TIMER_CONTROLS.map((c) => [c.id, c.default!])),
  };
}

const obj = (v: unknown): v is Record<string, unknown> => typeof v === "object" && v !== null && !Array.isArray(v);
const intIn = (v: unknown, lo: number, hi: number): v is number => typeof v === "number" && Number.isInteger(v) && v >= lo && v <= hi;

/** A saved or imported state, checked and repaired; a string says why it cannot be read. */
export function cleanTimer(x: unknown): TimerState | string {
  if (!obj(x) || x.v !== 1) return "not a Timer state";
  const s = timerState();
  if (intIn(x.target, 0, 63)) s.target = x.target;
  if (typeof x.on === "boolean") s.on = x.on;
  if (typeof x.own === "boolean") s.own = x.own;
  if (intIn(x.seed, 1, 0x7fffffff)) s.seed = x.seed;
  if (intIn(x.shuffle, 0, 0x7fffffff)) s.shuffle = x.shuffle;
  const each = (v: unknown, lo: number, hi: number, into: number[]) => {
    if (!Array.isArray(v)) return;
    for (let i = 0; i < TIMER_STEPS; i++) if (intIn(v[i], lo, hi)) into[i] = v[i] as number;
  };
  each(x.micro, -MICRO_MAX, MICRO_MAX, s.micro);
  each(x.plays, 1, PLAYS_MAX, s.plays);
  if (Array.isArray(x.custom)) s.custom = x.custom.filter((k): k is number => intIn(k, 0, TIMER_STEPS - 1)).slice(0, TIMER_CUSTOM_MAX);
  if (obj(x.values))
    for (const c of TIMER_CONTROLS) {
      const v = x.values[c.id];
      if (c.kind === "switch") {
        if (typeof v === "boolean") s.values[c.id] = v;
      } else if (typeof v === "number" && Number.isFinite(v)) s.values[c.id] = Math.min(c.max!, Math.max(c.min!, v));
    }
  return s;
}

/** The program the host plays. */
export function compileTimer(s: TimerState, z: Resolver, t: TimerTarget | undefined): TimerProgram {
  const p = timerProgram();
  const v = s.values;
  p.on = s.on;
  p.own = s.own;
  p.bpm = int(v.tempo);
  p.rate = int(v.rate);
  p.pattern = int(v.pattern) as TimerPattern;
  p.length = int(v.length);
  p.swing = v.swing === true;
  p.micro = v.micro === true;
  p.multi = v.multi === true;
  p.microSteps = [...s.micro];
  p.plays = [...s.plays];
  p.custom = [...s.custom];
  p.seed = s.seed;
  p.shuffle = s.shuffle;
  if (t && s.target === t.slot && z.plays(t.slot)) {
    const adv = z.dest(t.slot, "advance");
    const trig = z.dest(t.slot, "trigger");
    const run = z.dest(t.slot, "run");
    if (adv && trig) {
      p.slot = t.slot;
      p.steps = t.steps;
      p.light = t.light;
      p.advance = adv.param;
      p.trigger = trig.param;
      if (run) p.hold = { slot: run.slot, param: run.param, min: 0, max: 1 };
    }
  }
  return p;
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

const PATTERN_HELP = [
  "NORMAL: the steps in order, 1 to LENGTH.",
  "REVERSE: the steps backwards, LENGTH to 1.",
  "BOUNCE: forwards, then back (the end steps once).",
  "ODD/EVEN: the odd steps, then the even ones.",
  "SHUFFLE: the steps in a shuffled order, kept; pick SHUFFLE again for another.",
  "RANDOM: any step, each time.",
  "CUSTOM: your own order of up to 16 steps: press RECORD, then the steps.",
];

export class TimerModule implements SlotModule {
  private ownHook?: ItemHook;
  /** What it can do, for scenes, sequencers and SUPPER (DK14.1). */
  get hook(): ItemHook {
    return (this.ownHook ??= stateHook({ keys: () => this.input, plays: true, running: () => this.attached, state: () => this.saveState(), restore: (s) => this.restoreState(s), itemsChanged: () => this.itemsChanged() }));
  }
  readonly id = "timer";
  readonly jacks = [];
  readonly panel: Panel;
  readonly header: HTMLElement[] = [];
  /** Notes from its MIDI channel and the computer keys. */
  readonly router = new NoteRouter();
  readonly input: NoteSink;
  state: TimerState = timerState();
  /** The step the editor shows (0..7). */
  editing = 0;
  /** CUSTOM: the step buttons add to its steps. */
  recording = false;
  private client?: TimerClient;
  private host?: EngineHost;
  private report?: TimerReport;
  private sendQueued = false;
  private readonly runBtn: HTMLButtonElement;
  private readonly clockSel: HTMLSelectElement;
  private readonly targetBox: HTMLElement;
  private readonly note: HTMLElement;
  private readonly stepBtns: HTMLButtonElement[] = [];
  private readonly editLabel: HTMLElement;
  private readonly microIn: HTMLInputElement;
  private readonly microOut: HTMLOutputElement;
  private readonly playsSel: HTMLSelectElement;
  private readonly customBox: HTMLElement;
  private readonly customText: HTMLElement;
  private readonly recordBtn: HTMLButtonElement;
  private readonly help: HTMLElement;

  constructor(
    readonly slot: number,
    private readonly env: TimerEnv,
  ) {
    this.panel = new Panel({
      def: { sections: SECTIONS, controls: TIMER_CONTROLS },
      look: "scale",
      place: false,
      format,
      onChange: (id, v) => {
        if (id === "pattern" && int(v) === TimerPattern.Shuffle && int(this.state.values.pattern) !== TimerPattern.Shuffle) this.state.shuffle++;
        this.state.values[id] = v;
        this.changed();
      },
    });
    this.panel.root.classList.add("timer-panel");

    const top = el("div", "timer-top");
    this.runBtn = btn("timer-run", "RUN", "Timer run", "RUN: plays with the desk's ▶ (DESK clock) or by itself (OWN clock)");
    this.runBtn.addEventListener("click", () => {
      this.state.on = !this.state.on;
      this.changed();
    });
    const reset = btn("timer-reset", "RESET", "Timer reset", "RESET: the pattern's first step next");
    reset.addEventListener("click", () => this.client?.reset());
    this.clockSel = select(
      [
        ["desk", "Desk clock"],
        ["own", "Own clock (Tempo)"],
      ],
      "desk",
      "Timer clock",
      (v) => {
        this.state.own = v === "own";
        this.changed();
      },
    );
    this.targetBox = el("span", "timer-target");
    top.append(this.runBtn, reset, this.clockSel, this.targetBox);
    this.note = el("p", "timer-note");
    this.note.setAttribute("aria-live", "polite");

    const row = el("div", "timer-steps");
    row.setAttribute("role", "group");
    row.setAttribute("aria-label", "Steps");
    for (let i = 0; i < TIMER_STEPS; i++) {
      const b = btn("timer-step", String(i + 1), `Step ${i + 1}`);
      b.addEventListener("click", () => this.stepClicked(i));
      this.stepBtns.push(b);
      row.append(b);
    }

    const editor = el("div", "timer-editor");
    editor.setAttribute("role", "group");
    editor.setAttribute("aria-label", "The picked step");
    this.editLabel = el("span", "timer-edit-label");
    this.microIn = el("input");
    this.microIn.type = "range";
    this.microIn.min = String(-MICRO_MAX);
    this.microIn.max = String(MICRO_MAX);
    this.microIn.step = "1";
    this.microIn.title = "MICRO: this step early (−) or late (+), in 1/180 of a step (±60 is a third of a step)";
    this.microIn.addEventListener("input", () => {
      this.state.micro[this.editing] = Number(this.microIn.value);
      this.changed();
    });
    this.microIn.addEventListener("dblclick", () => {
      this.state.micro[this.editing] = 0;
      this.changed();
    });
    this.microOut = el("output", "timer-micro-out");
    this.playsSel = select(
      [...Array(PLAYS_MAX).keys()].map((k): [string, string] => [String(k + 1), `×${k + 1}`]),
      "1",
      "Step plays",
      (v) => {
        this.state.plays[this.editing] = Number(v);
        this.changed();
      },
    );
    this.playsSel.title = "PLAYS: this step plays on this many steps of the clock before the pattern moves on (with MULTI on)";
    const clearSteps = btn("timer-clear", "Clear steps", "Clear every step's micro and plays");
    clearSteps.addEventListener("click", () => {
      this.state.micro.fill(0);
      this.state.plays.fill(1);
      this.changed();
    });
    const microLabel = el("label", "timer-field");
    microLabel.append(el("span", "timer-field-name", "Micro"), this.microIn, this.microOut);
    const playsLabel = el("label", "timer-field");
    playsLabel.append(el("span", "timer-field-name", "Plays"), this.playsSel);
    editor.append(this.editLabel, microLabel, playsLabel, clearSteps);

    this.customBox = el("div", "timer-custom");
    this.customBox.setAttribute("role", "group");
    this.customBox.setAttribute("aria-label", "Custom steps");
    this.customText = el("span", "timer-custom-steps");
    this.recordBtn = btn("timer-record", "RECORD", "Record custom steps", "RECORD: each step pressed is added to CUSTOM's steps (up to 16)");
    this.recordBtn.addEventListener("click", () => {
      this.recording = !this.recording;
      this.render();
    });
    const clearCustom = btn("timer-clear", "Clear", "Clear custom steps");
    clearCustom.addEventListener("click", () => {
      this.state.custom = [];
      this.changed();
    });
    this.customBox.append(el("span", "timer-field-name", "Custom"), this.customText, this.recordBtn, clearCustom);
    this.help = el("p", "timer-help");

    const head = el("div", "timer");
    head.setAttribute("role", "group");
    head.setAttribute("aria-label", "Timer step-order clock");
    head.append(top, this.note, row, editor, this.customBox, this.help);
    this.panel.root.prepend(head);
    this.input = {
      noteOn: (n, v) => this.client?.input(n, v),
      noteOff: () => {},
      set: () => {},
    };
    this.router.attach(this.input);
    // Each new TIMER its own seed (two on SHUFFLE or RANDOM do not play alike).
    this.state.seed = slot + 1;
    this.restoreState(this.state);
  }

  private stepClicked(i: number): void {
    if (this.recording && int(this.state.values.pattern) === TimerPattern.Custom) {
      if (this.state.custom.length < TIMER_CUSTOM_MAX) this.state.custom.push(i);
      if (this.state.custom.length >= TIMER_CUSTOM_MAX) this.recording = false;
    }
    this.editing = i;
    this.changed();
  }

  private target(): TimerTarget | undefined {
    const t = this.state.target;
    return t === null ? undefined : this.env.targets().find((x) => x.slot === t);
  }

  /** The program the host plays, from the state now. */
  program(): TimerProgram {
    return compileTimer(this.state, this.env.resolver, this.target());
  }

  get position(): TimerReport | undefined {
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

  saveState(): TimerState {
    this.state.values = Object.fromEntries(this.panel.values());
    return JSON.parse(JSON.stringify(this.state)) as TimerState;
  }

  restoreState(x: unknown): void {
    const r = cleanTimer(x);
    if (typeof r === "string") return;
    this.state = r;
    for (const [id, v] of Object.entries(r.values)) this.panel.set(id, v);
    this.changed();
  }

  itemsChanged(): void {
    if (this.state.target !== null && !this.env.targets().some((t) => t.slot === this.state.target)) this.state.target = null;
    this.render();
    this.send();
  }

  async attach(host: EngineHost): Promise<void> {
    if (this.host === host && this.client) return;
    this.host = host;
    this.client = await TimerClient.create(host, this.slot);
    this.client.onReport = (r) => {
      this.report = r;
      this.showSteps();
    };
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

  // ---- Drawing. ----

  render(): void {
    const s = this.state;
    this.runBtn.setAttribute("aria-pressed", String(s.on));
    this.clockSel.value = s.own ? "own" : "desk";
    this.renderTarget();
    const pattern = int(s.values.pattern);
    this.help.textContent = PATTERN_HELP[pattern] ?? "";
    const custom = pattern === TimerPattern.Custom;
    this.customBox.hidden = !custom;
    if (!custom) this.recording = false;
    this.recordBtn.setAttribute("aria-pressed", String(this.recording));
    this.customText.textContent = s.custom.length ? s.custom.map((k) => k + 1).join(" ") : "— none: LENGTH steps in order —";
    const i = this.editing;
    this.editLabel.textContent = `Step ${i + 1}`;
    this.microIn.value = String(s.micro[i]);
    this.microIn.setAttribute("aria-label", `Step ${i + 1} micro`);
    this.microOut.textContent = `${s.micro[i] > 0 ? "+" : ""}${s.micro[i]}`;
    this.playsSel.value = String(s.plays[i]);
    this.playsSel.setAttribute("aria-label", `Step ${i + 1} plays`);
    this.showSteps();
  }

  /** The PLAYS menu as last drawn (its options and value): drawn again only when they change,
   * so a knob turn does not close an open menu or take its focus. */
  private targetKey = "";

  private renderTarget(): void {
    const ts = this.env.targets();
    const key = JSON.stringify([this.state.target, ts.map((x) => [x.slot, x.name])]);
    if (key !== this.targetKey) this.drawTarget(ts);
    this.targetKey = key;
    if (!ts.length) this.note.textContent = "Add a Kettle to the desk: Timer plays its sequencer's steps.";
    else {
      const tgt = this.target();
      if (tgt && this.env.clocked(tgt.slot)) this.note.textContent = `${tgt.name} follows the desk clock: set PLAYS to none and back to give its steps to Timer.`;
      else if (this.note.textContent?.startsWith("Add a")) this.note.textContent = "";
    }
  }

  private drawTarget(ts: TimerTarget[]): void {
    const t = select(
      [["", "— none —"], ...ts.map((x): [string, string] => [String(x.slot), x.name])],
      this.state.target === null ? "" : String(this.state.target),
      "Timer plays",
      (v) => {
        this.state.target = v === "" ? null : Number(v);
        const tgt = this.target();
        if (tgt && this.env.clocked(tgt.slot)) {
          // Its own clock would start it at PLAY: TIMER is its clock now.
          this.env.unclock(tgt.slot);
          this.note.textContent = `${tgt.name} now takes its steps from Timer: it no longer follows the desk clock.`;
        } else this.note.textContent = "";
        this.changed();
      },
    );
    const label = el("label", "timer-field");
    label.append(el("span", "timer-field-name", "Plays"), t);
    this.targetBox.replaceChildren(label);
  }

  private showSteps(): void {
    const r = this.report;
    const s = this.state;
    const len = int(s.values.length);
    const custom = int(s.values.pattern) === TimerPattern.Custom && s.custom.length > 0;
    for (let i = 0; i < TIMER_STEPS; i++) {
      const b = this.stepBtns[i];
      b.classList.toggle("now", !!r?.running && r.step === i);
      b.classList.toggle("out", !custom && i >= len);
      b.setAttribute("aria-pressed", String(i === this.editing));
      const marks: string[] = [];
      if (s.micro[i] !== 0) marks.push(`${s.micro[i] > 0 ? "+" : ""}${s.micro[i]}`);
      if (s.plays[i] > 1) marks.push(`×${s.plays[i]}`);
      b.dataset.marks = marks.join(" ");
    }
  }
}
