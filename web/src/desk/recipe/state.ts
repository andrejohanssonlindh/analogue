// DK10.3 (D-182): RECIPE's own state, as the desk saves it and scenes keep it, and the
// program the host plays, compiled from it. Locks and LFOs name controls by their ids and
// items by their desk slots; compiling resolves them to the engines' parameters.

import { Cond, MAX_LANES, MAX_LFOS, MAX_NOTES, MAX_STEPS, MAX_TRACKS, MICRO, SPEEDS, Trig, type Dest, type SeqLfo, type SeqPattern, type SeqProgram, type SeqStep, type SeqTrack } from "../../kit/seq/model";

export const PATTERNS = 16;
export const TRACKS = MAX_TRACKS;

/** A lane or LFO destination: control `control` of the item in `slot` (null: the track's own target). */
export interface DestState {
  slot: number | null;
  control: string;
}

export interface LfoState extends DestState {
  wave: number;
  /** Steps per cycle. */
  rate: number;
  /** −1..1. */
  depth: number;
  mode: number;
  phase: number;
}

/** A step. Short keys: patterns keep many. */
export interface StepState {
  /** 2: a lock trig (no note). */
  t?: 2;
  /** Notes (absent: the track's note). */
  n?: number[];
  v?: number;
  /** Gate in steps; −1 until the next trig. */
  g?: number;
  /** Micro-timing, 1/24 step. */
  m?: number;
  /** Condition: "" none, "50%", "1:2", "fill", "!fill", "pre", "!pre", "nei", "!nei", "1st", "!1st". */
  c?: string;
  /** Retrig hits a step, and their fade. */
  r?: number;
  rf?: number;
  /** Slide into the next trig. */
  s?: 1;
  /** Lock values by lane index. */
  l?: Record<string, number>;
}

export interface TrackPattern {
  len: number;
  /** Index into SPEEDS. */
  speed: number;
  note: number;
  vel: number;
  gate: number;
  steps: Record<string, StepState>;
  lanes: DestState[];
  lfos: LfoState[];
  /** A program change (0..127) to the track's outside device when the pattern starts
   * (DK12.6); absent none. */
  pc?: number;
}

export interface PatternState {
  tracks: TrackPattern[];
  swing: number;
  /** Sixteenths; 0: the longest track. */
  cycle: number;
}

export interface TrackState {
  /** The desk slot it plays; null none. */
  target: number | null;
  mute: boolean;
  solo: boolean;
  transpose: number;
  /** For an outside device (DK12.2): the MIDI channel 1..16 it plays on; null the item's own. */
  channel: number | null;
}

export interface RecipeState {
  v: 1;
  tracks: TrackState[];
  /** null: never edited (an empty pattern). */
  patterns: (PatternState | null)[];
  pattern: number;
  chain: number[];
  seed: number;
}

export const CONDITIONS = ["", "fill", "!fill", "pre", "!pre", "nei", "!nei", "1st", "!1st"] as const;
export const CHANCES = [1, 2, 4, 6, 9, 13, 19, 25, 33, 41, 50, 59, 67, 75, 81, 87, 91, 94, 96, 98, 99];
export const RATIOS: string[] = [];
for (let b = 2; b <= 8; b++) for (let a = 1; a <= b; a++) RATIOS.push(`${a}:${b}`);
/** Gates offered (steps), −1 until the next trig. */
export const GATES = [0.125, 0.25, 0.5, 0.75, 1, 1.5, 2, 3, 4, 6, 8, 12, 16, -1];

export function trackPattern(): TrackPattern {
  return { len: 16, speed: 4, note: 60, vel: 100, gate: 0.5, steps: {}, lanes: [], lfos: [] };
}

export function patternState(): PatternState {
  return { tracks: Array.from({ length: TRACKS }, trackPattern), swing: 50, cycle: 0 };
}

export function recipeState(): RecipeState {
  return {
    v: 1,
    tracks: Array.from({ length: TRACKS }, () => ({ target: null, mute: false, solo: false, transpose: 0, channel: null })),
    patterns: Array(PATTERNS).fill(null),
    pattern: 0,
    chain: [],
    seed: 1,
  };
}

