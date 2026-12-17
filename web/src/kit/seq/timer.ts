// DK13.1 (D-197): a step-order clock in the desk host. It plays another engine's own step
// sequencer in other orders: it holds the target's RUN off and, on each of its steps, sends
// the target's ADVANCE action as many times as reach the step it wants, then TRIGGER, all
// on that step's frame. It reads where the target is from the target's step light at each
// block, so nothing needs aligning. Patterns, length, rate, swing, per-step microtiming and
// plays; notes in pick steps. Seeded. Instrument-neutral: the program names the actions,
// the run switch, the light and the step count. No allocation after `new`.

import { hash01, Rng, type Dest } from "./model";
import { Block, type SeqSink } from "./notes";

export const enum TimerPattern {
  Normal,
  Reverse,
  Bounce,
  OddEven,
  Shuffle,
  Random,
  Custom,
}
export const TIMER_PATTERN_NAMES = ["NORMAL", "REVERSE", "BOUNCE", "ODD/EVEN", "SHUFFLE", "RANDOM", "CUSTOM"] as const;

/** Steps per sixteenth: the clock factors. */
export const TIMER_RATES = [1, 2, 3, 4, 1 / 2, 1 / 3, 1 / 4] as const;
export const TIMER_RATE_NAMES = ["×1", "×2", "×3", "×4", "÷2", "÷3", "÷4"] as const;

/** Steps the pattern picks from (LENGTH 1..8), CUSTOM's most, microtiming's units a step
 * and its most either way (±1/3 step), the most plays a step. */
export const TIMER_STEPS = 8;
export const TIMER_CUSTOM_MAX = 16;
export const MICRO_UNITS = 180;
export const MICRO_MAX = 60;
export const PLAYS_MAX = 8;

/** The pitch class of each step's note (C D E F G A B♭ B = steps 1–8); −1 for the others. */
const STEP_OF_CLASS = [0, -1, 1, -1, 2, 3, -1, 4, -1, 5, 6, 7] as const;

/** The step a note picks (0..7), or −1 (it moves to the pattern's next step). */
export function stepOfNote(note: number): number {
  return STEP_OF_CLASS[((note % 12) + 12) % 12];
}

export interface TimerProgram {
  /** The engine it drives; −1 none. */
  slot: number;
  /** The target's step count, and its ADVANCE and TRIGGER actions (parameter indices). */
  steps: number;
  advance: number;
  trigger: number;
  /** The target's run switch, held off while it plays (slot −1: none). */
  hold: Dest;
  /** The target's indicator that tells its step (0-based). */
  light: number;
  /** RUN: plays (with the desk's transport, or by itself on its own clock). */
  on: boolean;
  /** Its own clock at `bpm`, not the desk's. */
  own: boolean;
  bpm: number;
  /** Index into TIMER_RATES. */
  rate: number;
  pattern: TimerPattern;
  /** 1..8. */
  length: number;
  swing: boolean;
  /** Each step's microtiming (−60..60, in 1/180 of a step), applied when `micro`. */
  micro: boolean;
  microSteps: number[];
  /** Each step's plays (1..8), applied when `multi`. */
  multi: boolean;
  plays: number[];
  /** CUSTOM: the steps in order (0..7), up to 16. */
  custom: number[];
  seed: number;
  /** Bumped each time SHUFFLE is picked: a new order. */
  shuffle: number;
}

export function timerProgram(): TimerProgram {
  return {
    slot: -1,
    steps: 8,
    advance: -1,
    trigger: -1,
    hold: { slot: -1, param: -1, min: 0, max: 1 },
    light: 0,
    on: true,
    own: false,
    bpm: 120,
    rate: 0,
    pattern: TimerPattern.Normal,
    length: 8,
    swing: false,
    micro: false,
    microSteps: Array(TIMER_STEPS).fill(0),
    multi: false,
    plays: Array(TIMER_STEPS).fill(1),
    custom: [],
    seed: 1,
    shuffle: 0,
  };
}

const EPS = 1e-9;
const PENDING = 8;
const IN_CAP = 64;

