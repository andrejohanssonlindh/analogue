// The instrument contract of the web kit (docs/kit/README.md). A page hosts one
// instrument: its entry module calls `useInstrument(def)` first, then builds kit
// components (panel, programs, settings, audio runtime), which read the definition from
// here. Control tables are generated from the instrument's controls.json
// (tools/gen_patch.py); the engine is a WASM module built with `kit::export_wasm!`.

export type ControlKind = "knob" | "switch" | "wheel" | "pedal" | "button";

export interface ValueCurve {
  unit: string;
  curve: string;
  at_min: number;
  at_max: number;
  /** Names of the positions of a stepped control, shown as its readout. */
  choices?: readonly string[];
  /** The knob's lowest position turns the function off (readout "off"). */
  off_at_min?: boolean;
}

/** A switch that re-maps a knob: volts = offset_v + knob / max * knob_range_v. */
export interface SwitchEffect {
  target: string;
  offset_v: number;
  knob_range_v: number;
}

export interface ControlDef {
  id: string;
  label: string;
  section: string;
  kind: ControlKind;
  scope: string;
  programmable: boolean;
  min?: number;
  max?: number;
  default?: number | boolean;
  detent?: number;
  levels?: number;
  value?: ValueCurve;
  effect?: SwitchEffect;
  /** Drawn as a toggle lever (a switch, or a 3-position stepped knob): the printed
   * legends top to bottom, and which state the lever's top position is. */
  lever?: { labels: string[]; top: "on" | "off" | "min" | "max" };
  /** A small knob (attenuators and the like on the original's panel). */
  size?: "small" | "big";
  /** A pedal's footswitch (DK3.1): a switch drawn as a stomp button with a lamp, lit
   * while the switch is off (`when_off`, a bypass) or on. */
  footswitch?: { lamp: "when_off" | "when_on" };
  /** A patch value with no control on the face (DK4.1: a pedal's seed); the page sets it. */
  hidden?: boolean;
  /** Centre-zero scale. */
  bipolar?: boolean;
  /** Centre on the original's panel, [x, y] in mm from the top left (D-077). */
  at?: [number, number];
  /** The legend drawn on a placed panel when shorter than the label (the printed one). */
  legend?: string;
  /** A button that is a parameter, not an action (J6): "momentary" is 1 while held (with
   * `touch_latch`, a tap on a touch screen holds it until the next tap); "cycle" steps
   * 0..max on each press and shows a row of max + 1 lights; "tristate" toggles 0/1 and a
   * long press (or Shift+Enter) gives 2, its light blinking. */
  button?: { mode: "momentary" | "cycle" | "tristate"; touch_latch?: boolean };
  /** A second function on a long press (or Shift+Enter): toggles the live parameter `id`
   * (named `label` in announcements). */
  hold?: { id: string; label: string };
  /** Second functions of a knob (S3.8): while every button in `held` is held and the
   * page's `flag` (Panel.setFlag) is on, the knob shows and sets control `id`; the first
   * entry that applies wins. */
  alt?: { id: string; held?: string[]; flag?: string }[];
}

/** A named block of numbers saved with a patch (controls.json `data`, format v3, J5). */
export interface DataBlockDef {
  id: string;
  label: string;
  length: number;
  min: number;
  max: number;
  default: number;
  /** The instrument's own memory (S5.2): kept by the page (kit/programs/memory.ts), not
   * part of programs. */
  memory?: boolean;
}

/** The original's panel in mm (controls.json `layout`, D-077): controls with `at` are
 * drawn at their places on desktop screens. */
export interface PanelLayout {
  width_mm: number;
  height_mm: number;
  /** Where the patch bay starts; the panel face is drawn from 0 to here. */
  bay_x_mm: number;
}

/** A patch bay jack (controls.json `jacks`). Inputs and outputs keep their file order,
 * which is the engine's index order (kit::Instrument::JACKS_IN / JACKS_OUT). */
export interface JackDef {
  id: string;
  label: string;
  direction: "in" | "out";
  /** What an unpatched input reads. */
  normal?: string;
  /** Place in the original's bay grid, [row, column] from 1 (top left). */
  pos?: [number, number];
  /** false: a jack that takes no cable (the original's MIDI IN), drawn with a light (J8). */
  cable?: boolean;
  /** A gate input: its legend is drawn circled, as the original marks them (S4.5). */
  gate?: boolean;
}

export interface SectionDef {
  id: string;
  label: string;
  /** Post-original: shown only with Settings → Extended features. */
  extended?: boolean;
  /** Panel row on the original (1 = top); sections of a row are laid out together. */
  row?: number;
  /** A frame printed round the section on the original, [x, y, w, h] in mm (D-077). */
  frame?: [number, number, number, number];
}

/** A factory program as stored (the patch file format, see programs/patch.ts). */
export interface FactoryEntry {
  file: string;
  name: string;
  category: string;
  data: unknown;
}

/** How the host talks to the engine's global settings (kit::Instrument::SETTINGS). */
export interface EngineSettings<S> {
  defaults: S;
  /** Values in the engine's SETTINGS order. */
  encode(s: S): number[];
  decode(v: number[]): S;
  /** Clamp to the engine's ranges (the sheet and stored values use this). */
  clamp(s: S): S;
  /** CPU fallback: cheaper settings, or undefined when nothing is left to lower. */
  lower?(s: S): S | undefined;
}

/** A desk pedal's enclosure (controls.json `pedal`, DK3.1): the name plate's tagline and
 * the enclosure colour, drawn by the panel's `pedal` look. */
export interface PedalDef {
  tagline: string;
  color: string;
}

export interface InstrumentDef<S = unknown> {
  /** Short id: storage keys, patch format, worklet messages. */
  id: string;
  /** Product name shown on the page. */
  name: string;
  controls: readonly ControlDef[];
  sections: readonly SectionDef[];
  /** Patch bay jacks, if the instrument has a patch bay; cables are saved in patches. */
  jacks?: readonly JackDef[];
  /** The original's panel, for drawing controls at their places (D-077). */
  layout?: PanelLayout;
  /** Data blocks saved with a patch (format v3, J5): sequencer memory, engine state. */
  data?: readonly DataBlockDef[];
  /** URL of the engine's WASM module. */
  wasmUrl(): string;
  settings: EngineSettings<S>;
  /** Factory programs, read-only (optional). */
  factory?(): FactoryEntry[];
  /** A desk pedal's enclosure (DK3.1). */
  pedal?: PedalDef;
}

let current: InstrumentDef<unknown> | undefined;

/** Register the page's instrument; call before building any kit component. */
export function useInstrument<S>(def: InstrumentDef<S>): InstrumentDef<S> {
  current = def as InstrumentDef<unknown>;
  return def;
}

/** The page's instrument. */
export function instrument<S = unknown>(): InstrumentDef<S> {
  if (!current) throw new Error("no instrument registered: call useInstrument(def) first");
  return current as InstrumentDef<S>;
}

/** A localStorage key for this instrument (e.g. "<id>.programs.v1"). */
export function storageKey(name: string): string {
  return `${instrument().id}.${name}`;
}
