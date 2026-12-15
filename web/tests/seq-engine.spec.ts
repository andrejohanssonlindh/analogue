// DK10.1 (D-182): the step sequencer's engine, run in Node (no browser): every event's
// frame from the transport, the conditions, retrigs, ties, the pattern queue and chain,
// locks and LFOs, and the seed.
import { expect, test } from "@playwright/test";
import { StepSeq } from "../src/kit/seq/engine";
import { blankStep, Cond, emptyPattern, euclid, LfoMode, Trig, Wave, type Dest, type SeqPattern, type SeqProgram, type SeqStep } from "../src/kit/seq/model";
import type { SeqSink } from "../src/kit/seq/notes";

const RATE = 48000;
const BLOCK = 128;

interface Ev {
  kind: "on" | "off" | "lock" | "unlock";
  slot: number;
  at: number;
  note?: number;
  vel?: number;
  value?: number;
  owner?: number;
}

/** Runs a sequencer from START for `beats`, the transport advanced as the desk host's
 * DeskClock does; events at absolute frames. `during(block, seq)` may change things. */
function run(prog: SeqProgram, beats: number, bpm = 120, during?: (n: number, s: StepSeq, mods: Map<Dest, number>[]) => void) {
  const seq = new StepSeq(RATE, 0);
  seq.setProgram(prog);
  const evs: Ev[] = [];
  const mods: Map<Dest, number>[] = [];
  let base = 0;
  let cur = new Map<Dest, number>();
  const sink: SeqSink = {
    note: (slot, f, note, vel) => evs.push({ kind: "on", slot, at: base + f, note, vel }),
    off: (slot, f, note) => evs.push({ kind: "off", slot, at: base + f, note }),
    lock: (owner, d, f, value) => evs.push({ kind: "lock", slot: d.slot, at: base + f, value, owner }),
    unlock: (owner, d, f) => evs.push({ kind: "unlock", slot: d.slot, at: base + f, owner }),
    mod: (d, off) => cur.set(d, (cur.get(d) ?? 0) + off),
  };
  let beat = 0;
  const blocks = Math.ceil((beats * 60 * RATE) / bpm / BLOCK);
  for (let n = 0; n < blocks; n++) {
    base = n * BLOCK;
    during?.(n, seq, mods);
    cur = new Map();
    seq.block(beat, bpm, BLOCK, true, 1, sink);
    mods.push(cur);
    beat += (BLOCK * bpm) / (60 * RATE);
  }
  return { evs, seq, mods };
}

const frameOf = (beat: number, bpm = 120) => Math.ceil((beat * 60 * RATE) / bpm - 1e-6) || 0;
const ons = (evs: Ev[]) => evs.filter((e) => e.kind === "on");

function program(f: (p: SeqPattern) => void, patterns = 1): SeqProgram {
  const ps = Array.from({ length: patterns }, () => emptyPattern());
  ps.forEach((p) => (p.tracks[0].slot = 3));
  f(ps[0]);
  return { patterns: ps, pattern: 0, chain: [], seed: 1, fill: false };
}

function step(o: Partial<SeqStep> = {}): SeqStep {
  return { ...blankStep(60, 100, 0.5), ...o };
}

