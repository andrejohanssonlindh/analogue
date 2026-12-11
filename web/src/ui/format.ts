// Physical-unit readouts for panel values (P11.1/P11.2), from the value curves in
// spec/controls.json (via src/generated/controls.ts).

import type { ControlDef } from "../generated/controls";

/** Physical value for a dial position, or undefined if the control has no curve. */
export function physical(c: ControlDef, v: number): number | undefined {
  const cv = c.value;
  if (!cv || c.min === undefined || c.max === undefined) return undefined;
  const t = (v - c.min) / (c.max - c.min);
  switch (cv.curve) {
    case "exp":
      return cv.at_min * Math.pow(cv.at_max / cv.at_min, t);
    case "stepped":
      return Math.round(cv.at_min + (cv.at_max - cv.at_min) * t);
    default:
      return cv.at_min + (cv.at_max - cv.at_min) * t;
  }
}

function hz(x: number): string {
  return x >= 1000 ? `${(x / 1000).toFixed(2)} kHz` : x >= 10 ? `${x.toFixed(1)} Hz` : `${x.toFixed(2)} Hz`;
}

function seconds(x: number): string {
  return x < 1 ? `${(x * 1000).toFixed(x < 0.01 ? 1 : 0)} ms` : `${x.toFixed(2)} s`;
}

function signed(x: number, digits: number): string {
  return `${x > 0 ? "+" : x < 0 ? "−" : ""}${Math.abs(x).toFixed(digits)}`;
}

/** Readout text: physical value with unit where known, else the dial value. */
export function formatValue(c: ControlDef, v: number): string {
  const p = physical(c, v);
  const unit = c.value?.unit ?? "";
  if (p === undefined) return v.toFixed(1);
  if (unit === "Hz") return hz(p);
  if (unit === "s") return seconds(p);
  if (unit.startsWith("semitones above")) return `${signed(p - 24, 0)} st`;
  if (unit === "semitones") return `${signed(p, 2)} st`;
  if (unit.startsWith("octaves per second")) return p >= 1000 ? "instant" : `${p.toFixed(p < 10 ? 2 : 0)} oct/s`;
  if (unit.startsWith("octaves")) return `${p.toFixed(1)} oct`;
  if (unit === "% duty") return `${Math.round(p)} %`;
  if (unit.startsWith("noise fraction")) return p <= 0.005 ? "LFO" : p >= 0.995 ? "noise" : `${Math.round(p * 100)} % noise`;
  // gain, level, normalised, fraction of max depth, wheel-mod amount: 0..1 as a percentage.
  if (unit === "gain" || unit === "level" || unit === "normalised" || unit.startsWith("fraction") || unit.startsWith("wheel")) {
    return `${Math.round(p * 100)} %`;
  }
  return `${p.toFixed(2)} ${unit}`;
}
