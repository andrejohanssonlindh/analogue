// P11.3: the versioned patch format in the browser, the same rules as
// tools/patch_model.py and crates/render/src/patch.rs (P9.2): format "<instrument>-patch",
// version 1..VERSION, keys format/version/name/params only, unknown control ids
// rejected, missing programmable controls take their defaults, switches are booleans,
// knobs finite numbers inside their panel range, snapped to the stored code. An
// instrument with jacks writes version 2, with "cables": {input id: output id} (D-070);
// one with data blocks version 3, with "data": {block id: [numbers]} (J5).

import { instrument, type ControlDef, type DataBlockDef, type InstrumentDef } from "../instrument";

// Every function takes the instrument as an optional last argument (S5.1a: the desk holds
// instruments of different kinds); left out, it is the page's registered instrument.
type Def = InstrumentDef<unknown>;

/** The registered instrument's patch format, e.g. "<id>-patch". */
export const format = (def: Def = instrument()) => `${def.id}-patch`;
export const VERSION = 1;
export const VERSION_CABLES = 2;
export const VERSION_DATA = 3;
/** The registered instrument's patch version: 3 with data blocks, 2 with a patch bay, else 1. */
export const version = (def: Def = instrument()) => (blocks(def).length ? VERSION_DATA : jacksIn(def).length ? VERSION_CABLES : VERSION);
const DECIMALS = 4;

export type Params = Record<string, number | boolean>;
/** Cables: input jack id -> output jack id. */
export type Cables = Record<string, string>;
/** Data blocks: block id -> values (J5). */
export type Data = Record<string, number[]>;

/** The data blocks of a program; `memory` blocks (S5.2) are the instrument's own, not a program's. */
export const blocks = (def: Def = instrument()): readonly DataBlockDef[] => (def.data ?? []).filter((b) => !b.memory);
const round = (x: number) => Math.round(x * 10 ** DECIMALS) / 10 ** DECIMALS + 0;
/** Every block at its default. */
export const defaultData = (def: Def = instrument()): Data => Object.fromEntries(blocks(def).map((b) => [b.id, new Array<number>(b.length).fill(round(b.default))]));

// Jacks that take no cable (J8) are not part of patches.
export const jacksIn = (def: Def = instrument()) => (def.jacks ?? []).filter((j) => j.direction === "in" && j.cable !== false).map((j) => j.id);
export const jacksOut = (def: Def = instrument()) => (def.jacks ?? []).filter((j) => j.direction === "out" && j.cable !== false).map((j) => j.id);

export interface Patch {
  name: string;
  params: Params;
  /** Programmable controls the file did not contain (given their defaults). */
  missing: string[];
  cables: Cables;
  /** Data blocks (format v3); blocks the file lacks are at their defaults ("data:<id>" in missing). */
  data: Data;
}

export class PatchError extends Error {}

/** The registered instrument's programmable controls, in patch order. */
export function patchControls(def: Def = instrument()): readonly ControlDef[] {
  return def.controls.filter((c) => c.scope === "patch");
}
const isSwitch = (c: ControlDef) => c.kind === "switch" || c.kind === "pedal";

export function defaultOf(c: ControlDef): number | boolean {
  return isSwitch(c) ? Boolean(c.default) : (c.default as number);
}

/** Dial value snapped to the stored code, rounded like the Python model. */
export function snap(c: ControlDef, v: number): number {
  let x = v;
  if (c.levels) {
    const k = Math.floor(((v - c.min!) / (c.max! - c.min!)) * (c.levels - 1) + 0.5);
    x = c.min! + (k * (c.max! - c.min!)) / (c.levels - 1);
  }
  const f = 10 ** DECIMALS;
  return Math.round(x * f) / f + 0;
}

export function initParams(def: Def = instrument()): Params {
  return Object.fromEntries(patchControls(def).map((c) => [c.id, defaultOf(c)]));
}

export function fromDict(d: unknown, def: Def = instrument()): Patch {
  if (typeof d !== "object" || d === null || Array.isArray(d)) throw new PatchError("patch must be a JSON object");
  const o = d as Record<string, unknown>;
  const fmt = format(def);
  if (o.format !== fmt) throw new PatchError(`format must be "${fmt}", got ${JSON.stringify(o.format)}`);
  const v = o.version;
  if (typeof v !== "number" || !Number.isInteger(v) || v < 1 || v > version(def)) {
    throw new PatchError(`unsupported version ${JSON.stringify(v)} (this build reads 1..${version(def)})`);
  }
  const keys = ["format", "version", "name", "params", ...(v >= VERSION_CABLES ? ["cables"] : []), ...(v >= VERSION_DATA ? ["data"] : [])];
  const extra = Object.keys(o).filter((k) => !keys.includes(k));
  if (extra.length) throw new PatchError(`unknown keys ${extra.sort().join(", ")}`);
  const cables = o.cables === undefined ? {} : readCables(o.cables, def);
  const name = o.name ?? "";
  if (typeof name !== "string") throw new PatchError("name must be a string");
  const params = o.params ?? {};
  if (typeof params !== "object" || params === null || Array.isArray(params)) throw new PatchError("params must be an object");
  const p = params as Record<string, unknown>;
  const known = new Set(def.controls.map((c) => c.id));
  const unknown = Object.keys(p).filter((k) => !known.has(k)).sort();
  if (unknown.length) throw new PatchError(`unknown control ids ${unknown.join(", ")}`);
  const out: Params = {};
  const missing: string[] = [];
  for (const c of patchControls(def)) {
    if (!(c.id in p)) {
      out[c.id] = defaultOf(c);
      missing.push(c.id);
      continue;
    }
    const x = p[c.id];
    if (isSwitch(c)) {
      if (typeof x !== "boolean") throw new PatchError(`${c.id}: switch value must be true/false, got ${JSON.stringify(x)}`);
      out[c.id] = x;
    } else {
      if (typeof x !== "number" || !Number.isFinite(x)) throw new PatchError(`${c.id}: knob value must be a number, got ${JSON.stringify(x)}`);
      if (x < c.min! || x > c.max!) throw new PatchError(`${c.id}: ${x} outside ${c.min}..${c.max}`);
      out[c.id] = snap(c, x);
    }
  }
  const data = readData(o.data ?? {}, missing, def);
  return { name, params: out, missing, cables, data };
}

