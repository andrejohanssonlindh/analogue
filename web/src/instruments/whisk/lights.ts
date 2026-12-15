// Whisk's bit lights (W5.1) on the kit's light rows (J7), in the engine's bits code
// (crates/whisk, D-134): one row of eight per sequencer, between its CORRUPT and CV RANGE
// knobs where the original has them, colour 1 an on bit, colour 2 the play head, blinking
// at an offset write head. Used by the Whisk page and the desk's Whisk.

import { LedRow } from "../../kit/ui/leds";
import { BITS, WHISK } from "./instrument";

const at = (id: string) => WHISK.controls.find((c) => c.id === id)?.at;

export function bitLights(seq: 1 | 2): LedRow {
  return new LedRow({
    count: BITS,
    mode: "bits",
    colours: ["set", "play head", "play head"],
    rowClass: `bit-lights seq${seq}-bits`,
    lightClass: "bit-light",
    label: (i) => `Sequencer ${seq} bit ${i + 1}`,
    at: (i) => {
      // Eight lights spread between CORRUPT and CV RANGE on the sequencer's row.
      const a = at(`corrupt_${seq}`);
      const b = at(`seq${seq}_cv_range`);
      if (!a || !b) return undefined;
      const x0 = a[0] + 13;
      const step = (b[0] - 13 - x0) / (BITS - 1);
      return [x0 + i * step, a[1]];
    },
  });
}
