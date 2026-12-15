// DK11.6 (D-188): the order sequencers run in each block. One that plays another runs first,
// so the notes it sends land in the same block; a loop (two that play each other) runs in
// slot order. Instrument-neutral; no allocation (the host passes its own scratch arrays).

/** What the order needs of a sequencer: the slots it plays (1 each). */
export interface Aiming {
  readonly aims: Uint8Array;
}

/** Writes the run order of `seqs` (indexed by slot, holes allowed) into `order` and returns
 * how many there are. `live` and `placed` are scratch, each at least `seqs.length` long. */
export function orderSeqs(seqs: readonly (Aiming | undefined)[], order: Int32Array, live: Int32Array, placed: Uint8Array): number {
  let total = 0;
  for (let k = 0; k < seqs.length; k++) if (seqs[k]) live[total++] = k;
  for (let a = 0; a < total; a++) placed[a] = 0;
  let n = 0;
  while (n < total) {
    const before = n;
    for (let a = 0; a < total; a++) {
      if (placed[a]) continue;
      const k = live[a];
      // Ready when no sequencer still to run aims at it.
      let ready = true;
      for (let b = 0; b < total && ready; b++) if (b !== a && !placed[b] && seqs[live[b]]!.aims[k] === 1) ready = false;
      if (ready) {
        placed[a] = 1;
        order[n++] = k;
      }
    }
    if (n === before) {
      // A loop: the lowest slot left goes next.
      for (let a = 0; a < total; a++)
        if (!placed[a]) {
          placed[a] = 1;
          order[n++] = live[a];
          break;
        }
    }
  }
  return n;
}