export class TimerSeq {
  prog: TimerProgram = timerProgram();
  private readonly blk = new Block();
  private readonly rng = new Rng(1);
  /** The pattern's order (SHUFFLE, ODD/EVEN) and its length. */
  private readonly order = new Int8Array(TIMER_CUSTOM_MAX);
  private orderKey = "";
  private playing = false;
  private starts = -1;
  private lastHi = -Infinity;
  /** Own clock: its beat. */
  private ownBeat = 0;
  /** The next clock step's beat, and its number since the start (swing's parity). */
  private nextT = 0;
  private tickN = 0;
  /** The pattern's place, the step it is on and the plays done of it. */
  private pos = 0;
  private cur = -1;
  private rep = 0;
  private resetNow = false;
  /** Steps decided, waiting for their beat (swing and micro move them): beat, step. */
  private readonly pendT = new Float64Array(PENDING);
  private readonly pendS = new Int8Array(PENDING);
  private pendN = 0;
  /** The beat of the last step sent (a step never goes before the one before it). */
  private lastT = -Infinity;
  /** Where the target is, as far as this block knows. */
  private at = -1;
  /** The RUN switch held (its slot and param), or slot −1, and the Dest its release is
   * sent with (made here, not on the block path). */
  private heldSlot = -1;
  private heldParam = -1;
  private readonly held: Dest = { slot: -1, param: -1, min: 0, max: 1 };
  /** Notes in, waiting for their beat: note, beat (NaN: now). */
  private readonly inNote = new Int16Array(IN_CAP);
  private readonly inT = new Float64Array(IN_CAP);
  private inN = 0;
  /** A step a note picked for the next clock step (−1 none). */
  private pick = -1;
  /** For the face: the target's step last played (−1 none), steps played so far. */
  step = -1;
  played = 0;

  constructor(
    private readonly rate: number,
    private readonly owner = 0,
  ) {}

  get running(): boolean {
    return this.playing;
  }

  setProgram(p: TimerProgram, sink?: SeqSink): void {
    const was = this.prog;
    this.prog = p;
    this.makeOrder();
    if (sink && this.heldSlot >= 0 && (p.hold.slot !== this.heldSlot || p.hold.param !== this.heldParam || p.slot !== was.slot)) {
      // Another target: the old one gets its RUN back; the new one is held at the next block.
      this.release(sink, 0);
    }
    if (p.slot !== was.slot) this.at = -1;
    // Notes waiting with a desk beat: on its own clock that beat means nothing, take them now.
    if (p.own && !was.own) this.inT.fill(NaN, 0, this.inN);
  }

  /** RESET: the pattern's first step on the next clock step. */
  reset(): void {
    this.resetNow = true;
  }

  /** A note in (velocity 0 is ignored) at the desk's beat `t` (NaN: the next block's start).
   * On its own clock the desk's beats mean nothing here: the note is taken at once. */
  input(note: number, vel: number, t = NaN): void {
    if (vel <= 0 || this.inN >= IN_CAP) return;
    this.inNote[this.inN] = note;
    this.inT[this.inN] = this.prog.own ? NaN : t;
    this.inN++;
  }

  /** Stops: the target gets its RUN back. */
  silence(sink: SeqSink, frame = 0): void {
    this.release(sink, frame);
    this.pendN = 0;
  }

  private release(sink: SeqSink, frame: number): void {
    if (this.heldSlot < 0) return;
    this.held.slot = this.heldSlot;
    this.held.param = this.heldParam;
    sink.unlock(this.owner, this.held, frame);
    this.heldSlot = -1;
    this.heldParam = -1;
  }

  private holdTarget(sink: SeqSink, frame: number): void {
    const h = this.prog.hold;
    if (h.slot < 0 || this.heldSlot >= 0) return;
    sink.lock(this.owner, h, frame, 0);
    this.heldSlot = h.slot;
    this.heldParam = h.param;
  }

  /** The length the pattern loops over. */
  private len(): number {
    const p = this.prog;
    if (p.pattern === TimerPattern.Custom) return p.custom.length > 0 ? Math.min(p.custom.length, TIMER_CUSTOM_MAX) : Math.max(1, Math.min(TIMER_STEPS, p.length));
    return Math.max(1, Math.min(TIMER_STEPS, Math.round(p.length)));
  }

