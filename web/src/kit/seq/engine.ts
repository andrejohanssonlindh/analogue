// DK10.1 (D-182): the step sequencer that runs in the worklet. Each block the host gives it
// the transport (the beat at the block's start, the tempo, running, the START count) and it
// sends every event due in the block to the sink on its exact frame: notes (chords,
// retrigs, ties and slides), locks (a lane's value from a trig to the track's next trig)
// and LFO offsets. Tracks run free over the pattern (polymeter); a queued pattern or the
// next of a chain starts at the end of the playing pattern's cycle.
// No allocation in `block` (the program is read, never copied).

import { Block, NoteOffs, type SeqSink } from "./notes";
import {
  Cond,
  cycleBeats,
  hash01,
  LfoMode,
  MAX_LANES,
  MAX_LFOS,
  MAX_NOTES,
  MAX_TRACKS,
  Rng,
  stepBeats,
  Trig,
  Wave,
  type SeqLfo,
  type SeqPattern,
  type SeqProgram,
  type SeqStep,
  type SeqTrack,
} from "./model";

const EPS = 1e-9;

export function lfoWave(w: Wave, ph: number, seed: number, cycle: number): number {
  switch (w) {
    case Wave.Sine:
      return Math.sin(2 * Math.PI * ph);
    case Wave.Triangle:
      return ph < 0.25 ? 4 * ph : ph < 0.75 ? 2 - 4 * ph : 4 * ph - 4;
    case Wave.RampUp:
      return 2 * ph - 1;
    case Wave.RampDown:
      return 1 - 2 * ph;
    case Wave.Square:
      return ph < 0.5 ? 1 : -1;
    case Wave.Random:
      return 2 * hash01(seed, cycle) - 1;
    case Wave.Smooth: {
      const a = 2 * hash01(seed, cycle) - 1;
      const b = 2 * hash01(seed, cycle + 1) - 1;
      const k = 0.5 - 0.5 * Math.cos(Math.PI * ph);
      return a + (b - a) * k;
    }
  }
  return 0;
}

export class StepSeq {
  private prog: SeqProgram | undefined;
  private readonly rng = new Rng(1);
  private readonly blk = new Block();
  private readonly offs = new NoteOffs(512);
  private cur = 0;
  private chainPos = 0;
  /** The playing pattern's start (beats). */
  private p0 = 0;
  private wasRunning = false;
  private starts = -1;
  /** The last beat taken (events up to it were sent), so a clock that steps back sends nothing twice. */
  private lastHi = -Infinity;
  // Per track.
  private readonly lastCond = new Uint8Array(MAX_TRACKS);
  private readonly locked = new Uint32Array(MAX_TRACKS);
  /** Notes held to the next trig (TIE or slide): slots and notes, MAX_NOTES a track. */
  private readonly heldSlot = new Int16Array(MAX_TRACKS * MAX_NOTES);
  private readonly heldNote = new Int16Array(MAX_TRACKS * MAX_NOTES);
  private readonly heldN = new Uint8Array(MAX_TRACKS);
  private readonly heldLegato = new Uint8Array(MAX_TRACKS);
  /** Tracks whose tied notes end at the next block's start (muted or re-aimed, DK10.11). */
  private drop = 0;
  // Retrigs in progress: the next hit's beat, hits left, the interval, the step.
  private readonly rtNext = new Float64Array(MAX_TRACKS);
  private readonly rtLeft = new Int16Array(MAX_TRACKS);
  private readonly rtIdx = new Int16Array(MAX_TRACKS);
  private readonly rtStep: (SeqStep | null)[] = Array(MAX_TRACKS).fill(null);
  private readonly rtSlot = new Int16Array(MAX_TRACKS);
  private readonly rtDt = new Float64Array(MAX_TRACKS);
  // LFOs: the last note trig's beat, the held value.
  private readonly lfoTrig = new Float64Array(MAX_TRACKS * MAX_LFOS).fill(-Infinity);
  private readonly lfoHeld = new Float64Array(MAX_TRACKS * MAX_LFOS);
  /** Each track's step at the block's end (−1 stopped or none), for the face. */
  readonly position = new Int16Array(MAX_TRACKS).fill(-1);
  /** Trigs played by each track so far (the face flashes on a change). */
  readonly played = new Uint32Array(MAX_TRACKS);

