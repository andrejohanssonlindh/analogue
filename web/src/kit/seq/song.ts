// DK14.3 (D-202): a song arranger in the desk host. A song is sections (what changes at a
// section's first beat: values, cables, data blocks, mutes, pattern cues, actions, program
// changes, tempo; ramps over it) played through a list of entries (a section × repeats and
// what follows). In LIVE the playing section loops and launches start others on a quantized
// beat. The page compiles every section into host operations ahead, so a change lands on
// the frame of its beat. Instrument-neutral; nothing made in block().

import { Block, type SeqSink } from "./notes";

/** What a section does at its start, to `slot`. */
export const enum SongOp {
  /** a = parameter, b = value: the control's value for good (its base under a lock). */
  Set = 0,
  /** a = input jack, b = output jack (−1 none). */
  Cable = 1,
  /** a = data block, `values` its contents. */
  Data = 2,
  /** b = 1 mute the engine's output, 0 let it sound. */
  Mute = 3,
  /** a = pattern: a pattern sequencer in `slot` starts it from its first step. */
  Cue = 4,
  /** a = parameter: an action control pressed. */
  Action = 5,
  /** a = program number: a MIDI program change (outside gear). */
  Program = 6,
}

export interface SongStep {
  op: SongOp;
  slot: number;
  a: number;
  b: number;
  values?: Float32Array;
}

/** A control moved over the section from its start: `from` to `to` over `beats`, shaped by
 * `curve` (0 straight; > 0 slow then fast; < 0 fast then slow). */
export interface SongRamp {
  slot: number;
  param: number;
  from: number;
  to: number;
  beats: number;
  curve: number;
}

export interface SongSection {
  /** Its length in beats (bars × beats a bar). */
  beats: number;
  ops: SongStep[];
  ramps: SongRamp[];
  /** The tempo at its start (0 keeps the tempo), and a tempo it moves to over `tempoBeats`
   * (0 none). */
  tempo: number;
  tempoTo: number;
  tempoBeats: number;
}

/** After an entry's last repeat: the next entry, stop, or another entry. */
export const NEXT = -1;
export const STOP = -2;

export interface SongEntry {
  section: number;
  repeats: number;
  /** NEXT, STOP or an entry's index. */
  next: number;
  /** A go-to taken only the first time (a verse played twice, then on). */
  once: boolean;
}

export interface SongProgram {
  sections: SongSection[];
  entries: SongEntry[];
  /** LIVE: the playing section loops until another is launched (no entries). */
  live: boolean;
  /** SONG: the entry START plays first; LIVE: the section START plays. */
  start: number;
  /** SONG: after the last entry, the first again (else the transport stops). */
  loop: boolean;
  /** Launches and jumps wait for: a beat multiple from the section's start (> 0), the
   * playing section's end (−1) or nothing (0: the next block). */
  quantize: number;
}

/** Entries, sections and ramps a song may have. */
export const MAX_ENTRIES = 256;
export const MAX_SECTIONS = 64;
export const MAX_RAMPS = 32;

/** Where a playing song is in a new program (its indices; −1: removed), and the entry it goes
 * on with when its playing entry was removed (LIVE: the section). DK14.9. */
export interface SongPlace {
  section: number;
  entry: number;
  next: number;
}
const EPS = 1e-9;

const shape = (x: number, curve: number) => (curve === 0 ? x : Math.pow(x, Math.pow(2, curve)));

/** A song arranger: block() runs it on the desk transport. */
export class SongSeq {
  private prog: SongProgram | undefined;
  private readonly blk = new Block();
  private starts = -1;
  private wasRunning = false;
  /** Stopped at a STOP or the song's end: nothing more until the next START. */
  private done = false;
  /** The playing entry (−1: none, LIVE), its repeat and section. */
  entry = -1;
  rep = 0;
  section = -1;
  /** The beat this pass of the section started, and the section itself (ramps run from it). */
  private s0 = 0;
  private secStart = 0;
  /** A launch (section) or jump (entry) waiting for its beat; −1 none. */
  private pendSection = -1;
  private pendEntry = -1;
  /** Sections asked to apply at once (while stopped, to hear one): −1 none. */
  private applyNow = -1;
  /** Entries whose once-only go-to was taken. */
  private readonly taken = new Uint8Array(MAX_ENTRIES);
  /** Ramps' last written values (none NaN). */
  private readonly rampLast = new Float64Array(MAX_RAMPS).fill(NaN);
  /** The playing section or entry was removed by an edit: the pass ends after `goneBeats`,
   * then `goneNext` plays. */
  private gone = false;
  private goneBeats = 0;
  private goneNext = 0;
  /** Sections started so far (a repeat is not a start), and passes (each repeat too). */
  started = 0;
  passes = 0;
  /** The beat into the playing pass and the tempo it asked for last (0 none). */
  beat = 0;
  bpm = 0;
  /** The tempo the playing section's tempo ramp starts from: its own, or the one it began at. */
  private tempoFrom = 0;

