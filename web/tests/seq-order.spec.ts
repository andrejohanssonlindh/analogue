// DK11.6 / DK11.9 (D-188): the order sequencers run in, in Node: one that plays another runs
// first, along chains in any slot order; every sequencer runs once; a loop falls back to
// slot order.
import { expect, test } from "@playwright/test";
import { orderSeqs, type Aiming } from "../src/kit/seq/order";

const N = 64;
/** Sequencers by slot, each playing the slots listed. */
function desk(aims: Record<number, number[]>): (Aiming | undefined)[] {
  const seqs: (Aiming | undefined)[] = Array(N).fill(undefined);
  for (const [slot, to] of Object.entries(aims)) {
    const a = new Uint8Array(N);
    for (const t of to) a[t] = 1;
    seqs[Number(slot)] = { aims: a };
  }
  return seqs;
}
function order(aims: Record<number, number[]>): number[] {
  const o = new Int32Array(N);
  const n = orderSeqs(desk(aims), o, new Int32Array(N), new Uint8Array(N));
  return [...o.slice(0, n)];
}

test.describe("DK11.9 the sequencers' run order", () => {
  test("a sequencer runs before those it plays; others keep slot order", () => {
    expect(order({ 18: [0], 19: [18] })).toEqual([19, 18]);
    expect(order({ 18: [0], 19: [1], 20: [2] })).toEqual([18, 19, 20]);
    // A chain in reversed slots: 21 → 20 → 19 → 18.
    expect(order({ 18: [0], 19: [18], 20: [19], 21: [20] })).toEqual([21, 20, 19, 18]);
    // Two playing one.
    const two = order({ 18: [3], 19: [18], 21: [18] });
    expect(two.indexOf(18)).toBe(2);
    // One playing itself does not stop it running.
    expect(order({ 18: [18, 0] })).toEqual([18]);
  });

  test("a loop runs every sequencer once, in slot order where it cannot do better", () => {
    expect(order({ 18: [19], 19: [18] })).toEqual([18, 19]);
    // A loop and one outside it that plays into it: the outsider first.
    expect(order({ 18: [19], 19: [18], 20: [19] })).toEqual([20, 18, 19]);
  });

  test("random desks: each sequencer once, none before one that plays it (no loops)", () => {
    let seed = 1;
    const rnd = () => ((seed = (seed * 1103515245 + 12345) >>> 0) / 2 ** 32);
    for (let n = 0; n < 2000; n++) {
      const slots = [...Array(8).keys()].map((k) => 18 + k).filter(() => rnd() < 0.6);
      // Aim only at a higher-ranked sequencer in a random ranking: no loops.
      const rank = [...slots].sort(() => rnd() - 0.5);
      const aims: Record<number, number[]> = {};
      rank.forEach((s, i) => (aims[s] = rank.slice(i + 1).filter(() => rnd() < 0.3).concat(rnd() < 0.5 ? [0] : [])));
      const o = order(aims);
      expect([...o].sort()).toEqual([...slots].sort());
      for (const [s, to] of Object.entries(aims)) for (const t of to) if (t >= 18) expect(o.indexOf(Number(s))).toBeLessThan(o.indexOf(t));
    }
  });
});
