// P11.3: the versioned patch format in the browser, the same rules as
// tools/patch_model.py and crates/render/src/patch.rs (P9.2): format "<instrument>-patch",
// version 1..VERSION, keys format/version/name/params only, unknown control ids
// rejected, missing programmable controls take their defaults, switches are booleans,
// knobs finite numbers inside their panel range, snapped to the stored code. An
// instrument with jacks writes version 2, with "cables": {input id: output id} (D-070).

import { instrument, type ControlDef } from "../instrument";

/** The registered instrument's patch format, e.g. "<id>-patch". */
export const format = () => `${instrument().id}-patch`;
export const VERSION = 1;
export const VERSION_CABLES = 2;
/** The registered instrument's patch version: 2 with a patch bay, else 1. */
export const version = () => (jacksIn().length ? VERSION_CABLES : VERSION);
const DECIMALS = 4;

export type Params = Record<string, number | boolean>;
/** Cables: input jack id -> output jack id. */
export type Cables = Record<string, string>;

export const jacksIn = () => (instrument().jacks ?? []).filter((j) => j.direction === "in").map((j) => j.id);
export const jacksOut = () => (instrument().jacks ?? []).filter((j) => j.direction === "out").map((j) => j.id);

export interface Patch {
  name: string;
  params: Params;
  /** Programmable controls the file did not contain (given their defaults). */
  missing: string[];
  cables: Cables;
}

export class PatchError extends Error {}

/** The registered instrument's programmable controls, in patch order. */
export function patchControls(): readonly ControlDef[] {
  return instrument().controls.filter((c) => c.scope === "patch");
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

export function initParams(): Params {
  return Object.fromEntries(patchControls().map((c) => [c.id, defaultOf(c)]));
}

export function fromDict(d: unknown): Patch {
  if (typeof d !== "object" || d === null || Array.isArray(d)) throw new PatchError("patch must be a JSON object");
  const o = d as Record<string, unknown>;
  const fmt = format();
  if (o.format !== fmt) throw new PatchError(`format must be "${fmt}", got ${JSON.stringify(o.format)}`);
  const v = o.version;
  if (typeof v !== "number" || !Number.isInteger(v) || v < 1 || v > version()) {
    throw new PatchError(`unsupported version ${JSON.stringify(v)} (this build reads 1..${version()})`);
  }
  const keys = ["format", "version", "name", "params", ...(v >= VERSION_CABLES ? ["cables"] : [])];
  const extra = Object.keys(o).filter((k) => !keys.includes(k));
  if (extra.length) throw new PatchError(`unknown keys ${extra.sort().join(", ")}`);
  const cables = o.cables === undefined ? {} : readCables(o.cables);
  const name = o.name ?? "";
  if (typeof name !== "string") throw new PatchError("name must be a string");
  const params = o.params ?? {};
  if (typeof params !== "object" || params === null || Array.isArray(params)) throw new PatchError("params must be an object");
  const p = params as Record<string, unknown>;
  const known = new Set(instrument().controls.map((c) => c.id));
  const unknown = Object.keys(p).filter((k) => !known.has(k)).sort();
  if (unknown.length) throw new PatchError(`unknown control ids ${unknown.join(", ")}`);
  const out: Params = {};
  const missing: string[] = [];
  for (const c of patchControls()) {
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
  return { name, params: out, missing, cables };
}

/** Validated cables in input jack order. */
export function readCables(c: unknown): Cables {
  if (typeof c !== "object" || c === null || Array.isArray(c)) throw new PatchError("cables must be an object");
  const ins = jacksIn();
  const outs = new Set(jacksOut());
  const m = c as Record<string, unknown>;
  for (const [i, o] of Object.entries(m)) {
    if (!ins.includes(i)) throw new PatchError(`cables: unknown input jack ${JSON.stringify(i)}`);
    if (typeof o !== "string" || !outs.has(o)) throw new PatchError(`cables: ${i}: unknown output jack ${JSON.stringify(o)}`);
  }
  return Object.fromEntries(ins.filter((i) => i in m).map((i) => [i, m[i] as string]));
}

export interface PatchDict {
  format: string;
  version: number;
  name: string;
  params: Params;
  cables?: Cables;
}

export function toDict(name: string, params: Params, cables: Cables = {}): PatchDict {
  const out: Params = {};
  for (const c of patchControls()) {
    const x = params[c.id] ?? defaultOf(c);
    out[c.id] = isSwitch(c) ? Boolean(x) : snap(c, Number(x));
  }
  const d: PatchDict = { format: format(), version: version(), name, params: out };
  if (jacksIn().length) d.cables = readCables(cables);
  return d;
}

/** True when two cable sets differ. */
export function cablesDiffer(a: Cables, b: Cables): boolean {
  const ka = Object.keys(a);
  return ka.length !== Object.keys(b).length || ka.some((k) => a[k] !== b[k]);
}

/** True when two parameter sets differ once snapped to stored codes. */
export function differs(a: Params, b: Params): boolean {
  for (const c of patchControls()) {
    const x = a[c.id] ?? defaultOf(c);
    const y = b[c.id] ?? defaultOf(c);
    if (isSwitch(c) ? Boolean(x) !== Boolean(y) : snap(c, Number(x)) !== snap(c, Number(y))) return true;
  }
  return false;
}
