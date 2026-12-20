// DK14.3 (D-202): SUPPER's song arranger, run in Node (no browser) block by block on a
// recording sink: each section's operations land on the frame of its first beat; entries
// repeat and follow (next, go to, once, stop, loop); LIVE launches wait for their quantized
// beat; ramps and tempo ramps run from the section's start; the same song gives the same
// frames.
import { expect, test } from "@playwright/test";
import type { SeqSink } from "../src/kit/seq/notes";
import { NEXT, SongOp, SongSeq, STOP, type SongEntry, type SongProgram, type SongSection } from "../src/kit/seq/song";

const RATE = 48000;
const BLOCK = 128;

interface Ev {
  at: number;
  kind: string;
  slot: number;
  a: number;
  b: number;
}

/** A section of `bars` 4-beat bars whose start sets parameter 0 of slot 0 to `mark`. */
const sec = (bars: number, mark: number, o: Partial<SongSection> = {}): SongSection => ({
  beats: bars * 4,
  ops: [{ op: SongOp.Set, slot: 0, a: 0, b: mark }],
  ramps: [],
  tempo: 0,
  tempoTo: 0,
  tempoBeats: 0,
  ...o,
});
const entry = (section: number, repeats = 1, next = NEXT, once = false): SongEntry => ({ section, repeats, next, once });
const song = (sections: SongSection[], entries: SongEntry[], o: Partial<SongProgram> = {}): SongProgram => ({ sections, entries, live: false, start: 0, loop: false, quantize: 4, ...o });

/** Run `p` from START for `seconds` at `bpm` (a tempo the song asks for is taken after the
 * block, as the host does); `during(block, seq)` may launch or jump. */
function run(p: SongProgram, bpm: number, seconds: number, during?: (blockIndex: number, s: SongSeq) => void): { ev: Ev[]; stopAt: number; seq: SongSeq; bpms: number[] } {
  const s = new SongSeq(RATE);
  s.setProgram(p);
  const ev: Ev[] = [];
  let base = 0;
  let stopAt = -1;
  let ask = 0;
  const bpms: number[] = [];
  const push = (kind: string) => (slot: number, frame: number, a: number, b = 0) => ev.push({ at: base + frame, kind, slot, a, b });
  const sink: SeqSink = {
    note: () => {},
    off: () => {},
    lock: () => {},
    unlock: () => {},
    mod: () => {},
    set: push("set"),
    cable: push("cable"),
    data: (slot, frame, k) => ev.push({ at: base + frame, kind: "data", slot, a: k, b: 0 }),
    mute: (slot, frame, on) => ev.push({ at: base + frame, kind: "mute", slot, a: 0, b: on ? 1 : 0 }),
    cue: push("cue"),
    action: push("action"),
    program: push("program"),
    tempo: (b) => (ask = b),
    stop: (frame) => (stopAt = base + frame),
  };
  let beat = 0;
  let running = true;
  const blocks = Math.ceil((seconds * RATE) / BLOCK);
  for (let i = 0; i < blocks; i++) {
    during?.(i, s);
    s.block(beat, bpm, BLOCK, running, 1, sink);
    if (running) beat += (BLOCK * bpm) / (60 * RATE);
    if (ask > 0) {
      bpm = ask;
      bpms.push(ask);
      ask = 0;
    }
    if (stopAt >= 0) running = false;
    base += BLOCK;
  }
  return { ev, stopAt, seq: s, bpms };
}
/** The frame of beat `b` at a steady tempo (the first frame at or after it). */
const frameOf = (b: number, bpm: number) => Math.max(0, Math.ceil((b * 60 * RATE) / bpm - 1e-6));
const marks = (ev: Ev[]) => ev.filter((e) => e.kind === "set" && e.slot === 0 && e.a === 0).map((e) => [e.b, e.at]);

for (const bpm of [120, 133]) {
  test(`sections start on the frame of their first beat at ${bpm} BPM, every operation there`, () => {
    const a = sec(1, 1);
    const b = sec(2, 2, {
      ops: [
        { op: SongOp.Set, slot: 0, a: 0, b: 2 },
        { op: SongOp.Cable, slot: 1, a: 0, b: 3 },
        { op: SongOp.Data, slot: 1, a: 1, b: 0, values: new Float32Array(4) },
        { op: SongOp.Mute, slot: 2, a: 0, b: 1 },
        { op: SongOp.Cue, slot: 20, a: 5, b: 0 },
        { op: SongOp.Action, slot: 1, a: 9, b: 0 },
        { op: SongOp.Program, slot: 30, a: 130, b: 0 },
      ],
    });
    const { ev, stopAt } = run(song([a, b], [entry(0), entry(1), entry(0)]), bpm, 8.1);
    expect(marks(ev)).toEqual([
      [1, 0],
      [2, frameOf(4, bpm)],
      [1, frameOf(12, bpm)],
    ]);
    const at = frameOf(4, bpm);
    expect(ev.filter((e) => e.at === at).map((e) => [e.kind, e.slot, e.a, e.b])).toEqual([
      ["set", 0, 0, 2],
      ["cable", 1, 0, 3],
      ["data", 1, 1, 0],
      ["mute", 2, 0, 1],
      ["cue", 20, 5, 0],
      ["action", 1, 9, 0],
      ["program", 30, 130 & 127, 0],
    ]);
    // The song's end (no loop) stops the transport on its last beat's end.
    expect(stopAt).toBe(frameOf(16, bpm));
  });
}

