// The desk's pedals (docs/desk/PLAN.md DK3–DK5): each one's definition for the web kit,
// from its generated control table (spec/pedals/<id>/controls.json) and its own WASM
// module (pedals-wasm built with the pedal's feature, tools/build_wasm.py). Pedals have
// no settings, programs or patch bay; the desk patches their audio.

import type { EngineSettings, InstrumentDef } from "../kit/instrument";
import type { Panel } from "../kit/ui/panel";
import type { Synth } from "../kit/audio/synth";
import type { SampleLibrary } from "../kit/samples/library";
import * as tape from "./tape/controls.generated";
import { tapeFace } from "./tape-face";
import * as reel from "./reel/controls.generated";
import { reelFace, reelStateProblem } from "./reel-face";
import * as bitcrush from "./bitcrush/controls.generated";
import * as chorus from "./chorus/controls.generated";
import * as delay from "./delay/controls.generated";
import * as fray from "./fray/controls.generated";
import { frayFace } from "./fray-face";
import * as tangle from "./tangle/controls.generated";
import { tangleFace, tangleStateProblem } from "./tangle-face";
import * as spool from "./spool/controls.generated";
import { spoolFace, spoolStateProblem } from "./spool-face";
import * as reverb from "./reverb/controls.generated";
import * as crumb from "./crumb/controls.generated";
import { crumbFace, crumbStateProblem } from "./crumb-face";
import * as sieve from "./sieve/controls.generated";
import * as thru from "./thru/controls.generated";

const NO_SETTINGS: EngineSettings<Record<string, never>> = {
  defaults: {},
  encode: () => [],
  decode: () => ({}),
  clamp: (s) => s,
};

/** What a pedal's own face (DK4.1) gets from the desk: its panel, and a way to set a
 * control as if turned by hand (to the engine, and saved). */
export interface FaceHost {
  panel: Panel;
  set(id: string, v: number | boolean): void;
  /** Run an action (a button such as TAPE's REC, DK4.3). */
  action(id: string): void;
  /** The pedal's engine while audio runs. */
  synth(): Synth | undefined;
  /** The desk's sample library (DK4.2), and the item's name on the desk ("Tape 1"). */
  library(): SampleLibrary | undefined;
  name(): string;
  /** Play a note from the face (SPOOL's strip, DK5.2), through the item's note router
   * like its MIDI and the computer keys; a pedal without notes ignores it. */
  play(note: number, on: boolean): void;
  /** A pedal with several audio ins (DK7.1, `ports`): make `el` the jack of in `port`;
   * unplug every cable into a port; the names of the items patched into a port. */
  jack(el: HTMLElement, port: number): void;
  unplug(port: number): void;
  sources(port: number): string[];
  /** The names of its audio ins changed: the desk relabels their cables. */
  relabel(): void;
}
/** A pedal's own face: drawn into its panel; told of control changes and the engine's
 * indicators (kit::Instrument::INDICATORS order). */
export interface Face {
  changed(id: string): void;
  indicators(values: readonly number[]): void;
  dispose(): void;
  /** State of the face's own (TANGLE's pattern history, DK5.1), kept with the item's
   * sound over a reload and in scenes (JSON). */
  state?(): unknown;
  /** Put a saved state back, after the controls (undefined: there was none). */
  restore?(s: unknown): void;
  /** The desk's audio cables changed (DK7.3: a channel named after what is patched in). */
  cables?(): void;
  /** The name of an audio in, for cable labels ("Bass"; DK7.3). */
  portName?(port: number): string;
  /** A MIDI channel message on its item's channel (channel nibble 0): a pedal that takes
   * MIDI (PedalInfo.midi, DK9.8) maps its CCs and program changes. */
  midi?(status: number, d1: number, d2: number): void;
}

export interface PedalInfo {
  id: string;
  name: string;
  /** Only tests add it (the test pedal); the Add menu does not offer it. */
  hidden?: boolean;
  def: InstrumentDef<Record<string, never>>;
  /** Its own face over the generic pedal look (DK4.1). */
  face?: (host: FaceHost) => Face;
  /** Why a saved face state (Face.state) is broken, or null; a pedal whose face keeps
   * state has one. */
  faceState?: (s: unknown) => string | null;
  /** It plays notes (SPOOL, DK5.2): the desk gives it a MIDI channel and the computer
   * keys, as an instrument. */
  notes?: boolean;
  /** Its audio ins (DK7.1; default 1). With more than one, its face draws them (REEL's
   * channels) and the item's header has only an OUT. */
  ports?: number;
  /** Its group in the desk's Add menu (DK8.2; default "effect"). */
  group?: "effect" | "recorder" | "looper";
  /** It takes MIDI CCs and program changes on its item's channel, without notes (its
   * face's `midi`, DK9.8): the desk gives it a MIDI channel, not the computer keys. */
  midi?: boolean;
}

function pedal(
  id: string,
  name: string,
  table: { SECTIONS: InstrumentDef["sections"]; CONTROLS: InstrumentDef["controls"]; PEDAL: NonNullable<InstrumentDef["pedal"]> },
  opts: Pick<PedalInfo, "hidden" | "face" | "faceState" | "notes" | "ports" | "group" | "midi"> = {},
): PedalInfo {
  return {
    id,
    name,
    hidden: opts.hidden ?? false,
    face: opts.face,
    faceState: opts.faceState,
    notes: opts.notes ?? false,
    midi: opts.midi ?? false,
    ports: opts.ports ?? 1,
    group: opts.group ?? "effect",
    def: {
      id,
      name,
      sections: table.SECTIONS,
      controls: table.CONTROLS,
      pedal: table.PEDAL,
      wasmUrl: () => `${import.meta.env.BASE_URL}wasm/pedal-${id}.wasm`,
      settings: NO_SETTINGS,
    },
  };
}

export const PEDALS: readonly PedalInfo[] = [
  pedal("thru", "Thru", thru, { hidden: true }),
  // DK3.2, from FXboard.
  pedal("sieve", "Sieve", sieve),
  pedal("bitcrush", "Bitcrush", bitcrush),
  // DK3.3, from FXboard.
  pedal("chorus", "Chorus", chorus),
  pedal("reverb", "Reverb", reverb),
  // DK3.4, from FXboard; its CLOCK follows the desk transport.
  pedal("delay", "Delay", delay),
  // DK4.1, from FXboard: its own face (lamps, a display, DICE and UNDO).
  pedal("fray", "Fray", fray, { face: frayFace }),
  // DK4.3: a recorder into the sample library; its face has REC and the takes.
  pedal("tape", "Tape", tape, { face: tapeFace, group: "recorder" }),
  // DK7.2: a multitrack recorder: channels with their own inputs and names (D-170).
  pedal("reel", "Reel", reel, { face: reelFace, faceState: reelStateProblem, ports: 8, group: "recorder" }),
  // DK5.1: a capture looper; its face keeps the pattern history (D-168).
  pedal("tangle", "Tangle", tangle, { face: tangleFace, faceState: tangleStateProblem, group: "looper" }),
  // DK5.2: a MIDI stretch sampler; it takes notes like an instrument.
  pedal("spool", "Spool", spool, { face: spoolFace, faceState: spoolStateProblem, notes: true, group: "looper" }),
  // DK9: a granular looper after the user's pedal (D-173); its face keeps the user
  // presets (DK9.7).
  pedal("crumb", "Crumb", crumb, { face: crumbFace, faceState: crumbStateProblem, group: "looper", midi: true }),
];

export const pedalById = (id: string) => PEDALS.find((p) => p.id === id);
