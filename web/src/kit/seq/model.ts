// DK10.1 (D-182): the program a step sequencer plays in the worklet. The page builds it
// from its own state (control ids resolved to each engine's parameter index) and posts it
// whole; the engine never edits it. Instrument-neutral: targets are host slots.

/** Track speeds, in sixteenths per step's sixteenth (1 = a step is a sixteenth note). */
export const SPEEDS = [0.125, 0.25, 0.5, 0.75, 1, 1.5, 2] as const;
export const SPEED_NAMES = ["1/8×", "1/4×", "1/2×", "3/4×", "1×", "3/2×", "2×"] as const;
/** Steps a track may have. */
export const MAX_STEPS = 64;
export const MAX_TRACKS = 8;
/** Lock lanes a track may have (a bit mask holds which are locked). */
export const MAX_LANES = 16;
export const MAX_LFOS = 2;
/** Notes one step may play (a chord). */
export const MAX_NOTES = 4;
/** Micro-timing in 1/24 of a step, either way. */
export const MICRO = 23;
/** Gate "until the track's next trig". */
export const TIE = -1;

/** Trig conditions (a step plays only when its condition holds). */
export const enum Cond {
  None = 0,
  /** `a` % chance. */
  Chance = 1,
  /** The a-th of every b loops of the track. */
  Ratio = 2,
  Fill = 3,
  NotFill = 4,
  /** The track's last evaluated condition (not PRE / NEI ones). */
  Pre = 5,
  NotPre = 6,
  /** The track above's last evaluated condition. */
  Nei = 7,
  NotNei = 8,
  /** The first loop of the track since the pattern started. */
  First = 9,
  NotFirst = 10,
}

export const enum Trig {
  Note = 1,
  /** Locks only, no note. */
  Lock = 2,
}

/** Where a lane or LFO goes: parameter `param` of the engine in host slot `slot`, whose
 * values run min..max. */
export interface Dest {
  slot: number;
  param: number;
  min: number;
  max: number;
}

export interface LockValue {
  lane: number;
  value: number;
}

export interface SeqStep {
  trig: Trig;
  /** MIDI notes (a chord of up to MAX_NOTES); played transposed by the track's transpose. */
  notes: number[];
  vel: number;
  /** In steps; TIE holds to the track's next trig. */
  gate: number;
  /** In 1/24 of a step, −MICRO..MICRO. */
  micro: number;
  cond: Cond;
  condA: number;
  condB: number;
  /** Hits per step over the gate (0 or 1: none). */
  retrig: number;
  /** Velocity change across the hits, −1..1 of the first hit's. */
  retrigFade: number;
  /** Runs into the next trig: its note-off comes after the next note-on (a tie when the
   * note repeats). */
  slide: boolean;
  locks: LockValue[];
}

export const enum Wave {
  Sine = 0,
  Triangle = 1,
  RampUp = 2,
  RampDown = 3,
  Square = 4,
  Random = 5,
  Smooth = 6,
}
export const WAVE_NAMES = ["Sine", "Triangle", "Ramp up", "Ramp down", "Square", "Random", "Smooth random"] as const;

export const enum LfoMode {
  /** Phase from the pattern's start. */
  Free = 0,
  /** Restarts at each note trig. */
  Trig = 1,
  /** Takes its value at each note trig and holds it. */
  Hold = 2,
  /** One cycle from each note trig, then stays at its end. */
  One = 3,
}
export const LFO_MODE_NAMES = ["Free", "Trig", "Hold", "One shot"] as const;

export interface SeqLfo {
  dest: Dest;
  wave: Wave;
  /** Steps per cycle. */
  rate: number;
  /** −1..1 of the destination's range. */
  depth: number;
  mode: LfoMode;
  /** Start phase, 0..1. */
  phase: number;
}

export interface SeqTrack {
  /** Host slot the notes go to; −1 none. */
  slot: number;
  /** 1..MAX_STEPS. */
  length: number;
  /** An index into SPEEDS. */
  speed: number;
  transpose: number;
  mute: boolean;
  /** `length` entries; null is an empty step. */
  steps: (SeqStep | null)[];
  lanes: Dest[];
  lfos: SeqLfo[];
  /** A program change (0..127) sent to `slot` when this pattern starts (DK12.6); absent none. */
  program?: number;
}

export interface SeqPattern {
  tracks: SeqTrack[];
  /** 50..80 %: where the off-beat sixteenth of a pair falls. */
  swing: number;
  /** Pattern changes come at multiples of this many sixteenths; 0 = the longest track. */
  cycle: number;
}

export interface SeqProgram {
  patterns: SeqPattern[];
  /** The pattern asked for: played at once while stopped, at the cycle's end while running. */
  pattern: number;
  /** Patterns played in turn (overrides `pattern` while running when not empty). */
  chain: number[];
  seed: number;
  fill: boolean;
}

/** The length of a step in beats. */
export const stepBeats = (speed: number): number => 0.25 / (SPEEDS[speed] ?? 1);

/** A pattern's cycle in beats. */
export function cycleBeats(p: SeqPattern): number {
  if (p.cycle > 0) return p.cycle * 0.25;
  let c = 0;
  for (const t of p.tracks) c = Math.max(c, t.length * stepBeats(t.speed));
  return c > 0 ? c : 4;
}

/** A step with every field at its default. */
export function blankStep(note = 60, vel = 100, gate = 0.5): SeqStep {
  return { trig: Trig.Note, notes: [note], vel, gate, micro: 0, cond: Cond.None, condA: 0, condB: 0, retrig: 0, retrigFade: 0, slide: false, locks: [] };
}

export function emptyTrack(slot = -1, length = 16): SeqTrack {
  return { slot, length, speed: 4, transpose: 0, mute: false, steps: Array(length).fill(null), lanes: [], lfos: [] };
}

export function emptyPattern(tracks = MAX_TRACKS): SeqPattern {
  return { tracks: Array.from({ length: tracks }, () => emptyTrack()), swing: 50, cycle: 0 };
}

/** Euclidean rhythm: `hits` spread as evenly as can be over `steps`, turned by `rotate`. */
export function euclid(hits: number, steps: number, rotate = 0): boolean[] {
  const out: boolean[] = [];
  const k = Math.max(0, Math.min(hits, steps));
  for (let i = 0; i < steps; i++) {
    const j = (((i - rotate) % steps) + steps) % steps;
    // Step j hits when floor(j·k/n) steps up (step 0 always, for k > 0).
    out.push(k > 0 && Math.floor((j * k) / steps) !== Math.floor(((j - 1) * k) / steps));
  }
  return out;
}

/** A small seeded generator (mulberry32): the same seed gives the same draws. */
export class Rng {
  private s: number;
  constructor(seed: number) {
    this.s = seed >>> 0;
  }
  seed(seed: number): void {
    this.s = seed >>> 0;
  }
  /** 0 ≤ x < 1. */
  next(): number {
    let t = (this.s = (this.s + 0x6d2b79f5) >>> 0);
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  }
  int(n: number): number {
    return Math.floor(this.next() * n);
  }
}

/** A stateless hash of two numbers to 0..1 (random LFO values by cycle). */
export function hash01(a: number, b: number): number {
  let h = (Math.imul(a | 0, 0x9e3779b1) ^ Math.imul(b | 0, 0x85ebca77)) >>> 0;
  h = Math.imul(h ^ (h >>> 16), 0x7feb352d);
  h = Math.imul(h ^ (h >>> 15), 0x846ca68b);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}
