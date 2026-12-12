// Kettle's step lights (K5.1) on the kit's light row (J7): one per step, lit at the
// current step (indicator "step"), over each step's pitch knob when the panel is drawn
// to scale (D-077). The step is announced by the page's own readout, so the row is
// hidden from assistive tech. Used by the Kettle page and the rack's Kettle.

import { LedRow } from "../../kit/ui/leds";
import { KETTLE } from "./instrument";

export function stepLights(steps: number): LedRow {
  return new LedRow({
    count: steps,
    mode: "index",
    rowClass: "step-lights",
    lightClass: "step-light",
    indexKey: "step",
    hidden: true,
    at: (i) => KETTLE.controls.find((c) => c.id === `pitch_${i + 1}`)?.at,
  });
}
