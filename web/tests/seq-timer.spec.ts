// DK13.1 (D-197): TIMER's step-order clock, run in Node (no browser) against a fake target
// that has an 8-step sequencer: ADVANCE moves it, TRIGGER plays its step, its light says
// where it is. The events of a block reach the target after the block, as in the host.
import { expect, test } from "@playwright/test";
import type { Dest } from "../src/kit/seq/model";
import type { SeqSink } from "../src/kit/seq/notes";
import { stepOfNote, TimerPattern, timerProgram, TimerSeq, type TimerProgram } from "../src/kit/seq/timer";

const RATE = 48000;
const BLOCK = 128;
const SLOT = 3;
const ADV = 40;
const TRIG = 41;
const RUN = 42;

interface Hit {
  at: number;
  step: number;
  /** ADVANCE actions sent with it. */
  moves: number;
}

class Target {
  at = 0;
  hits: Hit[] = [];
  locks: { at: number; value: number }[] = [];
  unlocks: number[] = [];
  private moves = 0;
  private q: { frame: number; param: number }[] = [];
  constructor(readonly steps = 8) {}

  sink(base: () => number): SeqSink {
    return {
      note: () => {},
      off: () => {},
      mod: () => {},
      lock: (_o, d: Dest, frame, value) => {
        expect(d.slot).toBe(SLOT);
        expect(d.param).toBe(RUN);
        this.locks.push({ at: base() + frame, value });
      },
      unlock: (_o, d: Dest, frame) => {
        expect(d.param).toBe(RUN);
        this.unlocks.push(base() + frame);
      },
      action: (slot, frame, param) => {
        expect(slot).toBe(SLOT);
        this.q.push({ frame: base() + frame, param });
      },
      indicator: (slot, k) => (slot === SLOT && k === 0 ? this.at : NaN),
    };
  }

  /** The block's events, in order, after it (the host applies them while the engine runs). */
  apply(): void {
    for (const e of this.q) {
      if (e.param === ADV) {
        this.at = (this.at + 1) % this.steps;
        this.moves++;
      } else if (e.param === TRIG) {
        this.hits.push({ at: e.frame, step: this.at, moves: this.moves });
        this.moves = 0;
      }
    }
    this.q = [];
  }
}

interface RunOpts {
  bpm?: number;
  running?: boolean;
  start?: number;
  during?: (n: number, t: TimerSeq, beat: number, target: Target) => void;
}

function program(p: Partial<TimerProgram>): TimerProgram {
  return { ...timerProgram(), slot: SLOT, advance: ADV, trigger: TRIG, hold: { slot: SLOT, param: RUN, min: 0, max: 1 }, light: 0, ...p };
}

/** Runs TIMER for `beats` of the desk clock (or of its own when `own`). */
function run(p: Partial<TimerProgram>, beats: number, o: RunOpts = {}) {
  const target = new Target();
  if (o.start !== undefined) target.at = o.start;
  const t = new TimerSeq(RATE, 7);
  const prog = program(p);
  let base = 0;
  const sink = target.sink(() => base);
  t.setProgram(prog, sink);
  const bpm = o.bpm ?? 120;
  let beat = 0;
  const blocks = Math.ceil((beats * 60 * RATE) / (p.own ? prog.bpm : bpm) / BLOCK);
  for (let n = 0; n < blocks; n++) {
    base = n * BLOCK;
    o.during?.(n, t, beat, target);
    t.block(beat, bpm, BLOCK, o.running ?? true, 1, sink);
    target.apply();
    beat += (BLOCK * bpm) / (60 * RATE);
  }
  return { target, t, hits: target.hits, steps: target.hits.map((h) => h.step) };
}

/** The frame of a beat at `bpm`. */
const frameOf = (beat: number, bpm = 120) => Math.max(0, Math.ceil((beat * 60 * RATE) / bpm - 1e-6));
const S = 0.25; // a sixteenth, in beats
const repeat = (xs: number[], n: number) => Array.from({ length: n }, (_, i) => xs[i % xs.length]);

