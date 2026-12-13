// Whisk: the generative dual-sequence synth (a sine VCO with thru-zero FM, a MOD VCO, a
// wavefolder and a state-variable filter in three ORDERs, two bit sequencers with CORRUPT
// and a quantizer, a 32-point patch bay). Its definition for the web kit: control table
// (generated from spec/whisk/controls.json, with the sequencer and buffer data blocks),
// engine module, settings and the factory bank. Import this module first in every Whisk page.

import { useInstrument, type FactoryEntry } from "../../kit/instrument";
import { CONTROLS, DATA, JACKS, LAYOUT, SECTIONS } from "./controls.generated";
import { ENGINE_SETTINGS, type Settings } from "./settings";

// The factory bank (W5.3): presets/whisk/index.json and presets/whisk/factory/*.json.
interface IndexEntry {
  file: string;
  name: string;
  category: string;
}
const index = Object.values(
  import.meta.glob("../../../../presets/whisk/index.json", { eager: true, import: "default" }),
)[0] as { presets: IndexEntry[] };
const files = import.meta.glob("../../../../presets/whisk/factory/*.json", { eager: true, import: "default" });

function factory(): FactoryEntry[] {
  return index.presets.map((e) => {
    const data = files[`../../../../presets/whisk/${e.file}`];
    if (!data) throw new Error(`factory preset missing: ${e.file}`);
    return { ...e, data };
  });
}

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
  factory,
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
  running: 8,
  transpose: 9,
} as const;

/** Controls that follow the engine (D-140): RUN (MIDI Start / Stop), and the strip's
 * selectors (the panel's combos and programs change them). */
export function follow(v: ArrayLike<number>, panel: { get(id: string): unknown; set(id: string, v: number | boolean): void }): void {
  const running = v[INDICATOR.running] === 1;
  if (panel.get("run") !== running) panel.set("run", running);
  const qtz = v[INDICATOR.qtzMode] - 1;
  if (qtz >= 0 && panel.get("qtz_select") !== qtz) panel.set("qtz_select", qtz);
  const div = v[INDICATOR.midiDivision] - 1;
  if (div >= 0 && panel.get("midi_division") !== div) panel.set("midi_division", div);
}

/** Bits per sequencer. */
export const BITS = 8;
