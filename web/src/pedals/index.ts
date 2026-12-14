// The desk's pedals (docs/desk/PLAN.md DK3–DK5): each one's definition for the web kit,
// from its generated control table (spec/pedals/<id>/controls.json) and its own WASM
// module (pedals-wasm built with the pedal's feature, tools/build_wasm.py). Pedals have
// no settings, programs or patch bay; the desk patches their audio.

import type { EngineSettings, InstrumentDef } from "../kit/instrument";
import * as bitcrush from "./bitcrush/controls.generated";
import * as chorus from "./chorus/controls.generated";
import * as delay from "./delay/controls.generated";
import * as reverb from "./reverb/controls.generated";
import * as sieve from "./sieve/controls.generated";
import * as thru from "./thru/controls.generated";

const NO_SETTINGS: EngineSettings<Record<string, never>> = {
  defaults: {},
  encode: () => [],
  decode: () => ({}),
  clamp: (s) => s,
};

export interface PedalInfo {
  id: string;
  name: string;
  /** Only tests add it (the test pedal); the Add menu does not offer it. */
  hidden?: boolean;
  def: InstrumentDef<Record<string, never>>;
}

function pedal(
  id: string,
  name: string,
  table: { SECTIONS: InstrumentDef["sections"]; CONTROLS: InstrumentDef["controls"]; PEDAL: NonNullable<InstrumentDef["pedal"]> },
  hidden = false,
): PedalInfo {
  return {
    id,
    name,
    hidden,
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
  pedal("thru", "Thru", thru, true),
  // DK3.2, from FXboard.
  pedal("sieve", "Sieve", sieve),
  pedal("bitcrush", "Bitcrush", bitcrush),
  // DK3.3, from FXboard.
  pedal("chorus", "Chorus", chorus),
  pedal("reverb", "Reverb", reverb),
  // DK3.4, from FXboard; its CLOCK follows the desk transport.
  pedal("delay", "Delay", delay),
];

export const pedalById = (id: string) => PEDALS.find((p) => p.id === id);