  constructor(private readonly rate: number) {}

  get running(): boolean {
    return this.wasRunning && !this.done;
  }

  /** A new program (between blocks): the play state stays, at `place` in the new song when
   * given (an edit while playing), else clamped to it. A removed playing section or entry
   * ends its pass at its old length, then the song goes on with `place.next`. */
  setProgram(p: SongProgram, place?: SongPlace): void {
    const old = this.prog;
    this.prog = p;
    if (place && old && this.section >= 0 && !this.gone) {
      const was = old.sections[this.section];
      const lost = place.section < 0 || (!p.live && this.entry >= 0 && place.entry < 0);
      this.section = place.section;
      this.entry = p.live ? -1 : place.entry;
      if (lost) {
        this.gone = true;
        this.goneBeats = was ? was.beats : 0;
        this.goneNext = place.next;
      }
      return;
    }
    if (this.section >= p.sections.length) this.section = -1;
    if (this.entry >= p.entries.length) this.entry = -1;
    if (p.live) this.entry = -1;
  }

  /** LIVE: start section `s` on the next quantized beat (or at once while stopped). */
  launch(s: number): void {
    this.pendSection = s;
    this.pendEntry = -1;
    if (!this.wasRunning) this.applyNow = s;
  }

  /** SONG: go to entry `e` on the next quantized beat; while stopped, START plays from it. */
  jump(e: number): void {
    this.pendEntry = e;
    this.pendSection = -1;
  }

  /** Apply section `s` at once (stopped: to hear it). */
  apply(s: number): void {
    this.applyNow = s;
  }

  block(b0: number, bpm: number, frames: number, running: boolean, starts: number, sink: SeqSink): void {
    const p = this.prog;
    const b = this.blk;
    b.set(b0, bpm, this.rate, frames);
    if (!p) return;
    if (this.applyNow >= 0) {
      const s = this.applyNow;
      this.applyNow = -1;
      if (s < p.sections.length) {
        if (!running) {
          this.section = s;
          this.secStart = this.s0 = b0;
        }
        this.ops(p.sections[s], 0, sink);
        this.started++;
      }
    }
    if (!running) {
      this.wasRunning = false;
      return;
    }
    if (starts !== this.starts) {
      this.starts = starts;
      this.done = false;
      this.taken.fill(0);
      this.begin(p, b0, sink);
    }
    this.wasRunning = true;
    if (this.done || (this.section < 0 && !this.gone)) return;
    for (let guard = 0; guard < 64; guard++) {
      const beats = this.gone ? this.goneBeats : p.sections[this.section].beats;
      const end = this.s0 + Math.max(beats, EPS);
      const at = this.pendingAt(p, end, b.b0);
      const t = at < end ? at : end;
      if (t > b.hi + EPS) break;
      this.advance(p, t, at < end || (at === end && this.pending), sink);
      if (this.done) return;
    }
    this.ramps(p, b, sink);
    this.beat = Math.max(0, b.hi - this.s0);
  }

  private get pending(): boolean {
    return this.pendSection >= 0 || this.pendEntry >= 0;
  }

  /** The beat a waiting launch or jump starts on (Infinity: none). */
  private pendingAt(p: SongProgram, end: number, b0: number): number {
    if (!this.pending) return Infinity;
    const q = p.quantize;
    if (q < 0) return end;
    if (q === 0) return b0;
    const n = Math.ceil((b0 - this.s0) / q - EPS);
    const t = this.s0 + Math.max(0, n) * q;
    return t < b0 ? b0 : t;
  }

  /** START: the first entry (or the one jumped to) from `b0`. */
  private begin(p: SongProgram, b0: number, sink: SeqSink): void {
    this.gone = false;
    if (p.live) {
      const s = this.pendSection >= 0 ? this.pendSection : p.start;
      this.pendSection = this.pendEntry = -1;
      this.entry = -1;
      this.enter(p, s, b0, sink);
      return;
    }
    const e = this.pendEntry >= 0 ? this.pendEntry : p.start;
    this.pendSection = this.pendEntry = -1;
    if (e < 0 || e >= p.entries.length) {
      this.section = -1;
      return;
    }
    this.entry = e;
    this.enter(p, p.entries[e].section, b0, sink);
  }

  /** The song ends at beat `t`: the desk stops. */
  private finish(t: number, sink: SeqSink): void {
    this.done = true;
    this.section = -1;
    sink.stop?.(this.blk.frame(t));
  }

