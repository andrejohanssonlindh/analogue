// DK11.1 (D-183): FERMENT's generator, run in Node (no browser): each mode's notes from
// fixed seeds, on their frames; the notes played in (ECHO, CHAIN, ARP); MOD; the seed.
import { expect, test } from "@playwright/test";
import { ArpOrder, degreeNote, GenMode, GenSeq, genProgram, ModSource, SCALES, type GenProgram } from "../src/kit/seq/gen";
import { euclid, type Dest } from "../src/kit/seq/model";
import type { SeqSink } from "../src/kit/seq/notes";

const RATE = 48000;
const BLOCK = 128;
const SLOT = 2;

interface Ev {
  kind: "on" | "off";
  at: number;
  note: number;
  vel: number;
}

/** Runs a generator for `beats` at 120 BPM; `during(n, g, beat)` may play notes in. */
function run(p: Partial<GenProgram>, beats: number, during?: (n: number, g: GenSeq, beat: number) => void) {
  const g = new GenSeq(RATE);
  const prog = { ...genProgram(), ...p, slot: SLOT };
  g.setProgram(prog);
  const evs: Ev[] = [];
  const mods: number[] = [];
  let base = 0;
  let mod = 0;
  const sink: SeqSink = {
    note: (_s, f, note, vel) => evs.push({ kind: "on", at: base + f, note, vel }),
    off: (_s, f, note) => evs.push({ kind: "off", at: base + f, note, vel: 0 }),
    lock: () => {},
    unlock: () => {},
    mod: (_d: Dest, off: number) => (mod += off),
  };
  const bpm = 120;
  let beat = 0;
  const blocks = Math.ceil((beats * 60 * RATE) / bpm / BLOCK);
  for (let n = 0; n < blocks; n++) {
    base = n * BLOCK;
    during?.(n, g, beat);
    mod = 0;
    g.block(beat, bpm, BLOCK, true, 1, sink);
    mods.push(mod);
    beat += (BLOCK * bpm) / (60 * RATE);
  }
  return { evs, ons: evs.filter((e) => e.kind === "on"), g, mods };
}

/** Frame of a beat at 120 BPM. */
const frameOf = (beat: number) => Math.ceil(beat * 24000 - 1e-6) || 0;
const inScale = (p: GenProgram, n: number) => SCALES[p.scale].includes((((n - p.root) % 12) + 12) % 12);
const STEP = 0.25; // a sixteenth, in beats