  /**
   * @param rate the sample rate
   * @param owner the base of this sequencer's lock owner ids (each track adds its index)
   */
  constructor(
    private readonly rate: number,
    private readonly owner = 0,
  ) {}

  get playing(): number {
    return this.cur;
  }

  get running(): boolean {
    return this.wasRunning;
  }

  /** The pattern that comes next at the cycle's end (the playing one if none). */
  get queued(): number {
    const p = this.prog;
    if (!p || !this.wasRunning) return this.cur;
    if (p.chain.length) return this.clampPat(p.chain[(this.chainPos + 1) % p.chain.length]);
    return this.clampPat(p.pattern);
  }

  /** A new program (between blocks). Locks on lanes that are gone or now go elsewhere let
   * go (through `sink`); the play state stays. */
  setProgram(p: SeqProgram, sink?: SeqSink): void {
    const old = this.prog?.patterns[this.cur];
    this.prog = p;
    if (!this.wasRunning) this.cur = this.clampPat(p.chain.length ? p.chain[0] : p.pattern);
    const now = p.patterns[this.cur];
    for (let k = 0; k < MAX_TRACKS; k++) {
      // A track muted, aimed elsewhere or left with no note to play lets go of its tied notes
      // now (DK10.11, DK10.15).
      const tr = now?.tracks[k];
      if (this.heldN[k] && (!tr || tr.mute || tr.slot !== old?.tracks[k]?.slot || !hasNote(tr))) this.drop |= 1 << k;
      const m = this.locked[k];
      if (!m) continue;
      const was = old?.tracks[k]?.lanes;
      const is = now?.tracks[k]?.lanes;
      for (let l = 0; l < MAX_LANES; l++) {
        if (!(m & (1 << l))) continue;
        const a = was?.[l];
        const b = is?.[l];
        if (a && b && a.slot === b.slot && a.param === b.param) continue;
        if (a && sink) sink.unlock(this.owner + k, a, 0);
        this.locked[k] &= ~(1 << l);
      }
    }
  }

  /** A pattern cued from outside (a song arranger, DK14.2): it starts from its first step
   * at beat `cueAt` and becomes the pattern asked for (a chain stops); −1 none. */
  private cuePat = -1;
  private cueAt = 0;

  cue(pattern: number, t: number): void {
    this.cuePat = pattern;
    this.cueAt = t;
  }

  /** FILL held or let go (conditions FILL and NOT FILL). */
  setFill(on: boolean): void {
    if (this.prog) this.prog.fill = on;
  }

  private clampPat(i: number): number {
    const n = this.prog?.patterns.length ?? 1;
    return i >= 0 && i < n ? i : 0;
  }

  /** Release everything sounding or locked (STOP, a restart, the item removed). */
  silence(sink: SeqSink, frame = 0): void {
    this.offs.all(sink, frame);
    this.heldN.fill(0);
    this.rtLeft.fill(0);
    const pat = this.prog?.patterns[this.cur];
    for (let k = 0; k < MAX_TRACKS; k++) {
      const m = this.locked[k];
      if (!m) continue;
      const lanes = pat?.tracks[k]?.lanes;
      for (let l = 0; l < MAX_LANES; l++) if (m & (1 << l) && lanes && lanes[l]) sink.unlock(this.owner + k, lanes[l], frame);
      this.locked[k] = 0;
    }
  }