test.describe("DK13.1 the step-order clock", () => {
  test("NORMAL: one step a sixteenth on its frame; it moves the target from where it is, then plays", () => {
    const r = run({ pattern: TimerPattern.Normal }, 4, { start: 5 });
    expect(r.steps).toEqual(repeat([0, 1, 2, 3, 4, 5, 6, 7], 16));
    r.hits.forEach((h, i) => expect(h.at).toBe(frameOf(i * S)));
    // From step 6 (index 5) to step 1: three ADVANCEs; then one each.
    expect(r.hits[0].moves).toBe(3);
    expect(r.hits.slice(1).every((h) => h.moves === 1)).toBe(true);
  });

  test("each pattern's order for lengths 1, 5 and 8", () => {
    const order = (pattern: TimerPattern, length: number, extra: Partial<TimerProgram> = {}) => run({ pattern, length, ...extra }, 5).steps.slice(0, 16);
    expect(order(TimerPattern.Normal, 5)).toEqual(repeat([0, 1, 2, 3, 4], 16));
    expect(order(TimerPattern.Normal, 1)).toEqual(repeat([0], 16));
    expect(order(TimerPattern.Reverse, 8)).toEqual(repeat([7, 6, 5, 4, 3, 2, 1, 0], 16));
    expect(order(TimerPattern.Reverse, 5)).toEqual(repeat([4, 3, 2, 1, 0], 16));
    expect(order(TimerPattern.Reverse, 1)).toEqual(repeat([0], 16));
    expect(order(TimerPattern.Bounce, 5)).toEqual(repeat([0, 1, 2, 3, 4, 3, 2, 1], 16));
    expect(order(TimerPattern.Bounce, 8)).toEqual(repeat([0, 1, 2, 3, 4, 5, 6, 7, 6, 5, 4, 3, 2, 1], 16));
    expect(order(TimerPattern.Bounce, 1)).toEqual(repeat([0], 16));
    expect(order(TimerPattern.OddEven, 8)).toEqual(repeat([0, 2, 4, 6, 1, 3, 5, 7], 16));
    expect(order(TimerPattern.OddEven, 5)).toEqual(repeat([0, 2, 4, 1, 3], 16));
    expect(order(TimerPattern.OddEven, 1)).toEqual(repeat([0], 16));
    // SHUFFLE: an order of the steps, kept; the same seed gives it again, a new pick another.
    for (const n of [1, 5, 8]) {
      const a = order(TimerPattern.Shuffle, n, { seed: 9 });
      expect([...a.slice(0, n)].sort()).toEqual([...Array(n).keys()]);
      expect(a).toEqual(repeat(a.slice(0, n), 16));
      expect(order(TimerPattern.Shuffle, n, { seed: 9 })).toEqual(a);
    }
    const s8 = order(TimerPattern.Shuffle, 8, { seed: 9 });
    expect(s8.slice(0, 8)).not.toEqual([0, 1, 2, 3, 4, 5, 6, 7]);
    expect(order(TimerPattern.Shuffle, 8, { seed: 9, shuffle: 1 })).not.toEqual(s8);
    expect(order(TimerPattern.Shuffle, 8, { seed: 10 })).not.toEqual(s8);
    // RANDOM: within the length, seeded, not one step over and over.
    for (const n of [1, 5, 8]) {
      const a = run({ pattern: TimerPattern.Random, length: n, seed: 4 }, 16).steps;
      expect(a.every((s) => s >= 0 && s < n)).toBe(true);
      expect(run({ pattern: TimerPattern.Random, length: n, seed: 4 }, 16).steps).toEqual(a);
      expect(new Set(a).size).toBe(n);
    }
    expect(run({ pattern: TimerPattern.Random, length: 8, seed: 5 }, 16).steps).not.toEqual(run({ pattern: TimerPattern.Random, length: 8, seed: 4 }, 16).steps);
    // CUSTOM: its own steps, up to 16, a step more than once.
    expect(order(TimerPattern.Custom, 8, { custom: [2, 2, 7, 0] })).toEqual(repeat([2, 2, 7, 0], 16));
    const long = [7, 6, 5, 4, 3, 2, 1, 0, 0, 1, 2, 3, 4, 5, 6, 7];
    expect(run({ pattern: TimerPattern.Custom, custom: long }, 8).steps).toEqual(repeat(long, 32));
    // CUSTOM with no steps yet plays NORMAL over LENGTH.
    expect(order(TimerPattern.Custom, 3)).toEqual(repeat([0, 1, 2], 16));
  });

  test("SWING puts every second step a third of a step late", () => {
    const r = run({ swing: true }, 2);
    r.hits.forEach((h, i) => expect(h.at).toBe(frameOf(i * S + (i % 2 ? S / 3 : 0))));
  });

  test("MICRO moves each step by its own 1/180 of a step, early or late; off, nothing moves", () => {
    const microSteps = [0, 0, 60, -30, 0, 0, 0, -60];
    const r = run({ micro: true, microSteps }, 4);
    expect(r.steps).toEqual(repeat([0, 1, 2, 3, 4, 5, 6, 7], 16));
    r.hits.forEach((h, i) => expect(h.at).toBe(frameOf(i * S + (microSteps[i % 8] / 180) * S)));
    const off = run({ micro: false, microSteps }, 2);
    off.hits.forEach((h, i) => expect(h.at).toBe(frameOf(i * S)));
    // SWING and MICRO add; a step never plays before the step before it.
    const both = run({ micro: true, swing: true, microSteps: [0, 60, -60, 0, 0, 0, 0, 0] }, 1);
    expect(both.hits[1].at).toBe(frameOf(S + S / 3 + S / 3));
    expect(both.hits[2].at).toBe(both.hits[1].at);
  });

  test("MULTI plays a step on that many clock steps before the pattern moves on", () => {
    const plays = [1, 3, 1, 2, 1, 1, 1, 1];
    const r = run({ multi: true, plays, length: 4 }, 4);
    expect(r.steps).toEqual(repeat([0, 1, 1, 1, 2, 3, 3], 16));
    // A repeat moves nothing (no ADVANCE), it plays again.
    expect(r.hits[2].moves).toBe(0);
    r.hits.forEach((h, i) => expect(h.at).toBe(frameOf(i * S)));
    expect(run({ multi: false, plays, length: 4 }, 2).steps).toEqual(repeat([0, 1, 2, 3], 8));
    // With REVERSE, the plays follow the step, not the place.
    expect(run({ multi: true, plays, length: 4, pattern: TimerPattern.Reverse }, 2).steps).toEqual(repeat([3, 3, 2, 1, 1, 1, 0], 8));
  });

  test("RATE ×3 and ÷2 of a sixteenth", () => {
    const fast = run({ rate: 2 }, 2);
    expect(fast.hits.length).toBe(24);
    fast.hits.forEach((h, i) => expect(h.at).toBe(frameOf((i * S) / 3)));
    const slow = run({ rate: 4 }, 4);
    expect(slow.hits.length).toBe(8);
    slow.hits.forEach((h, i) => expect(h.at).toBe(frameOf(i * 2 * S)));
  });

  test("its own clock: TEMPO, with the desk stopped", () => {
    const r = run({ own: true, bpm: 90 }, 2, { running: false });
    expect(r.hits.length).toBe(8);
    r.hits.forEach((h, i) => expect(h.at).toBe(frameOf(i * S, 90)));
    // On the desk clock with the desk stopped, nothing plays.
    expect(run({ own: false }, 2, { running: false }).hits.length).toBe(0);
  });

  test("it holds the target's RUN off while it plays and lets go when it stops", () => {
    const r = run({}, 2, { during: (n, t) => n === 200 && t.setProgram(program({ on: false })) });
    expect(r.target.locks).toEqual([{ at: 0, value: 0 }]);
    expect(r.target.unlocks).toEqual([200 * BLOCK]);
    expect(r.hits.every((h) => h.at < 200 * BLOCK)).toBe(true);
    // RUN off from the start: no hold, nothing plays.
    const off = run({ on: false }, 2);
    expect(off.target.locks.length).toBe(0);
    expect(off.hits.length).toBe(0);
  });

  test("notes in: running, a step's note picks the next step and the pattern goes on; stopped, it plays at once", () => {
    expect([60, 62, 64, 65, 67, 69, 70, 71, 61, 66].map(stepOfNote)).toEqual([0, 1, 2, 3, 4, 5, 6, 7, -1, -1]);
    expect(stepOfNote(36 + 7)).toBe(4);
    // E (step 3) arrives between steps 2 and 3 (beat 0.3): the step at beat 0.5 plays step 3.
    const r = run({}, 2, { during: (n, t, beat) => n === 57 && t.input(64 + 12, 100, beat) });
    expect(r.steps.slice(0, 6)).toEqual([0, 1, 2, 2, 3, 4]);
    // A note other than a step's, running, changes nothing.
    expect(run({}, 2, { during: (n, t, beat) => n === 57 && t.input(61, 100, beat) }).steps).toEqual(repeat([0, 1, 2, 3, 4, 5, 6, 7], 8));
    // Stopped (the desk's transport): each note plays at once, a step's note its step,
    // another the pattern's next step.
    const s = run({}, 1, {
      running: false,
      during: (n, t) => {
        if (n === 10) t.input(67, 100);
        if (n === 20) t.input(61, 100);
        if (n === 30) t.input(61, 100);
        if (n === 40) t.input(60, 0);
      },
    });
    expect(s.hits.map((h) => [h.at, h.step])).toEqual([
      [10 * BLOCK, 4],
      [20 * BLOCK, 0],
      [30 * BLOCK, 1],
    ]);
  });

  test("RESET plays the pattern's first step next", () => {
    const r = run({ pattern: TimerPattern.Reverse }, 2, { during: (n, t) => n === 100 && t.reset() });
    // Steps 0..4 by frame 12 800 (beat 0.533 → step at 0.5 was the 3rd); next is the first again.
    expect(r.steps.slice(0, 7)).toEqual([7, 6, 5, 7, 6, 5, 4]);
  });

  test("it follows the target's light: a hand on the target's ADVANCE between steps is no harm", () => {
    const r = run({}, 2, { during: (n, _t, _b, target) => n === 60 && (target.at = (target.at + 3) % 8) });
    expect(r.steps).toEqual(repeat([0, 1, 2, 3, 4, 5, 6, 7], 8));
  });

  test("a target with fewer steps: steps past its end wrap", () => {
    const target = new Target(4);
    const t = new TimerSeq(RATE, 7);
    let base = 0;
    const sink = target.sink(() => base);
    t.setProgram(program({ steps: 4, length: 6 }), sink);
    for (let n = 0; n < 375; n++) {
      base = n * BLOCK;
      t.block((n * BLOCK * 120) / (60 * RATE), 120, BLOCK, true, 1, sink);
      target.apply();
    }
    expect(target.hits.map((h) => h.step).slice(0, 8)).toEqual([0, 1, 2, 3, 0, 1, 0, 1]);
  });
});