  /** SHUFFLE's and ODD/EVEN's orders (made when the program comes, not while playing). */
  private makeOrder(): void {
    const p = this.prog;
    const n = this.len();
    const key = `${p.pattern}/${n}/${p.seed}/${p.shuffle}`;
    if (key === this.orderKey) return;
    this.orderKey = key;
    if (p.pattern === TimerPattern.OddEven) {
      let k = 0;
      for (let i = 0; i < n; i += 2) this.order[k++] = i;
      for (let i = 1; i < n; i += 2) this.order[k++] = i;
    } else {
      for (let i = 0; i < n; i++) this.order[i] = i;
      if (p.pattern === TimerPattern.Shuffle) {
        this.rng.seed((p.seed * 977 + p.shuffle * 131 + n) >>> 0);
        for (let i = n - 1; i > 0; i--) {
          const j = Math.floor(this.rng.next() * (i + 1));
          const t = this.order[i];
          this.order[i] = this.order[j];
          this.order[j] = t;
        }
      }
    }
  }

  /** The pattern's step at place `k`. */
  private patternStep(k: number): number {
    const p = this.prog;
    const n = this.len();
    switch (p.pattern) {
      case TimerPattern.Reverse:
        return n - 1 - (k % n);
      case TimerPattern.Bounce: {
        if (n < 2) return 0;
        const period = 2 * n - 2;
        const i = k % period;
        return i < n ? i : period - i;
      }
      case TimerPattern.OddEven:
      case TimerPattern.Shuffle:
        return this.order[k % n];
      case TimerPattern.Random:
        return Math.floor(hash01(p.seed * 7919 + 3, k) * n) % n;
      case TimerPattern.Custom:
        return p.custom.length > 0 ? p.custom[k % n] % TIMER_STEPS : k % n;
      default:
        return k % n;
    }
  }

  private stepBeats(): number {
    return 0.25 / (TIMER_RATES[this.prog.rate] ?? 1);
  }

  /** The next step of the pattern (counting plays). */
  private nextStep(): number {
    const p = this.prog;
    if (this.resetNow) {
      this.resetNow = false;
      this.pos = 0;
      this.rep = 0;
    }
    if (this.rep === 0) this.cur = this.patternStep(this.pos);
    const plays = p.multi ? Math.max(1, Math.min(PLAYS_MAX, Math.round(p.plays[this.cur] ?? 1))) : 1;
    const s = this.cur;
    if (++this.rep >= plays) {
      this.rep = 0;
      this.pos++;
    }
    return s;
  }

  /** Sends the target to step `s` and plays it, on `frame`. */
  private play(sink: SeqSink, frame: number, s: number): void {
    const p = this.prog;
    if (p.slot < 0 || p.advance < 0 || p.trigger < 0 || !sink.action) return;
    const steps = Math.max(1, p.steps);
    const want = s % steps;
    if (this.at < 0) this.at = 0;
    const k = (((want - this.at) % steps) + steps) % steps;
    for (let i = 0; i < k; i++) sink.action(p.slot, frame, p.advance);
    sink.action(p.slot, frame, p.trigger);
    this.at = want;
    this.step = want;
    this.played++;
  }

  /** Where the target is now (its light, as the last block left it). */
  private look(sink: SeqSink): void {
    const p = this.prog;
    if (p.slot < 0 || !sink.indicator) return;
    const v = sink.indicator(p.slot, p.light);
    if (Number.isFinite(v)) this.at = Math.round(v);
  }

