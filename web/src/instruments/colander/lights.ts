// Colander's step lights (C5.1) on the kit's light rows (J7): one row of four per
// sequencer, lit at its current step (indicators seq1_step / seq2_step), above that
// sequencer's step knobs when the panel is drawn to scale (D-077). The QUANTIZE, SEQ OCT
// and EG lights are the kit's cycle and tristate buttons'. The steps are announced by the
// page's own readout, so the rows are hidden from assistive tech. Used by the Colander
// page and the rack's Colander.

import { LedRow } from "../../kit/ui/leds";
import { COLANDER, STEPS } from "./instrument";

export function seqLights(seq: 1 | 2): LedRow {
  return new LedRow({
    count: STEPS,
    mode: "index",
    rowClass: `step-lights seq${seq}-lights`,
    lightClass: "step-light",
    indexKey: `seq${seq}Step`,
    hidden: true,
    at: (i) => COLANDER.controls.find((c) => c.id === `seq${seq}_step${i + 1}`)?.at,
  });
}