test.describe("DK11.1 the generator", () => {
  test("DRIFT: in the scale, on the step frames; CHANGE 0 repeats exactly; the same seed gives the same notes", () => {
    const p = { ...genProgram(), mode: GenMode.Drift, change: 0, density: 1, length: 8, scale: 1, root: 2 };
    const a = run(p, 8);
    expect(a.ons.length).toBe(32);
    for (const e of a.ons) expect(inScale(p, e.note)).toBe(true);
    a.ons.forEach((e, i) => expect(e.at).toBe(frameOf(i * STEP)));
    // Each loop of 8 the same.
    const notes = a.ons.map((e) => e.note);
    for (let i = 8; i < notes.length; i++) expect(notes[i]).toBe(notes[i - 8]);
    expect(new Set(notes).size).toBeGreaterThan(2);
    expect(run(p, 8).ons.map((e) => e.note)).toEqual(notes);
    expect(run({ ...p, seed: 2 }, 8).ons.map((e) => e.note)).not.toEqual(notes);
    // Notes within RANGE octaves of the root's octave.
    const lo = 12 * (p.octave + 1) + p.root;
    for (const n of notes) expect(n >= lo && n <= lo + 12 * p.range).toBe(true);
  });

  test("DRIFT: DENSITY sets how many steps play; CHANGE mutates the loop; HOLD freezes it", () => {
    const loops = 16;
    const half = run({ mode: GenMode.Drift, change: 0.5, density: 0.5, length: 16 }, loops * 4);
    const frac = half.ons.length / (16 * loops);
    expect(frac).toBeGreaterThan(0.35);
    expect(frac).toBeLessThan(0.65);
    // With CHANGE, loops differ.
    const all = run({ mode: GenMode.Drift, change: 0.5, density: 1, length: 16 }, 16);
    const n = all.ons.map((e) => e.note);
    expect(n.slice(0, 16)).not.toEqual(n.slice(48, 64));
    const held = run({ mode: GenMode.Drift, change: 0.5, density: 1, length: 16, hold: true }, 16).ons.map((e) => e.note);
    expect(held.slice(0, 16)).toEqual(held.slice(48, 64));
  });

  test("gates end GATE steps after their note", () => {
    const r = run({ mode: GenMode.Drift, change: 0, density: 1, length: 4, gate: 0.5 }, 2);
    const on = r.ons[1];
    const off = r.evs.find((e) => e.kind === "off" && e.note === on.note && e.at > on.at)!;
    expect(off.at - on.at).toBe(frameOf(STEP + 0.5 * STEP) - frameOf(STEP));
  });

  test("WALK: each move at most SPREAD degrees, in the range", () => {
    const p = { ...genProgram(), mode: GenMode.Walk, density: 1, spread: 2, scale: 0, range: 2, change: 0.3 };
    const r = run(p, 16);
    const sc = SCALES[0];
    const deg = (n: number) => {
      const rel = n - 12 * (p.octave + 1);
      return Math.floor(rel / 12) * sc.length + sc.indexOf(rel % 12);
    };
    const d = r.ons.map((e) => deg(e.note));
    for (const x of d) expect(x >= 0 && x <= 14).toBe(true);
    for (let i = 1; i < d.length; i++) expect(Math.abs(d[i] - d[i - 1])).toBeLessThanOrEqual(2);
  });

  test("EUCLID: rhythm A's hits play the root and the fifth in turn; B's the melody", () => {
    const p = { ...genProgram(), mode: GenMode.Euclid, density: 1, length: 16, hitsA: 4, rotA: 0, hitsB: 0, scale: 1, root: 0, octave: 3 };
    const r = run(p, 4);
    expect(r.ons.map((e) => e.at)).toEqual([0, 4, 8, 12].map((i) => frameOf(i * STEP)));
    expect(r.ons.map((e) => e.note)).toEqual([48, 55, 48, 55]);
    // B: 3 hits over 8, rotated by 1.
    const b = run({ ...p, length: 8, hitsA: 0, hitsB: 3, rotB: 1 }, 2);
    // The same hits as RECIPE's Euclid fill.
    const want = euclid(3, 8, 1).flatMap((on, i) => (on ? [i] : []));
    expect(want).toEqual([1, 4, 7]);
    expect(b.ons.map((e) => Math.round(e.at / frameOf(STEP)))).toEqual(want);
  });

  test("CELLS: rule 90 from one cell draws its triangle, a generation a loop", () => {
    const p = { ...genProgram(), mode: GenMode.Cells, density: 1, length: 16, rule: 90, oneCell: true, change: 0, range: 3, scale: 11 };
    const r = run(p, 16);
    const rows: number[][] = [[], [], [], []];
    for (const e of r.ons) {
      const step = Math.round(e.at / frameOf(STEP));
      if (step < 64) rows[Math.floor(step / 16)].push(step % 16);
    }
    expect(rows).toEqual([[8], [7, 9], [6, 10], [5, 7, 9, 11]]);
    // A cell's place is its degree.
    expect(r.ons[0].note).toBe(degreeNote(p, 0, 8));
  });

  test("ECHO: a note played in comes back DELAY steps later, INTERVAL degrees higher each time; THRU plays it at once", () => {
    const p = { ...genProgram(), mode: GenMode.Echo, density: 1, delay: 3, repeats: 3, interval: 2, scale: 0, root: 0, octave: 3, thru: true, gate: 0.5 };
    // C4 (60) in at beat 1 exactly.
    const r = run(p, 4, (_n, g, beat) => {
      if (beat <= 1 && beat + (BLOCK * 120) / (60 * RATE) > 1) g.input(60, 100, 1);
    });
    expect(r.ons.map((e) => [e.at, e.note])).toEqual([
      [frameOf(1), 60],
      [frameOf(1 + 3 * STEP), 64],
      [frameOf(1 + 6 * STEP), 67],
      [frameOf(1 + 9 * STEP), 71],
    ]);
    // Each repeat softer.
    expect(r.ons[3].vel).toBeLessThan(r.ons[1].vel);
    // INVERT: odd repeats mirrored about the root's octave.
    const inv = run({ ...p, invert: true, thru: false }, 4, (_n, g, beat) => {
      if (beat <= 1 && beat + (BLOCK * 120) / (60 * RATE) > 1) g.input(60, 100, 1);
    });
    expect(inv.ons.map((e) => e.note)).toEqual([degreeNote(p, 0, -9), degreeNote(p, 0, 11), degreeNote(p, 0, -13)]);
  });

  test("CHAIN: plays on from the notes played in, with only the intervals it learnt", () => {
    const tune = [60, 62, 64, 62, 60, 67, 64, 60];
    let k = 0;
    const r = run({ mode: GenMode.Chain, density: 1, thru: false, scale: 11, octave: 4, range: 2 }, 24, (_n, g, beat) => {
      // One note a beat for the first 8 beats.
      for (; k < tune.length && beat >= k; k++) g.input(tune[k], 100, k);
    });
    const learnt = new Set<number>();
    for (let i = 1; i < tune.length; i++) learnt.add(tune[i] - tune[i - 1]);
    expect(r.g.learntCount).toBe(learnt.size);
    const out = r.ons.map((e) => e.note);
    expect(out.length).toBeGreaterThan(10);
    for (let i = 1; i < out.length; i++) {
      const iv = out[i] - out[i - 1];
      // A learnt interval, or a restart from the first note.
      expect(learnt.has(iv) || out[i] === tune[0]).toBe(true);
    }
  });

  test("ARP: the held notes in each order, over OCTAVES; DENSITY 1 plays every step", () => {
    const chord = [64, 60, 67];
    const play = (order: ArpOrder, octaves = 1) =>
      run({ mode: GenMode.Arp, order, octaves, density: 1, thru: false, ratchet: 0 }, 2, (n, g) => {
        if (n === 0) for (const c of chord) g.input(c, 100, 0);
      }).ons.map((e) => e.note);
    expect(play(ArpOrder.Up).slice(0, 6)).toEqual([60, 64, 67, 60, 64, 67]);
    expect(play(ArpOrder.Down).slice(0, 6)).toEqual([67, 64, 60, 67, 64, 60]);
    expect(play(ArpOrder.UpDown).slice(0, 8)).toEqual([60, 64, 67, 64, 60, 64, 67, 64]);
    expect(play(ArpOrder.Converge).slice(0, 6)).toEqual([60, 67, 64, 60, 67, 64]);
    expect(play(ArpOrder.Played).slice(0, 6)).toEqual([64, 60, 67, 64, 60, 67]);
    expect(play(ArpOrder.Up, 2).slice(0, 6)).toEqual([60, 64, 67, 72, 76, 79]);
    for (const n of play(ArpOrder.Random)) expect(chord).toContain(n);
    // Let go: nothing more (without HOLD).
    const r = run({ mode: GenMode.Arp, density: 1, thru: false }, 2, (n, g) => {
      if (n === 0) g.input(60, 100, 0);
      if (n === 100) g.input(60, 0, NaN);
    });
    expect(r.ons.every((e) => e.at < 101 * BLOCK)).toBe(true);
  });

  test("MOD: each step's velocity as an offset on the destination while running", () => {
    const mod = { slot: 4, param: 1, min: 0, max: 10 };
    const r = run({ mode: GenMode.Drift, density: 1, change: 0, velSpread: 1, mod, modSource: ModSource.Velocity, modDepth: 1 }, 2);
    const vals = new Set(r.mods.filter((m) => m !== 0).map((m) => m.toFixed(3)));
    expect(vals.size).toBeGreaterThan(2);
    for (const m of r.mods) expect(Math.abs(m)).toBeLessThanOrEqual(5 + 1e-9);
  });

  test("the follow switch: the last note in sets the root", () => {
    const p = { ...genProgram(), mode: GenMode.Euclid, density: 1, length: 4, hitsA: 1, hitsB: 0, follow: true, root: 0, octave: 3 };
    const r = run(p, 3, (n, g) => {
      if (n === 200) g.input(62, 100, NaN);
    });
    // Root C3 (48) first, then D3 (50) once D came in.
    expect(r.ons[0].note).toBe(48);
    expect(r.ons[r.ons.length - 1].note).toBe(50);
  });

  test("DK11.8: a note in that comes after a step, inside the same block, waits for the next step", () => {
    // The step at beat 1 is frame 24000; the block holding it starts at frame 23936 (187·128).
    const stepBlock = Math.floor(frameOf(1) / BLOCK);
    const late = run({ mode: GenMode.Arp, density: 1, thru: false }, 1.6, (n, g) => {
      if (n === stepBlock) g.input(60, 100, 1 + 0.002);
    });
    expect(late.ons.map((e) => `${e.note}@${e.at}`)).toEqual([`60@${frameOf(1.25)}`, `60@${frameOf(1.5)}`]);
    // Just before the step: it plays on it.
    const early = run({ mode: GenMode.Arp, density: 1, thru: false }, 1.6, (n, g) => {
      if (n === stepBlock) g.input(60, 100, 1 - 0.002);
    });
    expect(early.ons[0].at).toBe(frameOf(1));
  });
});