  /** One block: the beat at its first frame, the tempo, its length, whether the transport
   * runs and how many STARTs it has seen. */
  block(b0: number, bpm: number, frames: number, running: boolean, starts: number, sink: SeqSink): void {
    const p = this.prog;
    const b = this.blk;
    b.set(b0, bpm, this.rate, frames);
    if (!p || p.patterns.length === 0) return;
    if (!running) {
      if (this.wasRunning) this.silence(sink);
      if (this.cuePat >= 0) {
        // Stopped: the cued pattern is the one START plays.
        p.pattern = this.cur = this.clampPat(this.cuePat);
        p.chain.length = 0;
        this.cuePat = -1;
      }
      this.wasRunning = false;
      this.position.fill(-1);
      return;
    }
    if (starts !== this.starts || !this.wasRunning) {
      const restart = starts !== this.starts;
      this.starts = starts;
      if (restart) this.restart(sink, b0);
      else this.lastHi = b.lo;
      this.wasRunning = true;
    }
    // A clock that jumps back more than a beat (a new song position) starts again there.
    if (b.hi < this.lastHi - 1) this.lastHi = b.lo;
    if (this.drop) {
      for (let k = 0; k < MAX_TRACKS; k++) if (this.drop & (1 << k) && this.heldN[k]) this.release(k, b.lo, -1, sink);
      this.drop = 0;
    }
    let lo = Math.max(b.lo, this.lastHi);
    const hi = b.hi;
    if (this.cuePat >= 0) {
      const at = Math.max(this.cueAt, lo + EPS);
      if (at <= hi + EPS) {
        this.scan(p.patterns[this.cur], lo, at - EPS, sink);
        const next = this.clampPat(this.cuePat);
        this.cuePat = -1;
        p.pattern = next;
        p.chain.length = 0;
        this.chainPos = 0;
        this.switchTo(p, next, at, true, sink);
        lo = at - EPS;
      }
    }
    // Segments split at the cycle's end, where the next pattern may start.
    for (let guard = 0; guard < 64; guard++) {
      const pat = p.patterns[this.cur];
      const cyc = cycleBeats(pat);
      const n = Math.max(1, Math.floor((lo + EPS - this.p0) / cyc) + 1);
      const bound = this.p0 + n * cyc;
      if (bound > hi + EPS) {
        this.scan(pat, lo, hi, sink);
        break;
      }
      this.scan(pat, lo, bound - EPS, sink);
      this.boundary(p, bound, sink);
      lo = bound - EPS;
    }
    this.retrigs(hi, sink);
    this.offs.due(sink, b);
    this.lfos(p.patterns[this.cur], b0, sink);
    this.lastHi = hi;
    const pat = p.patterns[this.cur];
    for (let k = 0; k < MAX_TRACKS; k++) {
      const t = pat.tracks[k];
      if (!t || t.length <= 0) {
        this.position[k] = -1;
        continue;
      }
      const s = Math.floor((hi - this.p0) / stepBeats(t.speed) + EPS);
      this.position[k] = s < 0 ? -1 : s % t.length;
    }
  }

  private restart(sink: SeqSink, b0: number): void {
    this.silence(sink);
    const p = this.prog!;
    this.rng.seed(p.seed);
    this.chainPos = 0;
    this.cur = this.clampPat(p.chain.length ? p.chain[0] : p.pattern);
    // Patterns line up with the song's beat 0 (START puts the transport there; joining a
    // running transport keeps the bars where they are).
    this.p0 = 0;
    void b0;
    this.lastHi = -Infinity;
    this.lastCond.fill(0);
    this.lfoTrig.fill(-Infinity);
    this.programs(p.patterns[this.cur], this.blk.frame(0), sink);
  }

  /** The program changes `pat` sends when it starts (DK12.6), before its notes there. */
  private programs(pat: SeqPattern | undefined, frame: number, sink: SeqSink): void {
    if (!pat || !sink.program) return;
    for (let k = 0; k < pat.tracks.length && k < MAX_TRACKS; k++) {
      const t = pat.tracks[k];
      if (t.slot >= 0 && t.program !== undefined && t.program >= 0) sink.program(t.slot, frame, t.program & 127);
    }
  }

