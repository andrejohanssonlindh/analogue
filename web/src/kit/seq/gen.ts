// DK11.1 (D-183): a generator, an algorithmic sequencer in the desk host.
// Seven modes make notes for one target from a scale: DRIFT (a looping melody that
// mutates), WALK (a random walk), EUCLID (two Euclidean rhythms), CELLS (a cellular
// automaton), ECHO (the notes played in, repeated and transposed), CHAIN (a Markov chain
// learnt from the notes played in) and ARP (the held notes as an arpeggio). MOD sends each
// step's value as an offset on any control. Seeded: the same seed, controls and input give
// the same notes. No allocation after `new`.

import { hash01, Rng, type Dest } from "./model";
import { Block, NoteOffs, type SeqSink } from "./notes";

export const enum GenMode {
  Drift,
  Walk,
  Euclid,
  Cells,
  Echo,
  Chain,
  Arp,
}
export const GEN_MODE_NAMES = ["DRIFT", "WALK", "EUCLID", "CELLS", "ECHO", "CHAIN", "ARP"] as const;

/** A step's length, in sixteenths. */
export const GEN_RATES = [0.25, 1 / 3, 0.5, 2 / 3, 1, 4 / 3, 2, 3, 4, 8] as const;
export const GEN_RATE_NAMES = ["1/64", "1/32T", "1/32", "1/16T", "1/16", "1/8T", "1/8", "1/8.", "1/4", "1/2"] as const;