test.describe("DK10.1 the step sequencer engine", () => {
  test("steps land on their exact frames at 120 and 133 BPM, gates end on theirs", () => {
    for (const bpm of [120, 133]) {
      const prog = program((p) => {
        for (const i of [0, 3, 4, 8, 13]) p.tracks[0].steps[i] = step({ gate: 1.5, notes: [60 + i] });
      });
      const { evs } = run(prog, 4.5, bpm);
      const on = ons(evs).map((e) => e.at);
      expect(on).toEqual([0, 3, 4, 8, 13, 16].map((s) => frameOf(s / 4, bpm)));
      const off = evs.filter((e) => e.kind === "off").map((e) => e.at);
      expect(off.slice(0, 5)).toEqual([0, 3, 4, 8, 13].map((s) => frameOf((s + 1.5) / 4, bpm)));
    }
  });

  test("swing and micro-timing move steps by their share of a step", () => {
    const prog = program((p) => {
      p.swing = 75;
      p.tracks[0].steps[0] = step();
      p.tracks[0].steps[1] = step();
      p.tracks[0].steps[4] = step({ micro: 12 });
      p.tracks[0].steps[8] = step({ micro: -12 });
    });
    const on = ons(run(prog, 3).evs).map((e) => e.at);
    expect(on).toEqual([0, frameOf(1.5 / 4), frameOf(4.5 / 4), frameOf(7.5 / 4)]);
  });

  test("polymeter: tracks of 3 and 4 steps run free over the pattern", () => {
    const prog = program((p) => {
      p.tracks[0].length = 3;
      p.tracks[0].steps = [step(), null, null];
      p.tracks[1] = { ...p.tracks[1], slot: 4, length: 4, steps: [step({ notes: [48] }), null, null, null] };
    });
    const { evs } = run(prog, 3 - 0.01);
    expect(ons(evs).filter((e) => e.slot === 3).map((e) => e.at)).toEqual([0, 3, 6, 9].map((s) => frameOf(s / 4)));
    expect(ons(evs).filter((e) => e.slot === 4).map((e) => e.at)).toEqual([0, 4, 8].map((s) => frameOf(s / 4)));
  });

  test("speeds: a 2× track plays twice as fast, a 1/2× one half", () => {
    const prog = program((p) => {
      p.tracks[0] = { ...p.tracks[0], speed: 6, length: 4, steps: [step(), step(), step(), step()] };
      p.tracks[1] = { ...p.tracks[1], slot: 4, speed: 2, length: 2, steps: [step(), step()] };
    });
    const { evs } = run(prog, 1 - 0.01);
    expect(ons(evs).filter((e) => e.slot === 3).map((e) => e.at)).toEqual([0, 1, 2, 3, 4, 5, 6, 7].map((s) => frameOf(s / 8)));
    expect(ons(evs).filter((e) => e.slot === 4).map((e) => e.at)).toEqual([0, 1].map((s) => frameOf(s / 2)));
  });

  test("conditions over 8 loops: A:B, FIRST, FILL, PRE, NEI, NOT NEI", () => {
    const loopsOf = (c: Partial<SeqStep>, fill = false, setup?: (p: SeqPattern) => void) => {
      const prog = program((p) => {
        p.tracks[0].length = 1;
        p.tracks[0].steps = [step(c)];
        setup?.(p);
      });
      prog.fill = fill;
      return ons(run(prog, 2 - 0.01).evs)
        .filter((e) => e.slot === 3)
        .map((e) => Math.round(e.at / frameOf(0.25)));
    };
    expect(loopsOf({ cond: Cond.Ratio, condA: 1, condB: 2 })).toEqual([0, 2, 4, 6]);
    expect(loopsOf({ cond: Cond.Ratio, condA: 2, condB: 4 })).toEqual([1, 5]);
    expect(loopsOf({ cond: Cond.First })).toEqual([0]);
    expect(loopsOf({ cond: Cond.NotFirst })).toEqual([1, 2, 3, 4, 5, 6, 7]);
    expect(loopsOf({ cond: Cond.Fill }, true)).toEqual([0, 1, 2, 3, 4, 5, 6, 7]);
    expect(loopsOf({ cond: Cond.Fill }, false)).toEqual([]);
    expect(loopsOf({ cond: Cond.NotFill }, true)).toEqual([]);
    // PRE: a 1:2 lock trig then a PRE note on a second step plays with it.
    const pre = program((p) => {
      p.tracks[0].length = 2;
      p.tracks[0].steps = [step({ trig: Trig.Lock, cond: Cond.Ratio, condA: 1, condB: 2 }), step({ cond: Cond.Pre })];
    });
    expect(ons(run(pre, 4 - 0.01).evs).map((e) => Math.round(e.at / frameOf(0.25)))).toEqual([1, 5, 9, 13]);
    const notPre = program((p) => {
      p.tracks[0].length = 2;
      p.tracks[0].steps = [step({ trig: Trig.Lock, cond: Cond.Ratio, condA: 1, condB: 2 }), step({ cond: Cond.NotPre })];
    });
    expect(ons(run(notPre, 4 - 0.01).evs).map((e) => Math.round(e.at / frameOf(0.25)))).toEqual([3, 7, 11, 15]);
    // NEI: track 1 plays when track 0's last condition held.
    const nei = program((p) => {
      p.tracks[0].length = 1;
      p.tracks[0].steps = [step({ cond: Cond.Ratio, condA: 2, condB: 2 })];
      p.tracks[1] = { ...p.tracks[1], slot: 4, length: 1, steps: [step({ cond: Cond.Nei })] };
    });
    expect(ons(run(nei, 2 - 0.01).evs).filter((e) => e.slot === 4).map((e) => Math.round(e.at / frameOf(0.25)))).toEqual([1, 3, 5, 7]);
    // NOT NEI: track 1 plays when track 0's last condition did not hold.
    const notNei = program((p) => {
      p.tracks[0].length = 1;
      p.tracks[0].steps = [step({ cond: Cond.Ratio, condA: 2, condB: 2 })];
      p.tracks[1] = { ...p.tracks[1], slot: 4, length: 1, steps: [step({ cond: Cond.NotNei })] };
    });
    expect(ons(run(notNei, 2 - 0.01).evs).filter((e) => e.slot === 4).map((e) => Math.round(e.at / frameOf(0.25)))).toEqual([0, 2, 4, 6]);
  });

  test("chance: about its share, and the same seed plays the same", () => {
    const prog = (seed: number) => {
      const p = program((pt) => {
        pt.tracks[0].length = 1;
        pt.tracks[0].steps = [step({ cond: Cond.Chance, condA: 30 })];
      });
      p.seed = seed;
      return p;
    };
    const a = ons(run(prog(7), 100).evs).map((e) => e.at);
    expect(a.length).toBeGreaterThan(400 * 0.25);
    expect(a.length).toBeLessThan(400 * 0.35);
    expect(ons(run(prog(7), 100).evs).map((e) => e.at)).toEqual(a);
    expect(ons(run(prog(8), 100).evs).map((e) => e.at)).not.toEqual(a);
  });

  test("retrig: hits over the gate with a velocity fade", () => {
    const prog = program((p) => {
      p.tracks[0].steps[0] = step({ gate: 1, retrig: 4, retrigFade: -0.5, vel: 100 });
    });
    const on = ons(run(prog, 1).evs);
    expect(on.map((e) => e.at)).toEqual([0, 1, 2, 3].map((j) => frameOf((j * 0.25) / 4)));
    expect(on.map((e) => e.vel)).toEqual([100, 83, 67, 50]);
    const offs = run(prog, 1).evs.filter((e) => e.kind === "off");
    expect(offs.map((e) => e.at)).toEqual([0, 1, 2, 3].map((j) => frameOf(((j + 0.5) * 0.25) / 4)));
  });

  test("chords, ties and slides", () => {
    const chord = program((p) => {
      p.tracks[0].steps[0] = step({ notes: [60, 64, 67] });
    });
    expect(ons(run(chord, 0.2).evs).map((e) => e.note)).toEqual([60, 64, 67]);
    // A slide 60 → 62: 62 starts before 60 ends (same frame, on first).
    const slide = program((p) => {
      p.tracks[0].steps[0] = step({ slide: true });
      p.tracks[0].steps[1] = step({ notes: [62] });
    });
    const s = run(slide, 0.6).evs.filter((e) => e.at === frameOf(0.25));
    expect(s.map((e) => `${e.kind}${e.note}`)).toEqual(["on62", "off60"]);
    // A slide onto the same note ties: one note-on, its off at the second step's gate.
    const tie = program((p) => {
      p.tracks[0].steps[0] = step({ slide: true });
      p.tracks[0].steps[1] = step();
    });
    const t = run(tie, 0.9).evs;
    expect(t.map((e) => `${e.kind}@${e.at}`)).toEqual([`on@0`, `off@${frameOf(0.25 + 0.125)}`]);
    // TIE gate: held to the next note trig.
    const held = program((p) => {
      p.tracks[0].steps[0] = step({ gate: -1 });
      p.tracks[0].steps[6] = step({ notes: [64] });
    });
    const h = run(held, 1.9).evs;
    expect(h.map((e) => `${e.kind}${e.note}@${e.at}`).slice(0, 3)).toEqual([`on60@0`, `off60@${frameOf(1.5)}`, `on64@${frameOf(1.5)}`]);
  });

  test("a repeated note is ended before it starts again", () => {
    const prog = program((p) => {
      p.tracks[0].steps[0] = step({ gate: 4 });
      p.tracks[0].steps[2] = step({ gate: 0.5 });
    });
    const e = run(prog, 1).evs.map((x) => `${x.kind}@${x.at}`);
    expect(e).toEqual([`on@0`, `off@${frameOf(0.5)}`, `on@${frameOf(0.5)}`, `off@${frameOf(0.5 + 0.125)}`]);
  });

  test("a queued pattern starts at the cycle's end; a chain plays in turn", () => {
    const prog = program((p) => {
      p.tracks[0].steps[0] = step({ notes: [60] });
    }, 2);
    prog.patterns[1].tracks[0].steps[0] = step({ notes: [72] });
    // Queued after half a bar: pattern 1 starts at beat 4.
    const q = run(prog, 8.5, 120, (n, s) => {
      if (n === 40) s.setProgram({ ...prog, pattern: 1 });
    });
    expect(ons(q.evs).map((e) => `${e.note}@${e.at}`)).toEqual([`60@0`, `72@${frameOf(4)}`, `72@${frameOf(8)}`]);
    const c = run({ ...prog, chain: [0, 1, 1] }, 16.5);
    expect(ons(c.evs).map((e) => e.note)).toEqual([60, 72, 72, 60, 72]);
  });

  test("locks hold from their trig to the track's next trig, then let go", () => {
    const lane: Dest = { slot: 5, param: 2, min: 0, max: 1 };
    const prog = program((p) => {
      p.tracks[0].lanes = [lane];
      p.tracks[0].steps[0] = step({ locks: [{ lane: 0, value: 0.75 }] });
      p.tracks[0].steps[4] = step({ trig: Trig.Lock, locks: [{ lane: 0, value: 0.25 }] });
      p.tracks[0].steps[8] = step();
    });
    const e = run(prog, 2.5).evs.filter((x) => x.kind === "lock" || x.kind === "unlock");
    expect(e.map((x) => `${x.kind}${x.value ?? ""}@${x.at}`)).toEqual([`lock0.75@0`, `lock0.25@${frameOf(1)}`, `unlock@${frameOf(2)}`]);
    // A lock trig plays no note.
    expect(ons(run(prog, 2.5).evs).map((x) => x.at)).toEqual([0, frameOf(2)]);
  });

  test("LFOs: a sine on its rate, a trig LFO restarts on each note", () => {
    const d: Dest = { slot: 5, param: 0, min: -1, max: 1 };
    const prog = program((p) => {
      p.tracks[0].lfos = [{ dest: d, wave: Wave.Sine, rate: 16, depth: 0.5, mode: LfoMode.Free, phase: 0 }];
    });
    const { mods } = run(prog, 4);
    // Block n starts at beat n·128/24000; a 16-step cycle is 4 beats; depth 0.5 of a range of 2.
    for (const n of [0, 100, 300, 500, 700]) {
      const beat = (n * BLOCK) / 24000;
      expect(mods[n].get(d)!).toBeCloseTo(Math.sin((2 * Math.PI * beat) / 4), 6);
    }
    const trig = program((p) => {
      p.tracks[0].steps[0] = step();
      p.tracks[0].steps[8] = step();
      p.tracks[0].lfos = [{ dest: d, wave: Wave.RampUp, rate: 4, depth: 1, mode: LfoMode.One, phase: 0 }];
    });
    const r = run(trig, 3).mods;
    // One shot from beat 0 over a beat: −2 → +2, then held at the end until the trig at beat 2.
    expect(r[94].get(d)!).toBeCloseTo(2 * (2 * ((94 * BLOCK) / 24000) - 1), 6);
    expect(r[300].get(d)!).toBeCloseTo(2, 3);
    expect(r[376].get(d)!).toBeLessThan(-1.9);
  });

  test("STOP ends every note and lock", () => {
    const lane: Dest = { slot: 5, param: 2, min: 0, max: 1 };
    const prog = program((p) => {
      p.tracks[0].lanes = [lane];
      p.tracks[0].steps[0] = step({ gate: -1, locks: [{ lane: 0, value: 1 }] });
    });
    const seq = new StepSeq(RATE);
    seq.setProgram(prog);
    const evs: string[] = [];
    const sink: SeqSink = {
      note: (_s, _f, n) => evs.push(`on${n}`),
      off: (_s, _f, n) => evs.push(`off${n}`),
      lock: () => evs.push("lock"),
      unlock: () => evs.push("unlock"),
      mod: () => {},
    };
    seq.block(0, 120, BLOCK, true, 1, sink);
    seq.block(0.01, 120, BLOCK, false, 1, sink);
    expect(evs).toEqual(["lock", "on60", "off60", "unlock"]);
  });

  test("DK10.11: a tied note ends at a pattern change and when its track is muted", () => {
    const prog = program((p) => {
      p.tracks[0].steps[0] = step({ gate: -1 });
    }, 2);
    // Pattern 1 (its track empty) queued at once: the tie ends at the bar's end, beat 4.
    const q = run(prog, 12, 120, (n, s) => {
      if (n === 2) s.setProgram({ ...prog, pattern: 1 });
    });
    expect(q.evs.filter((e) => e.kind === "on" || e.kind === "off").map((e) => `${e.kind}${e.note}@${e.at}`)).toEqual([`on60@0`, `off60@${frameOf(4)}`]);
    // Muted after a beat: it ends in that block.
    const m = run(prog, 6, 120, (n, s) => {
      if (n === 200) s.setProgram({ ...prog, patterns: prog.patterns.map((pt, i) => (i ? pt : { ...pt, tracks: pt.tracks.map((t, k) => (k ? t : { ...t, mute: true })) })) });
    });
    const offs = m.evs.filter((e) => e.kind === "off");
    expect(offs.length).toBe(1);
    expect(offs[0].at).toBeLessThan(frameOf(2));
    // Re-aimed at another slot after a beat: ends there too (DK10.11).
    const re = run(prog, 6, 120, (n, s) => {
      if (n === 200) s.setProgram({ ...prog, patterns: prog.patterns.map((pt, i) => (i ? pt : { ...pt, tracks: pt.tracks.map((t, k) => (k ? t : { ...t, slot: t.slot + 1 })) })) });
    });
    expect(re.evs.filter((e) => e.kind === "off").length).toBe(1);
    // The tied step itself cleared (no note left on the track): ends too (DK10.15).
    const cl = run(prog, 6, 120, (n, s) => {
      if (n === 200) s.setProgram({ ...prog, patterns: prog.patterns.map((pt, i) => (i ? pt : { ...pt, tracks: pt.tracks.map((t, k) => (k ? t : { ...t, steps: t.steps.map(() => null) })) })) });
    });
    const clOff = cl.evs.filter((e) => e.kind === "off");
    expect(clOff.length).toBe(1);
    expect(clOff[0].at).toBeLessThan(frameOf(2));
  });

  test("DK10.15: a chain that plays the same pattern again keeps a slide's tie across the loop", () => {
    const prog = program((p) => {
      p.tracks[0].steps[0] = step({ slide: true });
    });
    // As without a chain: one note, slid onto itself loop after loop (no off, no new on).
    expect(run(prog, 12).evs.filter((e) => e.kind === "on" || e.kind === "off").map((e) => `${e.kind}${e.note}`)).toEqual(["on60"]);
    const q = run({ ...prog, chain: [0] }, 12);
    expect(q.evs.filter((e) => e.kind === "on" || e.kind === "off").map((e) => `${e.kind}${e.note}`)).toEqual(["on60"]);
  });

  test("euclid spreads hits evenly", () => {
    const s = (h: number, n: number, r = 0) => euclid(h, n, r).map((x) => (x ? "x" : ".")).join("");
    expect(s(4, 16)).toBe("x...x...x...x...");
    expect(s(3, 8)).toBe("x..x..x.");
    expect(s(5, 8)).toBe("x.x.xx.x");
    expect(s(3, 8, 1)).toBe(".x..x..x");
  });
});