test("repeats, a go-to taken once, a go-to every time, STOP and a looped song", () => {
  // Intro ×2, Verse ×2 (once back to Intro's entry… then on), Chorus, then STOP.
  const p = song([sec(1, 1), sec(1, 2), sec(1, 3)], [entry(0, 2), entry(1, 2, 0, true), entry(2, 1, STOP)]);
  const { ev, stopAt, seq } = run(p, 120, 19);
  // A repeat does not set again: marks only when a section starts.
  expect(marks(ev).map(([m]) => m)).toEqual([1, 2, 1, 2, 3]);
  // Beats: intro 0..8, verse 8..16, intro 16..24, verse 24..32, chorus 32..36, stop at 36.
  expect(marks(ev).map(([, at]) => at)).toEqual([0, 8, 16, 24, 32].map((b) => frameOf(b, 120)));
  expect(stopAt).toBe(frameOf(36, 120));
  expect(seq.running).toBe(false);
  // A looped song goes round.
  const loop = run(song([sec(1, 1), sec(1, 2)], [entry(0), entry(1)], { loop: true }), 120, 9);
  expect(marks(loop.ev).map(([m]) => m)).toEqual([1, 2, 1, 2, 1]);
  expect(loop.stopAt).toBe(-1);
  // A go-to every time loops two entries until a jump leaves.
  const always = run(song([sec(1, 1), sec(1, 2), sec(1, 3)], [entry(0), entry(1, 1, 0), entry(2)]), 120, 9);
  expect(marks(always.ev).map(([m]) => m)).toEqual([1, 2, 1, 2, 1]);
});

test("a jump waits for the bar; START plays from the entry jumped to while stopped", () => {
  const p = song([sec(4, 1), sec(4, 2), sec(4, 3)], [entry(0), entry(1), entry(2)], { quantize: 4 });
  // Half way through bar 2 (beat 5.5 at 120 BPM = 2.75 s): jump to entry 2.
  const jumpBlock = Math.floor((2.75 * RATE) / BLOCK);
  const { ev } = run(p, 120, 5, (i, s) => i === jumpBlock && s.jump(2));
  expect(marks(ev)).toEqual([
    [1, 0],
    [3, frameOf(8, 120)],
  ]);
  const s = new SongSeq(RATE);
  s.setProgram(p);
  s.jump(1);
  const got: number[] = [];
  const sink = { note() {}, off() {}, lock() {}, unlock() {}, mod() {}, set: (_s: number, _f: number, _a: number, v: number) => got.push(v) };
  s.block(0, 120, BLOCK, true, 1, sink);
  expect(got).toEqual([2]);
});

test("LIVE: a section loops; a launch late in a bar waits for the next bar, or the section's end, or none", () => {
  const live = (quantize: number) => song([sec(2, 1), sec(2, 2)], [], { live: true, quantize });
  const at = Math.floor((3.6 * RATE) / BLOCK); // beat 7.2 at 120 BPM: late in bar 2
  const bar = run(live(4), 120, 6, (i, s) => i === at && s.launch(1));
  expect(marks(bar.ev)).toEqual([
    [1, 0],
    [2, frameOf(8, 120)],
  ]);
  const end = run(live(-1), 120, 6, (i, s) => i === Math.floor((1.2 * RATE) / BLOCK) && s.launch(1));
  // Beat 2.4: the section (8 beats) ends at 8.
  expect(marks(end.ev)).toEqual([
    [1, 0],
    [2, frameOf(8, 120)],
  ]);
  const now = run(live(0), 120, 6, (i, s) => i === at && s.launch(1));
  expect(marks(now.ev)).toEqual([
    [1, 0],
    [2, at * BLOCK],
  ]);
  // No launch: the first section plays on (it loops, set once).
  expect(marks(run(live(4), 120, 10).ev)).toEqual([[1, 0]]);
});