test.describe("DK13.6 the DK13 verifier's findings", () => {
  /** A sink that records which Dest objects lock and unlock get, for two targets. */
  function recorder() {
    const locks: { d: Dest; at: number }[] = [];
    const unlocks: { d: Dest; at: number }[] = [];
    const trig: { slot: number; at: number }[] = [];
    let base = 0;
    const sink: SeqSink = {
      note: () => {},
      off: () => {},
      mod: () => {},
      lock: (_o, d, f) => locks.push({ d, at: base + f }),
      unlock: (_o, d, f) => unlocks.push({ d, at: base + f }),
      action: (slot, f, param) => param === TRIG && trig.push({ slot, at: base + f }),
      indicator: () => 0,
    };
    return { sink, locks, unlocks, trig, setBase: (b: number) => (base = b) };
  }

  test("no Dest is made on the block path: every unlock gets one object, made before the blocks", () => {
    const r = recorder();
    const t = new TimerSeq(RATE, 7);
    const a = program({});
    const b = program({ slot: 5, hold: { slot: 5, param: RUN, min: 0, max: 1 } });
    t.setProgram(a, r.sink);
    let running = true;
    for (let n = 0; n < 600; n++) {
      r.setBase(n * BLOCK);
      // Stop and start the desk twice, then change the target while running.
      if (n === 100 || n === 300) running = false;
      if (n === 200 || n === 400) running = true;
      if (n === 500) t.setProgram(b, r.sink);
      t.block((n * BLOCK) / 24000, 120, BLOCK, running, n < 200 ? 1 : n < 400 ? 2 : 3, r.sink);
    }
    // Held on each start, let go on each stop and on the target change.
    expect(r.locks.map((l) => [l.d.slot, l.at])).toEqual([
      [SLOT, 0],
      [SLOT, 200 * BLOCK],
      [SLOT, 400 * BLOCK],
      [5, 500 * BLOCK],
    ]);
    expect(r.unlocks.map((u) => [u.d.slot, u.at])).toEqual([
      [SLOT, 100 * BLOCK],
      [SLOT, 300 * BLOCK],
      [SLOT, 500 * BLOCK],
    ]);
    // The lock gets the program's own Dest; every unlock the same object, not a new one.
    expect(r.locks[0].d).toBe(a.hold);
    expect(r.locks[3].d).toBe(b.hold);
    expect(r.unlocks[1].d).toBe(r.unlocks[0].d);
    expect(r.unlocks[2].d).toBe(r.unlocks[0].d);
    // After the change, the new target plays and the old one does not.
    expect(r.trig.filter((x) => x.at >= 500 * BLOCK).every((x) => x.slot === 5)).toBe(true);
    expect(r.trig.some((x) => x.at >= 500 * BLOCK)).toBe(true);
  });

  test("on its own clock, a note routed at the desk's beat picks the next step (the desk far ahead)", () => {
    // The desk is at beat 32 and runs on; TIMER started on its own clock at beat 0.
    const r = run({ own: true, bpm: 120 }, 2, { during: (n, t) => n === 57 && t.input(64, 100, 32 + (n * BLOCK) / 24000) });
    expect(r.steps.slice(0, 6)).toEqual([0, 1, 2, 2, 3, 4]);
    // And many of them do not fill its list: each is taken.
    const many = run({ own: true, bpm: 60 }, 2, {
      during: (n, t) => {
        if (n < 100) t.input(62, 100, 64 + n);
        if (n === 150) t.input(71, 100, 400);
      },
    });
    expect(many.steps).toContain(7);
  });
});

test("DK13.8: a note routed at a desk beat just before a switch to its own clock is taken at once too", () => {
  // The desk runs at beat 32; TIMER on the desk clock gets the note, then goes to its own clock.
  const r = run({}, 2, {
    running: false,
    during: (n, t) => {
      if (n === 5) {
        t.input(64, 100, 32);
        t.setProgram(program({ own: true }));
      }
    },
  });
  expect(r.steps.slice(0, 4)).toEqual([2, 0, 1, 2]);
});
