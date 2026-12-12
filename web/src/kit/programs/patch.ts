// P11.3: the versioned patch format in the browser, the same rules as
// tools/patch_model.py and crates/render/src/patch.rs (P9.2): format "<instrument>-patch",
// version 1..VERSION, keys format/version/name/params only, unknown control ids
// rejected, missing programmable controls take their defaults, switches are booleans,
// knobs finite numbers inside their panel range, snapped to the stored code.

import { instrument, type ControlDef } from "../instrument";

/** The registered instrument's patch format, e.g. "fivefold-patch". */
export const format = () => `${instrument().id}-patch`;
export const VERSION = 1;
const DECIMALS = 4;

export type Params = Record<string, number | boolean>;

export interface Patch {
  name: string;
  params: Params;
  /** Programmable controls the file did not contain (given their defaults). */
  missing: string[];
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
  if (typeof v !== "number" || !Number.isInteger(v) || v < 1 || v > VERSION) {
    throw new PatchError(`unsupported version ${JSON.stringify(v)} (this build reads 1..${VERSION})`);
  }
  const extra = Object.keys(o).filter((k) => !["format", "version", "name", "params"].includes(k));
  if (extra.length) throw new PatchError(`unknown keys ${extra.sort().join(", ")}`);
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
  return { name, params: out, missing };
}

export function toDict(name: string, params: Params): { format: string; version: number; name: string; params: Params } {
  const out: Params = {};
  for (const c of patchControls()) {
    const x = params[c.id] ?? defaultOf(c);
    out[c.id] = isSwitch(c) ? Boolean(x) : snap(c, Number(x));
  }
  return { format: format(), version: VERSION, name, params: out };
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
