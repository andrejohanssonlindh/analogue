// A saved desk for tests (M6): instruments in slots 0, 1, … (null leaves a slot empty).
// The items carry no place, so the desk arranges them two by two by their measured sizes
// and fits the view when it opens.

export interface DeskSeed {
  /** Each slot's MIDI channel ("off" when absent). */
  midi?: (string | undefined)[];
  /** Each slot's theme ("desk" when absent). */
  theme?: (string | undefined)[];
  /** The desk's own theme ("black" when absent). */
  deskTheme?: string;
  /** Every item heard: the desk is stored as one from before DK2.6, which the desk wires
   * to OUTPUT on load (an Output item and a cable from each item, D-200). Otherwise only
   * what is patched into the Output is heard. */
  wired?: boolean;
}

/** The `desk.v1` value: pass it to `localStorage.setItem("desk.v1", JSON.stringify(...))`. */
export function deskItems(kinds: readonly (string | null)[], seed: DeskSeed = {}) {
  return {
    v: seed.wired ? 2 : 3,
    theme: seed.deskTheme ?? "black",
    items: kinds.flatMap((kind, slot) =>
      kind ? [{ slot, kind, midi: seed.midi?.[slot] ?? "off", theme: seed.theme?.[slot] ?? "desk" }] : [],
    ),
  };
}

/** `deskItems` as the string to store under `desk.v1`. */
export const deskJson = (kinds: readonly (string | null)[], seed: DeskSeed = {}) => JSON.stringify(deskItems(kinds, seed));