  block(b0: number, bpm: number, frames: number, running: boolean, starts: number, sink: SeqSink): void {
    const p = this.prog;
    const b = this.blk;
    if (p.own) {
      b.set(this.ownBeat, p.bpm, this.rate, frames);
      this.ownBeat += (frames * p.bpm) / (60 * this.rate);
    } else b.set(b0, bpm, this.rate, frames);
    this.look(sink);
    const go = p.on && p.slot >= 0 && (p.own || running);
    if (!go) {
      if (this.playing) this.silence(sink);
      this.playing = false;
      if (p.own) this.ownBeat = 0;
      this.takeStopped(sink);
      return;
    }
    if (!this.playing || (!p.own && starts !== this.starts)) {
      const restart = p.own ? !this.playing : starts !== this.starts || this.starts < 0;
      this.starts = starts;
      if (restart) {
        this.pos = 0;
        this.rep = 0;
        this.tickN = 0;
        this.nextT = 0;
        if (p.own) {
          // Own clock: this block starts at beat 0.
          b.set(0, p.bpm, this.rate, frames);
          this.ownBeat = (frames * p.bpm) / (60 * this.rate);
        }
      } else {
        // Back on mid-song: the pattern starts again at the next clock step.
        const sb = this.stepBeats();
        this.nextT = Math.ceil((b.lo + EPS) / sb) * sb;
        this.tickN = Math.round(this.nextT / sb);
        this.pos = 0;
        this.rep = 0;
      }
      this.pendN = 0;
      this.lastT = -Infinity;
      this.lastHi = b.lo;
      this.playing = true;
      this.holdTarget(sink, 0);
    }
    this.holdTarget(sink, 0);
    if (b.hi < this.lastHi - 1) {
      // The clock jumped back (a new song position): steps from here.
      const sb = this.stepBeats();
      this.nextT = Math.ceil((b.lo + EPS) / sb) * sb;
      this.tickN = Math.round(this.nextT / sb);
      this.pendN = 0;
      this.lastT = -Infinity;
    }
    const sb = this.stepBeats();
    // Steps are decided a third of a step early when MICRO may move one earlier.
    const ahead = p.micro ? sb / 3 : 0;
    const lo = Math.max(b.lo, this.lastHi);
    if (this.nextT < lo + EPS && this.nextT - ahead <= this.lastHi - EPS) {
      // A step in the past (joined part way): from the next one on the grid.
      this.nextT = Math.ceil((lo + EPS) / sb) * sb;
      this.tickN = Math.round(this.nextT / sb);
    }
    for (let guard = 0; guard < 256 && this.nextT - ahead <= b.hi + EPS; guard++) {
      this.takeRunning(this.nextT - ahead);
      let s: number;
      if (this.pick >= 0) {
        s = this.pick;
        this.pick = -1;
      } else s = this.nextStep();
      let t = this.nextT;
      if (p.swing && this.tickN % 2 === 1) t += sb / 3;
      if (p.micro) t += (Math.max(-MICRO_MAX, Math.min(MICRO_MAX, p.microSteps[s] ?? 0)) / MICRO_UNITS) * sb;
      if (t < this.lastT) t = this.lastT;
      if (t < b.lo + EPS) t = b.lo + EPS;
      this.lastT = t;
      // At most two steps wait (decided a third of a step early, sent up to two thirds
      // late), so the list never fills at any rate; a step past it would be dropped.
      if (this.pendN < PENDING) {
        this.pendT[this.pendN] = t;
        this.pendS[this.pendN] = s;
        this.pendN++;
      }
      this.nextT += sb;
      this.tickN++;
    }
    this.takeRunning(b.hi);
    // The steps due this block, in order.
    let k = 0;
    while (k < this.pendN && this.pendT[k] <= b.hi + EPS) {
      this.play(sink, b.frame(this.pendT[k]), this.pendS[k]);
      k++;
    }
    if (k > 0) {
      for (let i = k; i < this.pendN; i++) {
        this.pendT[i - k] = this.pendT[i];
        this.pendS[i - k] = this.pendS[i];
      }
      this.pendN -= k;
    }
    this.lastHi = b.hi;
  }

  /** Running: notes up to beat `until` pick the next clock step's step. */
  private takeRunning(until: number): void {
    let w = 0;
    for (let i = 0; i < this.inN; i++) {
      const t = this.inT[i];
      if (Number.isNaN(t) || t <= until + EPS) {
        const s = stepOfNote(this.inNote[i]);
        if (s >= 0) this.pick = s;
      } else {
        this.inNote[w] = this.inNote[i];
        this.inT[w] = t;
        w++;
      }
    }
    this.inN = w;
  }

  /** Stopped: each note plays at once (a step note its step, another the pattern's next). */
  private takeStopped(sink: SeqSink): void {
    for (let i = 0; i < this.inN; i++) {
      const s = stepOfNote(this.inNote[i]);
      this.play(sink, 0, s >= 0 ? s : this.nextStep());
    }
    this.inN = 0;
  }
}
