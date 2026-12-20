// The common item hook (DK14.1, D-202): what any desk item can do, asked of the item
// instead of tested on its class. Scenes, each item's sound over a reload, RECIPE's,
// FERMENT's and TIMER's lists of items and SUPPER go through it. Built here from an item's
// parts (its definition, panel, programs, engine, face), so no item kind is named.

import type { Synth } from "../kit/audio/synth";
import type { ControlDef, InstrumentDef } from "../kit/instrument";
import type { NoteSink } from "../kit/input/notes";
import { DUMMY_PLUG, fromDict, patchControls, type Cables, type Data, type Params } from "../kit/programs/patch";
import type { Dest } from "../kit/seq/model";
import type { Panel } from "../kit/ui/panel";
import type { ProgramsView } from "../kit/ui/programs";
import type { ItemSound } from "./scenes";

/** A step sequencer of the item's own that TIMER can drive (DK13.2): its step count and
 * the indicator that shows its step; its controls have ADVANCE, TRIGGER and RUN. */
export interface StepTarget {
  steps: number;
  light: number;
}

/** A stored program of an item: its id and name. */
export interface ProgramRef {
  id: string;
  name: string;
}

/** A sound as the host applies it to an engine on a frame (DK14.2): parameter values by
 * the engine's index, every input jack's cable (input index, output index or -1), data
 * blocks by index. */
export interface EngineSound {
  sets: [number, number][];
  cables: [number, number][];
  data: { k: number; values: number[] }[];
}

export interface ItemHook {
  /** The controls a sequencer may lock or move and SUPPER may set or press. */
  controls(): readonly ControlDef[];
  /** Where notes for it go (the computer keys, MIDI, a sequencer's track); absent: none. */
  keys?(): NoteSink | undefined;
  /** A sequencer track may play it (RECIPE takes notes in but plays none). */
  readonly plays: boolean;
  /** It runs in the host (an engine started, a sequencer attached). */
  running(): boolean;
  /** Control `control` as a host destination; for an outside device, on MIDI channel
   * `channel` (absent or null: its own). */
  dest(control: string, channel?: number | null): Dest | undefined;
  /** The host's aim for notes on `channel` (an outside device has one per channel). */
  aim?(channel: number | null): number;
  /** Its own MIDI channel (an outside device). */
  channel?(): number;
  /** Its whole sound now; undefined: it keeps none (Output, Input). */
  sound(): ItemSound | undefined;
  /** Put a checked sound back. */
  restore(s: ItemSound): void;
  /** A sound as what the host applies on a frame; undefined: not running, or a sound only
   * the page can put back (a sequencer's or a face's own state). */
  compile?(s: ItemSound): EngineSound | undefined;
  /** Show a sound the host already applied (panel, program name), not sending it again. */
  reflect?(s: ItemSound): void;
  /** Its stored programs, and one as a sound. */
  programs?(): ProgramRef[];
  program?(id: string): ItemSound | undefined;
  /** Its own step sequencer, which TIMER can drive. */
  readonly steps?: StepTarget;
  /** A pattern sequencer (RECIPE): how many patterns, and one cued on its face (a song
   * started it in the host, DK14.4). */
  readonly patterns?: { count: number; cue(pattern: number): void };
  /** The item it plays notes into, for a sequencer that plays one item (FERMENT): the desk
   * keeps chains of them from looping (DK11.7). */
  target?(): number | null;
  /** The desk's items changed: a sequencer lists them anew. */
  itemsChanged?(): void;
}

/** A control of `synth` as a destination: its index and range (switches 0..1). */
export function engineDest(synth: Synth | undefined, controls: readonly ControlDef[], id: string, slot: number): Dest | undefined {
  const c = controls.find((x) => x.id === id);
  if (!synth || !c) return undefined;
  try {
    const param = synth.indexOf(id);
    const flag = c.kind === "switch" || typeof c.default === "boolean";
    return { slot, param, min: flag ? 0 : (c.min ?? 0), max: flag ? 1 : (c.max ?? 1) };
  } catch {
    return undefined;
  }
}

const num = (v: number | boolean | undefined) => (typeof v === "boolean" ? Number(v) : (v ?? 0));

/** Control values as engine sets (unknown ids left out). */
function valueSets(synth: Synth, values: Record<string, number | boolean>): [number, number][] {
  const out: [number, number][] = [];
  for (const [id, v] of Object.entries(values)) {
    try {
      out.push([synth.indexOf(id), num(v)]);
    } catch {
      // not the engine's (a page-only control)
    }
  }
  return out;
}

/** A program's cables as every input's (input index, output index; -1 none). */
export function cableSets(def: InstrumentDef<unknown>, cables: Cables): [number, number][] {
  const jacks = def.jacks ?? [];
  const outs = jacks.filter((j) => j.direction === "out").map((j) => j.id);
  return jacks
    .filter((j) => j.direction === "in")
    .map((j, i): [number, number] => {
      const c = cables[j.id];
      return [i, !c ? -1 : c === DUMMY_PLUG ? outs.length : outs.indexOf(c)];
    });
}