  /** The cycle ended at `bound`: the chain moves on, or a queued pattern starts. */
  private boundary(p: SeqProgram, bound: number, sink: SeqSink): void {
    let next = this.cur;
    if (p.chain.length) {
      this.chainPos = (this.chainPos + 1) % p.chain.length;
      next = this.clampPat(p.chain[this.chainPos]);
    } else next = this.clampPat(p.pattern);
    if (next === this.cur && !p.chain.length) return;
    this.switchTo(p, next, bound, false, sink);
  }

  /** Pattern `next` starts at `bound` (a cue starts it again even when it plays). */
  private switchTo(p: SeqProgram, next: number, bound: number, cued: boolean, sink: SeqSink): void {
    // The old pattern's locks go; notes sound on to their offs, tied ones end here (DK10.11)
    // unless the chain plays the same pattern again (they tie on to its next trig).
    const pat = p.patterns[this.cur];
    const f = this.blk.frame(bound);
    const changes = next !== this.cur || cued;
    for (let k = 0; k < MAX_TRACKS; k++) {
      if (changes && this.heldN[k]) this.release(k, bound, -1, sink);
      const m = this.locked[k];
      const lanes = pat.tracks[k]?.lanes;
      if (m && lanes) for (let l = 0; l < MAX_LANES; l++) if (m & (1 << l) && lanes[l]) sink.unlock(this.owner + k, lanes[l], f);
      this.locked[k] = 0;
      this.lastCond[k] = 0;
      this.rtLeft[k] = 0;
    }
    this.lfoTrig.fill(-Infinity);
    this.cur = next;
    this.p0 = bound;
    if (changes) this.programs(p.patterns[next], f, sink);
  }

  /** Every trig of `pat` with its time in (lo, hi]. */
  private scan(pat: SeqPattern, lo: number, hi: number, sink: SeqSink): void {
    const swing = pat.swing > 50 ? (Math.min(pat.swing, 80) / 50 - 1) : 0;
    for (let k = 0; k < pat.tracks.length && k < MAX_TRACKS; k++) {
      const tr = pat.tracks[k];
      if (tr.length <= 0) continue;
      const d = stepBeats(tr.speed);
      const kmin = Math.max(0, Math.floor((lo - this.p0) / d) - 2);
      const kmax = Math.floor((hi - this.p0) / d) + 1;
      for (let s = kmin; s <= kmax; s++) {
        const i = s % tr.length;
        const st = tr.steps[i];
        if (!st) continue;
        let t = this.p0 + s * d + (s & 1 ? swing * d : 0) + (st.micro * d) / 24;
        if (t < this.p0) t = this.p0;
        if (t <= lo || t > hi) continue;
        this.retrigUntil(k, t, sink);
        this.fire(pat, k, tr, s, st, t, d, sink);
      }
    }
  }

  private cond(pat: SeqPattern, k: number, tr: SeqTrack, s: number, st: SeqStep): boolean {
    const loop = Math.floor(s / tr.length);
    let r: boolean;
    switch (st.cond) {
      case Cond.None:
        return true;
      case Cond.Chance:
        r = this.rng.next() * 100 < st.condA;
        break;
      case Cond.Ratio:
        r = st.condB > 0 && loop % st.condB === st.condA - 1;
        break;
      case Cond.Fill:
        r = !!this.prog?.fill;
        break;
      case Cond.NotFill:
        r = !this.prog?.fill;
        break;
      case Cond.First:
        r = loop === 0;
        break;
      case Cond.NotFirst:
        r = loop > 0;
        break;
      case Cond.Pre:
        return this.lastCond[k] === 1;
      case Cond.NotPre:
        return this.lastCond[k] === 0;
      case Cond.Nei:
        return k > 0 && pat.tracks.length > 0 && this.lastCond[k - 1] === 1;
      case Cond.NotNei:
        return !(k > 0 && this.lastCond[k - 1] === 1);
      default:
        return true;
    }
    this.lastCond[k] = r ? 1 : 0;
    return r;
  }

