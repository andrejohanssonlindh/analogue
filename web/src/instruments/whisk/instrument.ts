// Whisk: the generative dual-sequence synth (a sine VCO with thru-zero FM, a MOD VCO, a
// wavefolder and a state-variable filter in three ORDERs, two bit sequencers with CORRUPT
// and a quantizer, a 32-point patch bay). Its definition for the web kit: control table
// (generated from spec/whisk/controls.json, with the sequencer and buffer data blocks),
// engine module and settings. Import this module first in every Whisk page.

import { useInstrument } from "../../kit/instrument";
import { CONTROLS, DATA, JACKS, LAYOUT, SECTIONS } from "./controls.generated";
import { ENGINE_SETTINGS, type Settings } from "./settings";

export const WHISK = useInstrument<Settings>({
  id: "whisk",
  name: "Whisk",
  controls: CONTROLS,
  sections: SECTIONS,
  jacks: JACKS,
  layout: LAYOUT,
  data: DATA,
  wasmUrl: () => `${import.meta.env.BASE_URL}wasm/whisk.wasm`,
  settings: ENGINE_SETTINGS,
});

/** Engine indicators (crates/whisk `INDICATORS` order). */
export const INDICATOR = {
  eg1V: 0,
  eg2V: 1,
  seq1Lights: 2,
  seq2Lights: 3,
  seq1Length: 4,
  seq2Length: 5,
  qtzMode: 6,
  midiDivision: 7,
} as const;

/** Bits per sequencer. */
export const BITS = 8;
