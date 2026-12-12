// The step lights at the original's places (D-077): over each step's pitch knob when the
// panel is drawn to scale. Used by the Kettle page and the rack's Kettle.

import { KETTLE } from "./instrument";
import "./lights.css";

export function placeLights(lights: readonly HTMLElement[]): void {
  lights.forEach((l, i) => {
    const at = KETTLE.controls.find((c) => c.id === `pitch_${i + 1}`)?.at;
    if (!at) return;
    l.style.setProperty("--x", String(at[0]));
    l.style.setProperty("--y", String(at[1]));
  });
}