  private fire(pat: SeqPattern, k: number, tr: SeqTrack, s: number, st: SeqStep, t: number, d: number, sink: SeqSink): void {
    if (!this.cond(pat, k, tr, s, st) || tr.mute) return;
    const b = this.blk;
    const f = b.frame(t);
    const owner = this.owner + k;
    // Locks first, so a note starts with its sound.
    const lanes = tr.lanes;
    for (let l = 0; l < lanes.length && l < MAX_LANES; l++) {
      let v = NaN;
      for (let j = 0; j < st.locks.length; j++) if (st.locks[j].lane === l) v = st.locks[j].value;
      if (v === v) {
        sink.lock(owner, lanes[l], f, v);
        this.locked[k] |= 1 << l;
      } else if (this.locked[k] & (1 << l)) {
        sink.unlock(owner, lanes[l], f);
        this.locked[k] &= ~(1 << l);
      }
    }
    this.played[k]++;
    if (st.trig !== Trig.Note || tr.slot < 0) return;
    // LFOs restart or take their value at a note trig.
    for (let j = 0; j < tr.lfos.length && j < MAX_LFOS; j++) {
      const lf = tr.lfos[j];
      const x = k * MAX_LFOS + j;
      if (lf.mode === LfoMode.Hold) this.lfoHeld[x] = this.lfoValue(lf, x, t, d);
      this.lfoTrig[x] = t;
    }
    const slot = tr.slot;
    const base = k * MAX_NOTES;
    const legato = this.heldLegato[k] === 1;
    const nn = Math.min(st.notes.length, MAX_NOTES);
    // Notes held from the last trig end now: before the new notes, or after them for a slide.
    if (!legato) this.release(k, t, -1, sink);
    const hits = st.retrig > 1 ? Math.max(1, Math.round((st.gate > 0 ? st.gate : 1) * st.retrig)) : 1;
    const hold = st.gate === -1 || st.slide;
    const dt = st.retrig > 1 ? d / st.retrig : 0;
    const vel = clampVel(st.vel);
    for (let j = 0; j < nn; j++) {
      const note = clampNote(st.notes[j] + tr.transpose);
      // A slide onto the same note is a tie: it sounds on.
      if (legato && this.isHeld(k, slot, note)) {
        if (!hold && hits === 1) this.offs.schedule(slot, note, t + st.gate * d);
        continue;
      }
      const offT = hold && hits === 1 ? Infinity : t + (hits > 1 ? dt / 2 : st.gate * d);
      this.offs.on(sink, b, slot, note, vel, t, offT);
    }
    if (legato) this.release(k, t, slot, sink, st, tr.transpose);
    this.heldN[k] = 0;
    this.heldLegato[k] = 0;
    if (hold && hits === 1) {
      for (let j = 0; j < nn; j++) {
        this.heldSlot[base + j] = slot;
        this.heldNote[base + j] = clampNote(st.notes[j] + tr.transpose);
      }
      this.heldN[k] = nn;
      this.heldLegato[k] = st.slide ? 1 : 0;
    }
    if (hits > 1) {
      this.rtLeft[k] = hits - 1;
      this.rtIdx[k] = 1;
      this.rtNext[k] = t + dt;
      this.rtDt[k] = dt;
      this.rtStep[k] = st;
      this.rtSlot[k] = slot;
    } else this.rtLeft[k] = 0;
    void tr;
  }

  private isHeld(k: number, slot: number, note: number): boolean {
    const base = k * MAX_NOTES;
    for (let j = 0; j < this.heldN[k]; j++) if (this.heldSlot[base + j] === slot && this.heldNote[base + j] === note) return true;
    return false;
  }