/** Scales as semitones above the root. */
export const SCALES: readonly (readonly number[])[] = [
  [0, 2, 4, 5, 7, 9, 11],
  [0, 2, 3, 5, 7, 8, 10],
  [0, 2, 3, 5, 7, 9, 10],
  [0, 1, 3, 5, 7, 8, 10],
  [0, 2, 4, 6, 7, 9, 11],
  [0, 2, 4, 5, 7, 9, 10],
  [0, 2, 3, 5, 7, 8, 11],
  [0, 2, 4, 7, 9],
  [0, 3, 5, 7, 10],
  [0, 3, 5, 6, 7, 10],
  [0, 2, 4, 6, 8, 10],
  [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
];
export const SCALE_NAMES = ["Major", "Minor", "Dorian", "Phrygian", "Lydian", "Mixolydian", "Harmonic minor", "Major pentatonic", "Minor pentatonic", "Blues", "Whole tone", "Chromatic"] as const;

export const enum ArpOrder {
  Up,
  Down,
  UpDown,
  Random,
  Converge,
  Played,
}
export const ARP_ORDER_NAMES = ["Up", "Down", "Up-down", "Random", "Converge", "As played"] as const;

export const enum ModSource {
  Pitch,
  Velocity,
  Random,
}
export const MOD_SOURCE_NAMES = ["Pitch", "Velocity", "Random"] as const;

export const GEN_MAX_LENGTH = 32;

export interface GenProgram {
  mode: GenMode;
  /** The engine it plays; −1 none. */
  slot: number;
  /** Index into GEN_RATES. */
  rate: number;
  /** The loop, in steps (1–32). */
  length: number;
  /** The chance a step plays (0–1). */
  density: number;
  /** The chance a step changes each time it plays (0–1). */
  change: number;
  scale: number;
  /** 0–11 (C..B). */
  root: number;
  /** The lowest octave (the root's): MIDI note 12·(octave + 1) + root. */
  octave: number;
  /** Octaves the notes span (1–4). */
  range: number;
  vel: number;
  /** Velocity spread (0–1: up to ±63). */
  velSpread: number;
  /** Gate, in steps (0.05–4). */
  gate: number;
  seed: number;
  /** Nothing changes (no mutation, nothing learnt; ARP keeps the notes). */
  hold: boolean;
  /** The last note in sets the root (DRIFT, WALK, EUCLID, CELLS). */
  follow: boolean;
  /** Notes in also play the target at once. */
  thru: boolean;
  /** WALK: the largest move, in scale degrees (1–7). */
  spread: number;
  /** EUCLID: rhythm A (root and fifth), rhythm B (melody). */
  hitsA: number;
  rotA: number;
  hitsB: number;
  rotB: number;
  /** CELLS: the rule (0–255); start from one cell (else a seeded row). */
  rule: number;
  oneCell: boolean;
  /** ECHO: steps between repeats, how many, degrees each repeat moves, every other
   * repeat mirrored about the root. */
  delay: number;
  repeats: number;
  interval: number;
  invert: boolean;
  /** ARP: the order, octaves (1–4), the chance of a ratchet (two hits a step). */
  order: number;
  octaves: number;
  ratchet: number;
  /** MOD: an offset on `mod` each step, of `modDepth` (−1..1) times the control's range. */
  mod: Dest;
  modSource: ModSource;
  modDepth: number;
}

export function genProgram(): GenProgram {
  return {
    mode: GenMode.Drift,
    slot: -1,
    rate: 4,
    length: 16,
    density: 0.75,
    change: 0.1,
    scale: 1,
    root: 0,
    octave: 3,
    range: 2,
    vel: 100,
    velSpread: 0.2,
    gate: 0.5,
    seed: 1,
    hold: false,
    follow: false,
    thru: true,
    spread: 2,
    hitsA: 4,
    rotA: 0,
    hitsB: 5,
    rotB: 2,
    rule: 90,
    oneCell: true,
    delay: 3,
    repeats: 3,
    interval: 2,
    invert: false,
    order: ArpOrder.Up,
    octaves: 1,
    ratchet: 0,
    mod: { slot: -1, param: -1, min: 0, max: 1 },
    modSource: ModSource.Pitch,
    modDepth: 0.5,
  };
}

const EPS = 1e-9;
const IN_CAP = 128;
const ECHO_CAP = 256;
/** CHAIN learns intervals of −24..+24 semitones and gaps of 1..16 steps. */
const IV = 49;
const IV0 = 24;
const GAPS = 16;
const HELD = 16;

/** The note `deg` scale degrees above the root in octave `octave`. */
export function degreeNote(p: GenProgram, root: number, deg: number): number {
  const sc = SCALES[p.scale] ?? SCALES[0];
  const n = sc.length;
  const o = Math.floor(deg / n);
  const d = deg - o * n;
  return Math.max(0, Math.min(127, 12 * (p.octave + 1) + root + 12 * o + sc[d]));
}

/** The nearest scale degree of `note` (above or at the root's octave). */
export function noteDegree(p: GenProgram, root: number, note: number): number {
  const sc = SCALES[p.scale] ?? SCALES[0];
  const rel = note - (12 * (p.octave + 1) + root);
  const o = Math.floor(rel / 12);
  const pc = rel - 12 * o;
  let best = 0;
  for (let i = 0; i < sc.length; i++) if (Math.abs(sc[i] - pc) < Math.abs(sc[best] - pc)) best = i;
  // The octave's top root is nearer for the pitch classes above the last degree.
  if (12 - pc < Math.abs(sc[best] - pc)) return (o + 1) * sc.length;
  return o * sc.length + best;
}

export class GenSeq {
  prog: GenProgram = genProgram();
  private readonly blk = new Block();
  private readonly offs = new NoteOffs(64);
  private readonly rng = new Rng(1);
  /** Running state. */
  private wasRunning = false;
  private starts = -1;
  private lastHi = 0;
  /** The next step's beat, and its number since PLAY. */
  private nextT = 0;
  private stepN = 0;
  /** Each loop step's generation (bumped when it mutates). */
  private readonly gen = new Int32Array(GEN_MAX_LENGTH);
  /** The root now (FOLLOW moves it). */
  private root = 0;
  /** WALK: where it is (a degree). */
  private walkAt = 0;
  /** CELLS: the row and the next. */
  private row = new Uint8Array(GEN_MAX_LENGTH);
  private next = new Uint8Array(GEN_MAX_LENGTH);
  /** Notes in, waiting for the next block: note, velocity (0 an off), beat (NaN: now). */
  private readonly inNote = new Int16Array(IN_CAP);
  private readonly inVel = new Int16Array(IN_CAP);
  private readonly inT = new Float64Array(IN_CAP);
  private inN = 0;
  /** The next note in to take (takeInput may stop part way, at a step). */
  private inK = 0;
  /** ECHO's repeats to come. */
  private readonly echoT = new Float64Array(ECHO_CAP);
  private readonly echoNote = new Int16Array(ECHO_CAP);
  private readonly echoVel = new Int16Array(ECHO_CAP);
  private echoN = 0;
  /** CHAIN: counts of interval → interval and gap → gap; its last interval, gap and note. */
  private readonly ivCount = new Uint16Array(IV * IV);
  private readonly gapCount = new Uint16Array(GAPS * GAPS);
  private readonly ivSeen = new Uint16Array(IV);
  private learnLastNote = -1;
  private learnLastT = NaN;
  private learnLastIv = -1;
  private learnLastGap = -1;
  private learnt = 0;
  private chainNote = -1;
  private chainIv = -1;
  private chainGap = 0;
  private chainWait = 0;
  private firstNote = -1;
  /** ARP: the held notes in the order played, and the sorted copy. */
  private readonly held = new Int16Array(HELD);
  private heldN = 0;
  private readonly latched = new Int16Array(HELD);
  private latchedN = 0;
  private readonly sorted = new Int16Array(HELD * 4);
  private arpI = 0;
  /** MOD's offset now. */
  private modNow = 0;
  /** For the face: the step playing and the last notes played (−1 a rest). */
  step = -1;
  readonly recent = new Int16Array(GEN_MAX_LENGTH).fill(-1);
  notesPlayed = 0;

  constructor(private readonly rate: number) {}

  get running(): boolean {
    return this.wasRunning;
  }
  /** Intervals CHAIN has learnt. */
  get learntCount(): number {
    return this.learnt;
  }
  /** Notes held (ARP). */
  get heldCount(): number {
    return this.prog.hold ? this.latchedN : this.heldN;
  }

  setProgram(p: GenProgram, sink?: SeqSink): void {
    const was = this.prog;
    this.prog = p;
    if (!sink) return;
    // Another target: what sounds there ends.
    if (was.slot !== p.slot) this.offs.all(sink, 0);
    if (was.mode !== p.mode) this.resetMode();
    if (!p.follow) this.root = p.root;
    if (p.hold && !was.hold) this.latch();
  }

  /** CHAIN forgets what it learnt. */
  forget(): void {
    this.ivCount.fill(0);
    this.gapCount.fill(0);
    this.ivSeen.fill(0);
    this.learnt = 0;
    this.learnLastNote = -1;
    this.learnLastIv = -1;
    this.learnLastGap = -1;
    this.chainNote = -1;
    this.firstNote = -1;
  }

  /** A note in (velocity 0: let go) at beat `t` (NaN: the next block's start). */
  input(note: number, vel: number, t = NaN): void {
    if (this.inN >= IN_CAP) return;
    this.inNote[this.inN] = note;
    this.inVel[this.inN] = vel;
    this.inT[this.inN] = t;
    this.inN++;
  }

  silence(sink: SeqSink, frame = 0): void {
    this.offs.all(sink, frame);
    this.echoN = 0;
    this.modNow = 0;
  }

  private resetMode(): void {
    this.gen.fill(0);
    this.walkAt = 0;
    this.echoN = 0;
    this.arpI = 0;
    this.chainNote = -1;
    this.chainWait = 0;
    this.startCells();
  }

  private restart(): void {
    this.rng.seed(this.prog.seed);
    this.stepN = 0;
    this.nextT = 0;
    this.root = this.prog.root;
    this.recent.fill(-1);
    this.resetMode();
  }

  private startCells(): void {
    const p = this.prog;
    const n = Math.max(1, Math.min(GEN_MAX_LENGTH, p.length));
    this.row.fill(0);
    if (p.oneCell) this.row[n >> 1] = 1;
    else for (let i = 0; i < n; i++) this.row[i] = hash01(p.seed, 7000 + i) < 0.5 ? 1 : 0;
  }

  private stepBeats(): number {
    return (GEN_RATES[this.prog.rate] ?? 1) * 0.25;
  }

  block(b0: number, bpm: number, frames: number, running: boolean, starts: number, sink: SeqSink): void {
    const p = this.prog;
    const b = this.blk;
    b.set(b0, bpm, this.rate, frames);
    if (!running) {
      if (this.wasRunning) this.silence(sink);
      this.wasRunning = false;
      this.step = -1;
      this.takeInput(sink, b, false);
      return;
    }
    if (starts !== this.starts || !this.wasRunning) {
      const restart = starts !== this.starts;
      this.starts = starts;
      if (restart) this.restart();
      else {
        const sb = this.stepBeats();
        this.nextT = Math.ceil((b.lo + EPS) / sb) * sb;
      }
      this.lastHi = b.lo;
      this.wasRunning = true;
    }
    if (b.hi < this.lastHi - 1) {
      // The clock jumped back (a new song position): steps from here, pending echoes dropped.
      this.nextT = Math.ceil((b.lo + EPS) / this.stepBeats()) * this.stepBeats();
      this.echoN = 0;
    }
    // Steps due in (lo, hi], each after the notes in that came before it.
    const lo = Math.max(b.lo, this.lastHi);
    if (this.nextT <= lo + EPS) this.nextT = Math.max(this.nextT, lo + EPS);
    for (let guard = 0; guard < 256 && this.nextT <= b.hi + EPS; guard++) {
      this.takeInput(sink, b, true, this.nextT);
      this.playStep(this.nextT, sink, b);
      this.nextT += this.stepBeats();
      this.stepN++;
    }
    this.takeInput(sink, b, true);
    this.echoes(sink, b);
    this.offs.due(sink, b);
    if (p.mod.slot >= 0 && this.modNow !== 0) sink.mod(p.mod, this.modNow);
    this.lastHi = b.hi;
  }

  // ---- Input. ----

  /** The notes in up to beat `until` (all by default), in the order they came; a step takes
   * only those before it (DK11.8). A note from the page has no beat: it is taken at once. */
  private takeInput(sink: SeqSink, b: Block, running: boolean, until = Infinity): void {
    const p = this.prog;
    for (; this.inK < this.inN; this.inK++) {
      const k = this.inK;
      const note = this.inNote[k];
      const vel = this.inVel[k];
      const t = Number.isNaN(this.inT[k]) ? b.b0 : this.inT[k];
      if (t > until + EPS) return;
      if (vel > 0) {
        if (p.thru && p.slot >= 0) this.offs.on(sink, b, p.slot, note, vel, t, Infinity);
        if (p.follow) this.root = (((note - 12 * (p.octave + 1)) % 12) + 12) % 12;
        this.hold(note);
        if (!p.hold) this.learn(note, t);
        if (running && p.mode === GenMode.Echo) this.echo(note, vel, t);
      } else {
        if (p.thru && p.slot >= 0) this.offs.endNow(sink, b, p.slot, note, t);
        this.release(note);
      }
    }
    this.inN = 0;
    this.inK = 0;
  }

  private hold(note: number): void {
    for (let i = 0; i < this.heldN; i++) if (this.held[i] === note) return;
    if (this.heldN >= HELD) return;
    // A new chord (every key was up) starts its arpeggio from the start (DK11.7).
    if (this.heldN === 0) this.arpI = 0;
    this.held[this.heldN++] = note;
    if (this.prog.hold) {
      // Latched: a new chord replaces the old once every key was up.
      if (this.heldN === 1) this.latchedN = 0;
      if (this.latchedN < HELD) this.latched[this.latchedN++] = note;
    }
  }

  private release(note: number): void {
    for (let i = 0; i < this.heldN; i++)
      if (this.held[i] === note) {
        for (let j = i; j < this.heldN - 1; j++) this.held[j] = this.held[j + 1];
        this.heldN--;
        return;
      }
  }

  private latch(): void {
    this.latchedN = this.heldN;
    for (let i = 0; i < this.heldN; i++) this.latched[i] = this.held[i];
  }

  /** CHAIN learns the interval and the gap from the last note in. */
  private learn(note: number, t: number): void {
    if (this.firstNote < 0) this.firstNote = note;
    if (this.learnLastNote >= 0) {
      const iv = Math.max(-IV0, Math.min(IV0, note - this.learnLastNote)) + IV0;
      const sb = this.stepBeats();
      const gap = Math.max(1, Math.min(GAPS, Math.round((t - this.learnLastT) / sb))) - 1;
      if (this.learnLastIv >= 0) this.ivCount[this.learnLastIv * IV + iv] = Math.min(65535, this.ivCount[this.learnLastIv * IV + iv] + 1);
      if (this.learnLastGap >= 0) this.gapCount[this.learnLastGap * GAPS + gap] = Math.min(65535, this.gapCount[this.learnLastGap * GAPS + gap] + 1);
      if (this.ivSeen[iv] === 0) this.learnt++;
      this.ivSeen[iv] = Math.min(65535, this.ivSeen[iv] + 1);
      this.learnLastIv = iv;
      this.learnLastGap = gap;
    }
    this.learnLastNote = note;
    this.learnLastT = t;
  }

  // ---- Steps. ----

  private velocity(h: number): number {
    const p = this.prog;
    return Math.max(1, Math.min(127, Math.round(p.vel + (h * 2 - 1) * p.velSpread * 63)));
  }

  /** The loop step `i`'s random number `k` (0..1), in its generation. */
  private h(i: number, k: number): number {
    return hash01(this.prog.seed * 131 + k, i * 1000003 + this.gen[i]);
  }

  /** Mutate loop step `i` with CHANGE's chance (not on HOLD). */
  private mutate(i: number): void {
    const p = this.prog;
    if (!p.hold && p.change > 0 && this.rng.next() < p.change) this.gen[i]++;
  }

  private span(): number {
    const p = this.prog;
    return (SCALES[p.scale] ?? SCALES[0]).length * Math.max(1, p.range);
  }

  private playStep(t: number, sink: SeqSink, b: Block): void {
    const p = this.prog;
    const len = Math.max(1, Math.min(GEN_MAX_LENGTH, p.length));
    const i = this.stepN % len;
    this.step = i;
    let note = -1;
    let vel = p.vel;
    let note2 = -1;
    let ratchet = false;
    switch (p.mode) {
      case GenMode.Drift: {
        if (this.h(i, 1) < p.density) {
          note = degreeNote(p, this.root, Math.floor(this.h(i, 0) * (this.span() + 1)));
          vel = this.velocity(this.h(i, 2));
        }
        this.mutate(i);
        break;
      }
      case GenMode.Walk: {
        // Each loop step's move; it reflects at the range's ends.
        const s = Math.max(1, p.spread);
        let move = Math.floor(this.h(i, 0) * (2 * s + 1)) - s;
        const top = this.span();
        if (this.walkAt + move < 0 || this.walkAt + move > top) move = -move;
        this.walkAt = Math.max(0, Math.min(top, this.walkAt + move));
        if (this.h(i, 1) < p.density) {
          note = degreeNote(p, this.root, this.walkAt);
          vel = this.velocity(this.h(i, 2));
        }
        this.mutate(i);
        break;
      }
      case GenMode.Euclid: {
        const a = euclidHit(p.hitsA, len, p.rotA, i);
        const bh = euclidHit(p.hitsB, len, p.rotB, i);
        if (a && this.h(i, 3) < p.density) {
          // Root and fifth, in turn by the hit's count.
          let n = 0;
          for (let j = 0; j < i; j++) if (euclidHit(p.hitsA, len, p.rotA, j)) n++;
          note = degreeNote(p, this.root, n % 2 === 0 ? 0 : fifth(p));
          vel = this.velocity(this.h(i, 2));
        }
        if (bh && this.h(i, 4) < p.density) {
          note2 = degreeNote(p, this.root, 1 + Math.floor(this.h(i, 0) * this.span()));
          if (note < 0) vel = this.velocity(this.h(i, 5));
        }
        this.mutate(i);
        break;
      }
      case GenMode.Cells: {
        if (i === 0 && this.stepN > 0) this.generation(len);
        if (this.row[i] && this.h(i, 1) < p.density) {
          note = degreeNote(p, this.root, i % (this.span() + 1));
          vel = this.velocity(this.h(i, 2));
        }
        break;
      }
      case GenMode.Echo:
        // Its notes are the repeats (echoes()).
        break;
      case GenMode.Chain: {
        if (this.chainWait > 0) {
          this.chainWait--;
          break;
        }
        const n = this.chainNext();
        if (n >= 0 && this.rng.next() < p.density) {
          note = n;
          vel = this.velocity(this.rng.next());
        }
        break;
      }
      case GenMode.Arp: {
        const n = this.arpNext();
        if (n >= 0 && this.rng.next() < p.density) {
          note = n;
          vel = this.velocity(this.rng.next());
          ratchet = this.rng.next() < p.ratchet;
        }
        break;
      }
    }
    const sb = this.stepBeats();
    const gate = Math.max(0.05, p.gate) * sb;
    const played = note >= 0 ? note : note2;
    this.recent[i] = played;
    if (p.slot >= 0) {
      if (ratchet) {
        this.offs.on(sink, b, p.slot, note, vel, t, t + Math.min(gate, sb / 2) * 0.9);
        this.offs.on(sink, b, p.slot, note, Math.max(1, vel - 20), t + sb / 2, t + sb / 2 + Math.min(gate, sb / 2) * 0.9);
      } else {
        if (note >= 0) this.offs.on(sink, b, p.slot, note, vel, t, t + gate);
        if (note2 >= 0 && note2 !== note) this.offs.on(sink, b, p.slot, note2, vel, t, t + gate);
      }
    }
    if (played >= 0) this.notesPlayed++;
    // MOD: the step's value as an offset.
    if (p.mod.slot >= 0) {
      const src = p.modSource;
      let v = -1;
      if (src === ModSource.Random) v = this.h(i, 9);
      else if (played >= 0) v = src === ModSource.Pitch ? Math.max(0, Math.min(1, noteDegree(p, this.root, played) / Math.max(1, this.span()))) : vel / 127;
      if (v >= 0) this.modNow = (v - 0.5) * 2 * p.modDepth * (p.mod.max - p.mod.min) * 0.5;
    }
  }

  /** CELLS: the next generation by the rule (wrapping at the loop's ends); CHANGE flips a cell. */
  private generation(len: number): void {
    const r = this.prog.rule & 255;
    for (let i = 0; i < len; i++) {
      const l = this.row[(i + len - 1) % len];
      const c = this.row[i];
      const rr = this.row[(i + 1) % len];
      this.next[i] = (r >> ((l << 2) | (c << 1) | rr)) & 1;
    }
    for (let i = len; i < GEN_MAX_LENGTH; i++) this.next[i] = 0;
    const t = this.row;
    this.row = this.next;
    this.next = t;
    const p = this.prog;
    if (!p.hold && p.change > 0 && this.rng.next() < p.change) {
      const k = Math.floor(this.rng.next() * len);
      this.row[k] ^= 1;
    }
  }

  /** The row now (tests, the face). */
  cells(out: Uint8Array): void {
    out.set(this.row.subarray(0, out.length));
  }

  // ---- ECHO. ----

  private echo(note: number, vel: number, t: number): void {
    const p = this.prog;
    const sb = this.stepBeats();
    const deg = noteDegree(p, p.root, note);
    for (let r = 1; r <= p.repeats; r++) {
      if (this.echoN >= ECHO_CAP) return;
      if (hash01(p.seed * 31 + r, note * 977 + Math.round(t * 96)) >= p.density) continue;
      let d = deg + r * p.interval;
      if (p.invert && r % 2 === 1) d = -d;
      const n = degreeNote(p, p.root, d);
      this.echoT[this.echoN] = t + r * p.delay * sb;
      this.echoNote[this.echoN] = n;
      // Each repeat a little softer.
      this.echoVel[this.echoN] = Math.max(1, Math.round(vel * (1 - (0.5 * r) / (p.repeats + 1))));
      this.echoN++;
    }
  }

  private echoes(sink: SeqSink, b: Block): void {
    const p = this.prog;
    const gate = Math.max(0.05, p.gate) * this.stepBeats();
    for (let k = 0; k < this.echoN; ) {
      if (this.echoT[k] <= b.hi + EPS) {
        if (p.slot >= 0) this.offs.on(sink, b, p.slot, this.echoNote[k], this.echoVel[k], this.echoT[k], this.echoT[k] + gate);
        this.notesPlayed++;
        this.recent[Math.max(0, this.step)] = this.echoNote[k];
        const last = --this.echoN;
        this.echoT[k] = this.echoT[last];
        this.echoNote[k] = this.echoNote[last];
        this.echoVel[k] = this.echoVel[last];
      } else k++;
    }
  }

  // ---- CHAIN. ----

  /** The next note in the learnt style (−1: nothing learnt yet). */
  private chainNext(): number {
    if (this.learnt === 0 || this.firstNote < 0) return -1;
    const p = this.prog;
    if (this.chainNote < 0) {
      this.chainNote = this.firstNote;
      this.chainIv = -1;
      return this.chainNote;
    }
    const lo = 12 * (p.octave + 1) + this.root;
    const hi = lo + 12 * Math.max(1, p.range);
    // From the last interval's row (or every interval seen, or by CHANGE's chance), an
    // interval that stays in range.
    let iv = -1;
    for (let tries = 0; tries < 4 && iv < 0; tries++) {
      const row = this.chainIv >= 0 && tries < 2 && this.rng.next() >= p.change ? this.chainIv : -1;
      iv = this.pick(row, this.chainNote, lo, hi);
    }
    if (iv < 0) {
      // Nowhere to go from here: start again from the first note learnt.
      this.chainNote = this.firstNote;
      this.chainIv = -1;
      return this.chainNote;
    }
    this.chainNote += iv - IV0;
    this.chainIv = iv;
    // The gap to the next note, from the gaps learnt.
    this.chainGap = this.pickGap(this.chainGap);
    this.chainWait = this.chainGap;
    return this.chainNote;
  }

  private pick(row: number, from: number, lo: number, hi: number): number {
    let total = 0;
    for (let j = 0; j < IV; j++) {
      const c = row >= 0 ? this.ivCount[row * IV + j] : this.ivSeen[j];
      const to = from + j - IV0;
      if (c > 0 && to >= lo - 12 && to <= hi + 12 && to >= 0 && to <= 127) total += c;
    }
    if (total === 0) return -1;
    let x = this.rng.next() * total;
    for (let j = 0; j < IV; j++) {
      const c = row >= 0 ? this.ivCount[row * IV + j] : this.ivSeen[j];
      const to = from + j - IV0;
      if (c > 0 && to >= lo - 12 && to <= hi + 12 && to >= 0 && to <= 127) {
        x -= c;
        if (x < 0) return j;
      }
    }
    return -1;
  }

  private pickGap(from: number): number {
    let total = 0;
    for (let j = 0; j < GAPS; j++) total += this.gapCount[from * GAPS + j];
    if (total === 0) {
      // Nothing heard after this interval: a gap heard after any (only gaps it heard, DK11.7).
      for (let j = 0; j < this.gapCount.length; j++) total += this.gapCount[j];
      if (total === 0) return 0;
      let y = this.rng.next() * total;
      for (let j = 0; j < this.gapCount.length; j++) {
        y -= this.gapCount[j];
        if (y < 0) return j % GAPS;
      }
      return 0;
    }
    let x = this.rng.next() * total;
    for (let j = 0; j < GAPS; j++) {
      x -= this.gapCount[from * GAPS + j];
      if (x < 0) return j;
    }
    return 0;
  }

  // ---- ARP. ----

  private arpNext(): number {
    const p = this.prog;
    const src = p.hold ? this.latched : this.held;
    const n = p.hold ? this.latchedN : this.heldN;
    if (n === 0) return -1;
    // The notes over the octaves, sorted (or as played).
    const oct = Math.max(1, Math.min(4, p.octaves));
    let m = 0;
    for (let o = 0; o < oct; o++) for (let k = 0; k < n; k++) this.sorted[m++] = Math.min(127, src[k] + 12 * o);
    if (p.order !== ArpOrder.Played) sortInt(this.sorted, m);
    let idx: number;
    switch (p.order) {
      case ArpOrder.Down:
        idx = m - 1 - (this.arpI % m);
        this.arpI++;
        break;
      case ArpOrder.UpDown: {
        if (m === 1) idx = 0;
        else {
          const cyc = 2 * m - 2;
          const k = this.arpI % cyc;
          idx = k < m ? k : cyc - k;
        }
        this.arpI++;
        break;
      }
      case ArpOrder.Random:
        idx = Math.floor(this.rng.next() * m);
        break;
      case ArpOrder.Converge: {
        // Outside in: lowest, highest, second lowest, second highest…
        const k = this.arpI % m;
        idx = k % 2 === 0 ? k >> 1 : m - 1 - (k >> 1);
        this.arpI++;
        break;
      }
      default:
        idx = this.arpI % m;
        this.arpI++;
    }
    return this.sorted[idx];
  }
}

/** Whether step `i` of `n` is a hit of `hits` spread evenly, rotated by `rot`. */
export function euclidHit(hits: number, n: number, rot: number, i: number): boolean {
  if (hits <= 0 || n <= 0) return false;
  const k = Math.min(hits, n);
  const j = (((i - rot) % n) + n) % n;
  return j === 0 ? true : Math.floor((j * k) / n) !== Math.floor(((j - 1) * k) / n);
}

/** The scale degree nearest a fifth above the root. */
function fifth(p: GenProgram): number {
  const sc = SCALES[p.scale] ?? SCALES[0];
  let best = 0;
  for (let i = 0; i < sc.length; i++) if (Math.abs(sc[i] - 7) < Math.abs(sc[best] - 7)) best = i;
  return best;
}

/** Insertion sort of the first `n` (small n, no allocation). */
function sortInt(a: Int16Array, n: number): void {
  for (let i = 1; i < n; i++) {
    const x = a[i];
    let j = i - 1;
    while (j >= 0 && a[j] > x) {
      a[j + 1] = a[j];
      j--;
    }
    a[j + 1] = x;
  }
}