const NAMES = ["C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B"];
/** MIDI note to a name, C4 = 60. */
export const noteName = (n: number) => `${NAMES[((n % 12) + 12) % 12]}${Math.floor(n / 12) - 1}`;
/** A name back to a note (C4, c#4, Db3, 60); NaN when it is none. */
export function parseNote(s: string): number {
  const t = s.trim();
  if (/^\d{1,3}$/.test(t)) return Number(t) <= 127 ? Number(t) : NaN;
  const m = /^([a-gA-G])([#♯b♭]?)(-?\d)$/.exec(t);
  if (!m) return NaN;
  const base = { c: 0, d: 2, e: 4, f: 5, g: 7, a: 9, b: 11 }[m[1].toLowerCase() as "c"];
  const acc = m[2] === "#" || m[2] === "♯" ? 1 : m[2] === "b" || m[2] === "♭" ? -1 : 0;
  const n = (Number(m[3]) + 1) * 12 + base + acc;
  return n >= 0 && n <= 127 ? n : NaN;
}

export const gateName = (g: number) => (g === -1 ? "TIE" : g < 1 ? `1/${Math.round(1 / g)}` : `${g}`);
export const condName = (c: string | undefined) =>
  !c ? "" : c.startsWith("!") ? `NOT ${c.slice(1).toUpperCase()}` : /%$|:/.test(c) ? c : c.toUpperCase();

/** A condition string to the engine's (kind, a, b). */
export function parseCond(c: string | undefined): [Cond, number, number] {
  if (!c) return [Cond.None, 0, 0];
  let m = /^(\d{1,3})%$/.exec(c);
  if (m) return [Cond.Chance, Math.min(100, Number(m[1])), 0];
  m = /^(\d):(\d)$/.exec(c);
  if (m) return [Cond.Ratio, Number(m[1]), Number(m[2])];
  const table: Record<string, Cond> = {
    fill: Cond.Fill,
    "!fill": Cond.NotFill,
    pre: Cond.Pre,
    "!pre": Cond.NotPre,
    nei: Cond.Nei,
    "!nei": Cond.NotNei,
    "1st": Cond.First,
    "!1st": Cond.NotFirst,
  };
  return [table[c] ?? Cond.None, 0, 0];
}

const num = (v: unknown, lo: number, hi: number, d: number) => (typeof v === "number" && Number.isFinite(v) ? Math.min(hi, Math.max(lo, v)) : d);
const int = (v: unknown, lo: number, hi: number, d: number) => Math.round(num(v, lo, hi, d));
const obj = (v: unknown): v is Record<string, unknown> => typeof v === "object" && v !== null && !Array.isArray(v);
const slotOrNull = (v: unknown) => (typeof v === "number" && Number.isInteger(v) && v >= 0 && v < 64 ? v : null);

function cleanDest(x: unknown): DestState | null {
  if (!obj(x) || typeof x.control !== "string") return null;
  return { slot: slotOrNull(x.slot), control: x.control };
}

function cleanStep(x: unknown, lanes: number): StepState | null {
  if (!obj(x)) return null;
  const s: StepState = {};
  if (x.t === 2) s.t = 2;
  if (Array.isArray(x.n)) {
    const n = x.n.filter((v): v is number => typeof v === "number" && Number.isInteger(v) && v >= 0 && v <= 127).slice(0, MAX_NOTES);
    if (n.length) s.n = n;
  }
  if (x.v !== undefined) s.v = int(x.v, 1, 127, 100);
  if (x.g !== undefined) s.g = x.g === -1 ? -1 : num(x.g, 1 / 16, 16, 0.5);
  if (x.m !== undefined) s.m = int(x.m, -MICRO, MICRO, 0);
  if (typeof x.c === "string" && x.c && parseCond(x.c)[0] !== Cond.None) s.c = x.c;
  if (x.r !== undefined) s.r = int(x.r, 0, 8, 0);
  if (x.rf !== undefined) s.rf = num(x.rf, -1, 1, 0);
  if (x.s === 1) s.s = 1;
  if (obj(x.l)) {
    const l: Record<string, number> = {};
    for (const [k, v] of Object.entries(x.l)) if (/^\d+$/.test(k) && Number(k) < lanes && typeof v === "number" && Number.isFinite(v)) l[k] = v;
    if (Object.keys(l).length) s.l = l;
  }
  return s;
}

function cleanTrackPattern(x: unknown): TrackPattern {
  const t = trackPattern();
  if (!obj(x)) return t;
  t.len = int(x.len, 1, MAX_STEPS, 16);
  t.speed = int(x.speed, 0, SPEEDS.length - 1, 4);
  t.note = int(x.note, 0, 127, 60);
  t.vel = int(x.vel, 1, 127, 100);
  t.gate = x.gate === -1 ? -1 : num(x.gate, 1 / 16, 16, 0.5);
  if (Array.isArray(x.lanes)) t.lanes = x.lanes.map(cleanDest).filter((d): d is DestState => !!d).slice(0, MAX_LANES);
  if (Array.isArray(x.lfos))
    t.lfos = x.lfos
      .flatMap((l): LfoState[] => {
        const d = cleanDest(l);
        if (!d || !obj(l)) return [];
        return [{ ...d, wave: int(l.wave, 0, 6, 0), rate: num(l.rate, 1 / 8, 512, 16), depth: num(l.depth, -1, 1, 0.5), mode: int(l.mode, 0, 3, 0), phase: num(l.phase, 0, 1, 0) }];
      })
      .slice(0, MAX_LFOS);
  if (obj(x.steps))
    for (const [k, v] of Object.entries(x.steps)) {
      if (!/^\d+$/.test(k) || Number(k) >= MAX_STEPS) continue;
      const s = cleanStep(v, t.lanes.length);
      if (s) t.steps[k] = s;
    }
  if (x.pc !== undefined) {
    const pc = int(x.pc, 0, 127, -1);
    if (pc >= 0) t.pc = pc;
  }
  return t;
}

/** A saved or imported state, checked and repaired field by field; a string says why it
 * cannot be read at all. */
export function cleanRecipe(x: unknown): RecipeState | string {
  if (!obj(x) || x.v !== 1) return "not a Recipe state";
  const r = recipeState();
  if (Array.isArray(x.tracks))
    x.tracks.slice(0, TRACKS).forEach((t, k) => {
      if (!obj(t)) return;
      r.tracks[k] = { target: slotOrNull(t.target), mute: t.mute === true, solo: t.solo === true, transpose: int(t.transpose, -48, 48, 0), channel: t.channel === null || t.channel === undefined ? null : int(t.channel, 1, 16, 1) };
    });
  if (Array.isArray(x.patterns))
    x.patterns.slice(0, PATTERNS).forEach((p, i) => {
      if (!obj(p)) return;
      const ps = patternState();
      ps.swing = int(p.swing, 50, 80, 50);
      ps.cycle = int(p.cycle, 0, 1024, 0);
      if (Array.isArray(p.tracks)) p.tracks.slice(0, TRACKS).forEach((t, k) => (ps.tracks[k] = cleanTrackPattern(t)));
      r.patterns[i] = ps;
    });
  r.pattern = int(x.pattern, 0, PATTERNS - 1, 0);
  if (Array.isArray(x.chain)) r.chain = x.chain.filter((v): v is number => typeof v === "number" && Number.isInteger(v) && v >= 0 && v < PATTERNS).slice(0, 64);
  r.seed = int(x.seed, 1, 0x7fffffff, 1);
  return r;
}

/** What compiling needs from the desk. */
export interface Resolver {
  /** The item in `slot` runs and takes notes. */
  plays(slot: number): boolean;
  /** Control `control` of the running engine in `slot`; for an outside device, on MIDI
   * channel `channel` (1..16; null or absent, the item's own). */
  dest(slot: number, control: string, channel?: number | null): Dest | undefined;
  /** The host's aim id for notes to `slot` on `channel` (an outside device has one per
   * channel, DK12.2); absent or for other items, the slot itself. */
  aim?(slot: number, channel: number | null): number;
}

const NO_DEST: Dest = { slot: -1, param: -1, min: 0, max: 1 };

/** The program the host plays. */
export function compile(r: RecipeState, z: Resolver): SeqProgram {
  const solo = r.tracks.some((t) => t.solo);
  const patterns: SeqPattern[] = r.patterns.map((p) => {
    const ps = p ?? patternState();
    const tracks: SeqTrack[] = ps.tracks.map((tp, k) => {
      const ts = r.tracks[k];
      const own = ts.target;
      const dest = (d: DestState): Dest => {
        const slot = d.slot ?? own;
        // A lane on the track's own target follows the track's channel.
        return (slot !== null && z.dest(slot, d.control, d.slot === null ? ts.channel : null)) || NO_DEST;
      };
      const steps: (SeqStep | null)[] = [];
      for (let i = 0; i < tp.len; i++) {
        const s = tp.steps[i];
        if (!s) {
          steps.push(null);
          continue;
        }
        const [cond, condA, condB] = parseCond(s.c);
        steps.push({
          trig: s.t === 2 ? Trig.Lock : Trig.Note,
          notes: s.n ?? [tp.note],
          vel: s.v ?? tp.vel,
          gate: s.g ?? tp.gate,
          micro: s.m ?? 0,
          cond,
          condA,
          condB,
          retrig: s.r ?? 0,
          retrigFade: s.rf ?? 0,
          slide: s.s === 1,
          locks: Object.entries(s.l ?? {}).map(([lane, value]) => ({ lane: Number(lane), value })),
        });
      }
      const lfos: SeqLfo[] = tp.lfos.map((l) => ({ dest: dest(l), wave: l.wave, rate: l.rate, depth: l.depth, mode: l.mode, phase: l.phase }));
      return {
        slot: own !== null && z.plays(own) ? (z.aim?.(own, ts.channel) ?? own) : -1,
        length: tp.len,
        speed: tp.speed,
        transpose: ts.transpose,
        mute: ts.mute || (solo && !ts.solo),
        steps,
        lanes: tp.lanes.map(dest),
        lfos,
        ...(tp.pc !== undefined ? { program: tp.pc } : {}),
      };
    });
    return { tracks, swing: ps.swing, cycle: ps.cycle };
  });
  return { patterns, pattern: r.pattern, chain: [...r.chain], seed: r.seed, fill: false };
}