  /** Section `s` starts at beat `t`: its operations on that frame. */
  private enter(p: SongProgram, s: number, t: number, sink: SeqSink): void {
    if (s < 0 || s >= p.sections.length) {
      this.section = -1;
      return;
    }
    this.section = s;
    this.rep = 0;
    this.secStart = this.s0 = t;
    this.rampLast.fill(NaN);
    const sec = p.sections[s];
    this.ops(sec, this.blk.frame(t), sink);
    this.tempoFrom = sec.tempo > 0 ? sec.tempo : (60 * this.rate) / this.blk.fpb;
    if (sec.tempo > 0) {
      this.bpm = sec.tempo;
      sink.tempo?.(sec.tempo);
    }
    this.started++;
    this.passes++;
  }

  /** The pass ending (or a launch due) at `t`: what plays next. */
  private advance(p: SongProgram, t: number, launch: boolean, sink: SeqSink): void {
    if (this.gone && !launch) {
      this.gone = false;
      const n = this.goneNext;
      if (p.live) {
        if (n >= 0 && n < p.sections.length) this.enter(p, n, t, sink);
        else this.finish(t, sink);
        return;
      }
      const e = n < p.entries.length ? n : p.loop && p.entries.length > 0 ? 0 : -1;
      if (e < 0) {
        this.finish(t, sink);
        return;
      }
      this.entry = e;
      this.enter(p, p.entries[e].section, t, sink);
      return;
    }
    this.gone = false;
    if (launch) {
      const s = this.pendSection;
      const e = this.pendEntry;
      this.pendSection = this.pendEntry = -1;
      if (e >= 0 && e < p.entries.length && !p.live) {
        this.entry = e;
        this.enter(p, p.entries[e].section, t, sink);
      } else if (s >= 0) {
        this.entry = -1;
        this.enter(p, s, t, sink);
      }
      return;
    }
    if (p.live || this.entry < 0) {
      this.repeat(t);
      return;
    }
    const en = p.entries[this.entry];
    if (this.rep + 1 < Math.max(1, en.repeats)) {
      this.repeat(t);
      return;
    }
    let n = en.next;
    if (n >= 0 && en.once) {
      if (this.taken[this.entry]) n = NEXT;
      else this.taken[this.entry] = 1;
    }
    if (n === NEXT) n = this.entry + 1 < p.entries.length ? this.entry + 1 : p.loop ? 0 : STOP;
    if (n === STOP || n >= p.entries.length) {
      this.finish(t, sink);
      return;
    }
    const same = n === this.entry;
    this.entry = n;
    // An entry going to itself plays its section on without starting it again.
    if (same) {
      this.rep = -1;
      this.repeat(t);
    } else this.enter(p, p.entries[n].section, t, sink);
  }

  private repeat(t: number): void {
    this.rep++;
    this.s0 = t;
    this.passes++;
  }

  private ops(sec: SongSection, f: number, sink: SeqSink): void {
    for (let i = 0; i < sec.ops.length; i++) {
      const o = sec.ops[i];
      switch (o.op) {
        case SongOp.Set:
          sink.set?.(o.slot, f, o.a, o.b);
          break;
        case SongOp.Cable:
          sink.cable?.(o.slot, f, o.a, o.b);
          break;
        case SongOp.Data:
          if (o.values) sink.data?.(o.slot, f, o.a, o.values);
          break;
        case SongOp.Mute:
          sink.mute?.(o.slot, f, o.b !== 0);
          break;
        case SongOp.Cue:
          sink.cue?.(o.slot, f, o.a);
          break;
        case SongOp.Action:
          sink.action?.(o.slot, f, o.a);
          break;
        case SongOp.Program:
          sink.program?.(o.slot, f, o.a & 127);
          break;
      }
    }
  }

  /** The playing section's ramps and tempo ramp, at the block's start. */
  private ramps(p: SongProgram, b: Block, sink: SeqSink): void {
    if (this.section < 0) return;
    const sec = p.sections[this.section];
    const into = b.b0 - this.secStart;
    if (into < 0) return;
    for (let i = 0; i < sec.ramps.length && i < MAX_RAMPS; i++) {
      const r = sec.ramps[i];
      const x = r.beats > 0 ? Math.min(1, into / r.beats) : 1;
      const v = r.from + (r.to - r.from) * shape(x, r.curve);
      if (v === this.rampLast[i]) continue;
      this.rampLast[i] = v;
      sink.set?.(r.slot, 0, r.param, v);
    }
    if (sec.tempoTo > 0 && this.tempoFrom > 0) {
      const x = sec.tempoBeats > 0 ? Math.min(1, into / sec.tempoBeats) : 1;
      const bpm = this.tempoFrom + (sec.tempoTo - this.tempoFrom) * x;
      if (bpm !== this.bpm) {
        this.bpm = bpm;
        sink.tempo?.(bpm);
      }
    }
  }
}
