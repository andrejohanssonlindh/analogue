// Skillet's lights (S5.1) on the kit's light rows (J7), in the engine's LED bits code
// (crates/skillet/src/leds.rs, D-107): the 8 OCTAVE / LOCATION lights above the upper
// key row, the 8 step lights below the step buttons, the tempo light above SHIFT and the
// MIDI light. Colours: red, green, yellow.

import { LedRow } from "../../kit/ui/leds";
import { SKILLET } from "./instrument";

const at = (id: string): [number, number] | undefined => SKILLET.controls.find((c) => c.id === id)?.at;
const COLOURS = ["red", "green", "yellow"] as const;
/** Upper key row y (mm): the OCTAVE / LOCATION lights sit above it. */
const upperRow = () => at("page_1_8")?.[1];
/** The kit places a light above a control's face; this puts one below the step button. */
const BELOW_MM = 18.5;

export interface SkilletLights {
  location: LedRow;
  steps: LedRow;
  tempo: LedRow;
  midi: LedRow;
}

export function skilletLights(): SkilletLights {
  return {
    location: new LedRow({
      count: 8,
      mode: "bits",
      colours: COLOURS,
      rowClass: "loc-lights",
      lightClass: "loc-light",
      label: (i) => `Octave / location ${i + 1}`,
      at: (i) => {
        const s = at(`step_${i + 1}`);
        const y = upperRow();
        return s && y !== undefined ? [s[0], y] : undefined;
      },
    }),
    steps: new LedRow({
      count: 8,
      mode: "bits",
      colours: COLOURS,
      rowClass: "step-lights",
      lightClass: "step-light",
      label: (i) => `Step ${i + 1}`,
      at: (i) => {
        const s = at(`step_${i + 1}`);
        return s ? [s[0], s[1] + BELOW_MM] : undefined;
      },
    }),
    tempo: new LedRow({
      count: 1,
      mode: "bits",
      colours: COLOURS,
      rowClass: "tempo-light",
      label: () => "Tempo",
      at: () => at("shift"),
    }),
    midi: new LedRow({ count: 1, mode: "bits", colours: COLOURS, rowClass: "midi-light", label: () => "MIDI" }),
  };
}