/** A program's data blocks by their index in the definition. */
function dataSets(def: InstrumentDef<unknown>, data: Data): { k: number; values: number[] }[] {
  return (def.data ?? []).flatMap((b, k) => (data[b.id] && !b.memory ? [{ k, values: data[b.id] }] : []));
}

/** An instrument's patch as engine sets: every programmable control, cables and data. */
export function compilePatch(def: InstrumentDef<unknown>, synth: Synth, params: Params, cables: Cables, data: Data): EngineSound {
  const sets: [number, number][] = [];
  for (const c of patchControls(def)) {
    const v = params[c.id];
    if (v !== undefined) sets.push([synth.indexOf(c.id), num(v)]);
  }
  return { sets, cables: cableSets(def, cables), data: dataSets(def, data) };
}

/** The hook of an item with an engine and a panel: an instrument (with programs), a pedal
 * (control values, maybe a face of its own) or a panel-only preview (no engine). */
export function engineHook(o: {
  slot: number;
  def: InstrumentDef<unknown> | { controls: readonly ControlDef[] };
  panel: Panel;
  synth(): Synth | undefined;
  programs?: () => ProgramsView;
  keys?: () => NoteSink | undefined;
  /** A face's own state (a pedal's, DK5.1). */
  face?: { state(): unknown; restore(s: unknown): void };
  steps?: StepTarget;
}): ItemHook {
  const full = "id" in o.def ? (o.def as InstrumentDef<unknown>) : undefined;
  const hook: ItemHook = {
    controls: () => o.def.controls,
    plays: !!o.keys,
    running: () => !!o.synth(),
    dest: (id) => engineDest(o.synth(), o.def.controls, id, o.slot),
    sound: () => {
      if (o.programs) return o.programs().snapshot();
      const s: ItemSound = { values: Object.fromEntries(o.panel.values()) };
      const face = o.face?.state();
      if (face !== undefined) s.face = face;
      return s;
    },
    restore: (st) => {
      if (st.patch !== undefined && o.programs) o.programs().restore({ program: st.program, patch: st.patch });
      else if (st.values) for (const [id, v] of Object.entries(st.values)) o.panel.set(id, v, true);
      if (o.face) o.face.restore(st.face);
    },
    compile: (st) => {
      const synth = o.synth();
      if (!synth) return undefined;
      if (st.patch !== undefined && full) {
        const p = fromDict(st.patch, full);
        return compilePatch(full, synth, p.params, p.cables, p.data);
      }
      // A face's own state is the page's: the host cannot apply it.
      if (st.face !== undefined && o.face) return undefined;
      return { sets: valueSets(synth, st.values ?? {}), cables: [], data: [] };
    },
    reflect: (st) => {
      if (st.patch !== undefined && o.programs) o.programs().reflect({ program: st.program, patch: st.patch });
      else if (st.values) for (const [id, v] of Object.entries(st.values)) o.panel.set(id, v);
    },
    steps: o.steps,
  };
  if (o.keys) hook.keys = o.keys;
  if (o.programs) {
    hook.programs = () => o.programs!().list();
    hook.program = (id) => o.programs!().snapshotOf(id);
  }
  return hook;
}

/** The hook of a sequencer or an outside device: notes in, a state of its own. */
export function stateHook(o: {
  keys?: () => NoteSink | undefined;
  plays: boolean;
  running(): boolean;
  state(): unknown;
  restore(s: unknown): void;
  controls?: () => readonly ControlDef[];
  dest?: (control: string, channel?: number | null) => Dest | undefined;
  aim?: (channel: number | null) => number;
  channel?: () => number;
  target?: () => number | null;
  itemsChanged?: () => void;
  patterns?: { count: number; cue(pattern: number): void };
}): ItemHook {
  const hook: ItemHook = {
    patterns: o.patterns,
    controls: o.controls ?? (() => []),
    plays: o.plays,
    running: o.running,
    dest: o.dest ?? (() => undefined),
    sound: () => ({ face: o.state() }),
    restore: (st) => {
      if (st.face !== undefined) o.restore(st.face);
    },
  };
  if (o.keys) hook.keys = o.keys;
  if (o.aim) hook.aim = o.aim;
  if (o.channel) hook.channel = o.channel;
  if (o.target) hook.target = o.target;
  if (o.itemsChanged) hook.itemsChanged = o.itemsChanged;
  return hook;
}

/** The hook of an item that keeps no sound and takes no notes (Output, Input). */
export const QUIET_HOOK: ItemHook = {
  controls: () => [],
  plays: false,
  running: () => false,
  dest: () => undefined,
  sound: () => undefined,
  restore: () => {},
};