test("ramps move from the section's start over their beats; the tempo ramps and holds", () => {
  const ramp = sec(4, 1, { ramps: [{ slot: 4, param: 7, from: 0, to: 1, beats: 8, curve: 0 }], tempo: 100, tempoTo: 140, tempoBeats: 8 });
  const { ev, bpms } = run(song([ramp], [entry(0, 2)], { loop: true }), 100, 10);
  const vals = ev.filter((e) => e.slot === 4);
  expect(vals[0].b).toBe(0);
  // Every value written once, rising, the last exactly the end value (repeats go on from it).
  for (let i = 1; i < vals.length; i++) expect(vals[i].b).toBeGreaterThan(vals[i - 1].b);
  expect(vals[vals.length - 1].b).toBe(1);
  // The middle: half way through its 8 beats (the tempo rises meanwhile, so find by value).
  expect(vals.some((v) => Math.abs(v.b - 0.5) < 0.01)).toBe(true);
  expect(bpms[0]).toBe(100);
  expect(Math.max(...bpms)).toBe(140);
  expect(bpms[bpms.length - 1]).toBe(140);
  // A curved ramp is below the straight one half way.
  const curved = run(song([sec(8, 1, { ramps: [{ slot: 4, param: 7, from: 0, to: 1, beats: 8, curve: 1 }] })], [entry(0)]), 120, 2.1);
  const mid = curved.ev.filter((e) => e.slot === 4 && e.at <= frameOf(4, 120)).pop()!;
  expect(mid.b).toBeLessThan(0.3);
});

test("the same song gives the same frames; a section applied while stopped is heard at once", () => {
  const p = song([sec(1, 1), sec(3, 2)], [entry(0, 3), entry(1)], { loop: true });
  expect(run(p, 133, 6).ev).toEqual(run(p, 133, 6).ev);
  const s = new SongSeq(RATE);
  s.setProgram(p);
  s.apply(1);
  const got: [number, number][] = [];
  const sink = { note() {}, off() {}, lock() {}, unlock() {}, mod() {}, set: (_s: number, f: number, _a: number, v: number) => got.push([v, f]) };
  s.block(10, 120, BLOCK, false, 0, sink);
  expect(got).toEqual([[2, 0]]);
  s.block(10, 120, BLOCK, false, 0, sink);
  expect(got.length).toBe(1);
});

test("a tempo ramp with no start tempo ramps from the tempo the section starts at", () => {
  const { bpms } = run(song([sec(4, 1, { tempo: 0, tempoTo: 140, tempoBeats: 8 })], [entry(0, 2)]), 100, 6);
  // Rises from 100 (the transport's) to 140, never below 100.
  expect(bpms.length).toBeGreaterThan(2);
  expect(Math.min(...bpms)).toBeGreaterThanOrEqual(100);
  expect(bpms[0]).toBeLessThan(105);
  expect(bpms[bpms.length - 1]).toBe(140);
});

test("DK14.9 editing the song while it plays: a removed playing section ends its pass, then the song goes on", () => {
  const three = song([sec(1, 1), sec(1, 2), sec(1, 3)], [entry(0), entry(1), entry(2)]);
  // In B (beat 5 at 120 BPM: block 46), B is removed: A and C are left, C is next.
  const at = Math.floor(frameOf(5, 120) / BLOCK);
  const a = run(three, 120, 7.5, (i, s) => {
    if (i === at) s.setProgram(song([sec(1, 1), sec(1, 3)], [entry(0), entry(1)]), { section: -1, entry: -1, next: 1 });
  });
  // C starts where B would have ended (beat 8), and the song ends after it (beat 12).
  expect(marks(a.ev)).toEqual([
    [1, 0],
    [2, frameOf(4, 120)],
    [3, frameOf(8, 120)],
  ]);
  expect(a.stopAt).toBe(frameOf(12, 120));
  // In C (beat 9), A is removed: C is now section 1, entry 1, and plays on to its end.
  const c = run(three, 120, 7.5, (i, s) => {
    if (i === Math.floor(frameOf(9, 120) / BLOCK)) s.setProgram(song([sec(1, 2), sec(1, 3)], [entry(0), entry(1)]), { section: 1, entry: 1, next: 2 });
  });
  expect(c.stopAt).toBe(frameOf(12, 120));
  // LIVE: the looping section removed, the first section left plays at the pass's end.
  const live = run(song([sec(1, 1), sec(1, 2)], [], { live: true, start: 1 }), 120, 5, (i, s) => {
    if (i === Math.floor(frameOf(2, 120) / BLOCK)) s.setProgram(song([sec(1, 1)], [], { live: true, start: 0 }), { section: -1, entry: -1, next: 0 });
  });
  expect(marks(live.ev)).toEqual([
    [2, 0],
    [1, frameOf(4, 120)],
  ]);
});