/** Validated data blocks; blocks left out take their defaults (named in `missing`). */
export function readData(d: unknown, missing: string[] = [], def: Def = instrument()): Data {
  return readBlocks(d, blocks(def), missing);
}

/** `readData` for a given list of blocks (the program's, or the memory's, S5.2). */
export function readBlocks(d: unknown, list: readonly DataBlockDef[], missing: string[] = []): Data {
  if (typeof d !== "object" || d === null || Array.isArray(d)) throw new PatchError("data must be an object");
  const m = d as Record<string, unknown>;
  const unknown = Object.keys(m).filter((k) => !list.some((b) => b.id === k));
  if (unknown.length) throw new PatchError(`unknown data blocks ${unknown.sort().join(", ")}`);
  const out: Data = Object.fromEntries(list.map((b) => [b.id, new Array<number>(b.length).fill(round(b.default))]));
  for (const b of list) {
    if (!(b.id in m)) {
      missing.push(`data:${b.id}`);
      continue;
    }
    const xs = m[b.id];
    if (!Array.isArray(xs) || xs.length !== b.length) throw new PatchError(`data ${b.id}: length must be ${b.length}`);
    out[b.id] = xs.map((x, k) => {
      if (typeof x !== "number" || !Number.isFinite(x)) throw new PatchError(`data ${b.id}[${k}]: value must be a number, got ${JSON.stringify(x)}`);
      if (x < b.min || x > b.max) throw new PatchError(`data ${b.id}[${k}]: ${x} outside ${b.min}..${b.max}`);
      return round(x);
    });
  }
  return out;
}

/** A dummy plug's "output" in a patch's cables: a plug with no cable, which breaks the
 * input's normal and reads 0 V (S4.3). The engine's index for it is the output count. */
export const DUMMY_PLUG = "none";

/** Validated cables in input jack order. */
export function readCables(c: unknown, def: Def = instrument()): Cables {
  if (typeof c !== "object" || c === null || Array.isArray(c)) throw new PatchError("cables must be an object");
  const ins = jacksIn(def);
  const outs = new Set(jacksOut(def));
  const m = c as Record<string, unknown>;
  for (const [i, o] of Object.entries(m)) {
    if (!ins.includes(i)) throw new PatchError(`cables: unknown input jack ${JSON.stringify(i)}`);
    if (typeof o !== "string" || (o !== DUMMY_PLUG && !outs.has(o))) throw new PatchError(`cables: ${i}: unknown output jack ${JSON.stringify(o)}`);
  }
  return Object.fromEntries(ins.filter((i) => i in m).map((i) => [i, m[i] as string]));
}

export interface PatchDict {
  format: string;
  version: number;
  name: string;
  params: Params;
  cables?: Cables;
  data?: Data;
}

export function toDict(name: string, params: Params, cables: Cables = {}, data?: Data, def: Def = instrument()): PatchDict {
  const out: Params = {};
  for (const c of patchControls(def)) {
    const x = params[c.id] ?? defaultOf(c);
    out[c.id] = isSwitch(c) ? Boolean(x) : snap(c, Number(x));
  }
  const d: PatchDict = { format: format(def), version: version(def), name, params: out };
  if (jacksIn(def).length) d.cables = readCables(cables, def);
  if (blocks(def).length) d.data = readData(data ?? defaultData(def), [], def);
  return d;
}

/** True when two cable sets differ. */
export function cablesDiffer(a: Cables, b: Cables): boolean {
  const ka = Object.keys(a);
  return ka.length !== Object.keys(b).length || ka.some((k) => a[k] !== b[k]);
}

/** True when two sets of data blocks differ (a block left out counts as its default). */
export function dataDiffer(a: Data, b: Data, def: Def = instrument()): boolean {
  return blocks(def).some((blk) => {
    const x = a[blk.id] ?? new Array<number>(blk.length).fill(blk.default);
    const y = b[blk.id] ?? new Array<number>(blk.length).fill(blk.default);
    return x.length !== y.length || x.some((v, k) => v !== y[k]);
  });
}

/** True when two parameter sets differ once snapped to stored codes. */
export function differs(a: Params, b: Params, def: Def = instrument()): boolean {
  for (const c of patchControls(def)) {
    const x = a[c.id] ?? defaultOf(c);
    const y = b[c.id] ?? defaultOf(c);
    if (isSwitch(c) ? Boolean(x) !== Boolean(y) : snap(c, Number(x)) !== snap(c, Number(y))) return true;
  }
  return false;
}