  /** End track k's held notes at t (with `keep`, those `keep`'s notes on `keepSlot` tie on). */
  private release(k: number, t: number, keepSlot: number, sink: SeqSink, keep?: SeqStep, transpose = 0): void {
    const base = k * MAX_NOTES;
    for (let j = 0; j < this.heldN[k]; j++) {
      const slot = this.heldSlot[base + j];
      const note = this.heldNote[base + j];
      let tied = false;
      if (keep && slot === keepSlot) for (let i = 0; i < keep.notes.length && i < MAX_NOTES; i++) if (clampNote(keep.notes[i] + transpose) === note) tied = true;
      if (!tied) this.offs.endNow(sink, this.blk, slot, note, t);
    }
    if (!keep) this.heldN[k] = 0;
  }

  /** Track k's retrig hits before beat `until`. */
  private retrigUntil(k: number, until: number, sink: SeqSink): void {
    while (this.rtLeft[k] > 0 && this.rtNext[k] < until) {
      const st = this.rtStep[k]!;
      const t = this.rtNext[k];
      const hits = this.rtLeft[k] + this.rtIdx[k];
      const fade = hits > 1 ? (st.retrigFade * this.rtIdx[k]) / (hits - 1) : 0;
      const vel = clampVel(st.vel * (1 + fade));
      const tr = this.prog!.patterns[this.cur].tracks[k];
      for (let j = 0; j < st.notes.length && j < MAX_NOTES; j++)
        this.offs.on(sink, this.blk, this.rtSlot[k], clampNote(st.notes[j] + (tr?.transpose ?? 0)), vel, t, t + this.rtDt[k] / 2);
      this.rtIdx[k]++;
      this.rtLeft[k]--;
      this.rtNext[k] = t + this.rtDt[k];
    }
  }

  private retrigs(hi: number, sink: SeqSink): void {
    for (let k = 0; k < MAX_TRACKS; k++) if (this.rtLeft[k] > 0) this.retrigUntil(k, hi + EPS, sink);
  }

  private lfoValue(lf: SeqLfo, x: number, t: number, d: number): number {
    const len = Math.max(1e-6, lf.rate * d);
    let pos: number;
    if (lf.mode === LfoMode.Free) pos = (t - this.p0) / len + lf.phase;
    else {
      const since = this.lfoTrig[x] === -Infinity ? t - this.p0 : t - this.lfoTrig[x];
      pos = since / len + lf.phase;
      if (lf.mode === LfoMode.One && since / len >= 1) pos = 1 + lf.phase - 1e-9;
    }
    const cycle = Math.floor(pos);
    return lfoWave(lf.wave, pos - cycle, (this.prog?.seed ?? 0) + x * 7919, cycle);
  }

  private lfos(pat: SeqPattern, b0: number, sink: SeqSink): void {
    for (let k = 0; k < pat.tracks.length && k < MAX_TRACKS; k++) {
      const tr = pat.tracks[k];
      const d = stepBeats(tr.speed);
      for (let j = 0; j < tr.lfos.length && j < MAX_LFOS; j++) {
        const lf = tr.lfos[j];
        const x = k * MAX_LFOS + j;
        const v = lf.mode === LfoMode.Hold ? (this.lfoTrig[x] === -Infinity ? 0 : this.lfoHeld[x]) : this.lfoValue(lf, x, b0, d);
        sink.mod(lf.dest, v * lf.depth * (lf.dest.max - lf.dest.min));
      }
    }
  }
}

const clampVel = (v: number) => (v < 1 ? 1 : v > 127 ? 127 : Math.round(v));
const clampNote = (n: number) => (n < 0 ? 0 : n > 127 ? 127 : n);

/** Whether a track has a step that plays a note (no closure: the audio thread calls it). */
function hasNote(tr: SeqTrack): boolean {
  const st = tr.steps;
  for (let i = 0; i < st.length; i++) {
    const s = st[i];
    if (s && s.trig !== Trig.Lock && s.notes.length > 0) return true;
  }
  return false;
}
