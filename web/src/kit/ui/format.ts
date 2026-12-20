// Physical-unit readouts for panel values (P11.1/P11.2), from the value curves in the
// instrument's controls.json. The unit strings are the kit's readout vocabulary: a new
// unit gets a line in `formatValue` (docs/kit/README.md).

import { instrument, type ControlDef } from "../instrument";

/** Reads another control's current value (for readouts a switch re-maps). */
export type Lookup = (id: string) => number | boolean;

/** Switches that re-map a knob, by the knob's id (controls.json `effect.target`). */
const remaps = (all: readonly ControlDef[] = instrument().controls) =>
  new Map(all.filter((c) => c.effect).map((c) => [c.effect!.target, c]));
/** 0 V on the 1 V/octave scale is C0 (D-005), at the nominal A4 = 440 Hz. */
const C0_HZ = 440 * 2 ** (-57 / 12);

/** The kit's audio taper (curve "audio", kit::law::audio_taper): 0 at 0, −40 dB at 10 %
 * of the travel, rising linearly in dB to 0 dB at full; linear in gain below 10 %. */
export function audioTaper(t: number): number {
  if (t <= 0) return 0;
  if (t < 0.1) return (0.01 * t) / 0.1;
  return 10 ** ((-40 * (1 - Math.min(t, 1))) / 0.9 / 20);
}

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
    case "squared":
      return cv.at_min + (cv.at_max - cv.at_min) * t * t;
    case "audio":
      return cv.at_max * audioTaper(t);
    default:
      return cv.at_min + (cv.at_max - cv.at_min) * t;
  }
}

/** Arpeggiator selector names (D-053), in knob order (crates/kit/src/arp.rs). */
export const ARP_PATTERNS = [
  "Up", "Down", "Up-Down", "Up-Down incl.", "Down-Up", "As played", "Random", "Random walk",
  "Converge", "Diverge", "Thumb", "Pinky", "Chord",
];
export const ARP_DIVISIONS = ["1/4", "1/8", "1/8T", "1/16", "1/16T", "1/32"];

function hz(x: number): string {
  return x >= 1000 ? `${(x / 1000).toFixed(2)} kHz` : x >= 10 ? `${x.toFixed(1)} Hz` : `${x.toFixed(2)} Hz`;
}

function seconds(x: number): string {
  return x < 1 ? `${(x * 1000).toFixed(x < 0.01 ? 1 : 0)} ms` : `${x.toFixed(2)} s`;
}

function signed(x: number, digits: number): string {
  return `${x > 0 ? "+" : x < 0 ? "−" : ""}${Math.abs(x).toFixed(digits)}`;
}

/** Readout text: physical value with unit where known, else the dial value. `get`
 * supplies other controls' values: with OSC B LO FREQ on, OSC B FREQ is a linear volt
 * range (offset −7.5 V, 9 V over the knob, about 0.09–46 Hz at key C0, D-017). */
export function formatValue(c: ControlDef, v: number, get?: Lookup, all?: readonly ControlDef[]): string {
  const sw = c.kind === "knob" ? remaps(all).get(c.id) : undefined;
  if (sw && get?.(sw.id) === true && c.min !== undefined && c.max !== undefined) {
    const volts = sw.effect!.offset_v + ((v - c.min) / (c.max - c.min)) * sw.effect!.knob_range_v;
    return hz(C0_HZ * 2 ** volts);
  }
  const p = physical(c, v);
  const unit = c.value?.unit ?? "";
  if (p === undefined) return v.toFixed(1);
  if (c.value?.off_at_min && c.min !== undefined && v <= c.min) return "off";
  // An audio taper reads in dB below full (−∞ at 0).
  if (c.value?.curve === "audio") return p <= 0 ? "−∞ dB" : `${signed(20 * Math.log10(p / c.value.at_max), 1)} dB`;
  const choices = c.value?.choices;
  if (choices && c.value) return choices[Math.min(choices.length - 1, Math.max(0, p - c.value.at_min))];
  if (unit === "Hz") return hz(p);
  if (unit === "s") return seconds(p);
  if (unit.startsWith("semitones above")) return `${signed(p - 24, 0)} st`;
  if (unit === "semitones") return `${signed(p, 2)} st`;
  if (unit.startsWith("octaves per second")) return p >= 1000 ? "instant" : `${p.toFixed(p < 10 ? 2 : 0)} oct/s`;
  if (unit.startsWith("octaves")) return `${p.toFixed(1)} oct`;
  if (unit === "% duty") return `${Math.round(p)} %`;
  if (unit === "cents") return `${Math.round(p)} ¢`;
  if (unit === "degrees") return `${Math.round(p)}°`;
  if (unit === "× edge") return `${p.toFixed(2)}× edge`;
  if (unit === "Q") return `Q ${p.toFixed(p < 10 ? 2 : 1)}`;
  // Arpeggiator (post-original, D-053).
  if (unit === "arp pattern") return ARP_PATTERNS[Math.min(ARP_PATTERNS.length - 1, Math.max(0, p))];
  if (unit === "note division") return ARP_DIVISIONS[Math.min(ARP_DIVISIONS.length - 1, Math.max(0, p))];
  if (unit === "octave span") return `${p} oct`;
  if (unit === "BPM") return `${Math.round(p)} BPM`;
  if (unit === "% of step" || unit === "% swing") return `${Math.round(p)} %`;
  if (unit.startsWith("noise fraction")) return p <= 0.005 ? "LFO" : p >= 0.995 ? "noise" : `${Math.round(p * 100)} % noise`;
  // gain, level, normalised, fraction of max depth, wheel-mod amount: 0..1 as a percentage.
  if (unit === "gain" || unit === "level" || unit === "normalised" || unit.startsWith("fraction") || unit.startsWith("wheel")) {
    return `${Math.round(p * 100)} %`;
  }
  return `${p.toFixed(2)} ${unit}`;
}
