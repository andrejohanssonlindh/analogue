// DK0.2: audio cables between the engines of one host (the desk host, worklet/processor.ts)
// and the order engines render in. Each block an engine renders after every engine that
// feeds it audio, so a chain of engines adds no block of delay. A set of cables that would
// close a loop has no such order and is refused. Shared by the worklet (which builds its
// tables from it) and the page (which can ask before patching).

/** The host's stereo mix: the "to" of an audio cable into OUTPUT. */
export const OUTPUT = -1;
/** The host node's own audio input (DK6.1: a browser input device): the "from" of an
 * audio cable out of INPUT. It renders before every engine, so it takes no place in the
 * order. */
export const INPUT = -2;
/** Highest send level of an audio cable (200 %). */
export const MAX_GAIN = 2;
/** Most stereo audio inputs (ports) an engine may have (DK7.1, kit::instrument_wasm::MAX_PORTS). */
export const MAX_PORTS = 8;

/** Audio from engine `from`'s output into engine `to`'s audio input (or OUTPUT), at
 * `gain` (0..MAX_GAIN, linear). `port`: which of `to`'s stereo inputs (DK7.1; absent is
 * 0, the only one most engines have; OUTPUT has only 0). */
export interface AudioCable {
  from: number;
  to: number;
  gain: number;
  port?: number;
}

/** A cable's port (absent: 0). */
export const portOf = (c: AudioCable): number => c.port ?? 0;

export type AudioOrder = { order: number[] } | { refused: string };

/** The render order of engines 0..slots-1 under `cables` (every engine appears once;
 * an engine before every engine it feeds), or why the cables are refused. Engines with
 * no constraint keep their slot order. */
export function audioOrder(slots: number, cables: readonly AudioCable[]): AudioOrder {
  for (const c of cables) {
    if (!Number.isInteger(c.from) || (c.from !== INPUT && (c.from < 0 || c.from >= slots))) return { refused: `no engine ${c.from}` };
    if (!Number.isInteger(c.to) || (c.to !== OUTPUT && (c.to < 0 || c.to >= slots))) return { refused: `no engine ${c.to}` };
    if (!Number.isFinite(c.gain) || c.gain < 0 || c.gain > MAX_GAIN) return { refused: `send level ${c.gain} outside 0..${MAX_GAIN}` };
    const p = portOf(c);
    if (!Number.isInteger(p) || p < 0 || p >= MAX_PORTS || (c.to === OUTPUT && p !== 0)) return { refused: `no audio port ${p} on ${c.to === OUTPUT ? "OUTPUT" : `engine ${c.to}`}` };
    if (c.from === c.to) return { refused: `engine ${c.from} cannot feed itself: an audio loop` };
  }
  const indeg = new Array<number>(slots).fill(0);
  const next: number[][] = Array.from({ length: slots }, () => []);
  for (const c of cables) {
    if (c.to === OUTPUT || c.from === INPUT) continue;
    next[c.from].push(c.to);
    indeg[c.to]++;
  }
  // Kahn's algorithm, lowest slot first among the ready ones.
  const order: number[] = [];
  const ready = new Set<number>();
  for (let k = 0; k < slots; k++) if (indeg[k] === 0) ready.add(k);
  while (ready.size > 0) {
    const k = Math.min(...ready);
    ready.delete(k);
    order.push(k);
    for (const t of next[k]) if (--indeg[t] === 0) ready.add(t);
  }
  if (order.length < slots) {
    const loop = [...Array(slots).keys()].filter((k) => indeg[k] > 0);
    return { refused: `an audio loop among engines ${loop.join(", ")}` };
  }
  return { order };
}
