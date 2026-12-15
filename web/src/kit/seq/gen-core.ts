// DK11.1 (D-183): a generator in the desk host, on its own MessagePort like a
// step sequencer: the page posts its program and the notes played into it; it posts what it
// plays about 30 times a second. Notes from another sequencer aimed at it come through the
// host (input()). Instrument-neutral.

import { GEN_MAX_LENGTH, GenSeq, type GenProgram } from "./gen";
import { AIM_SLOTS, type HostSeq } from "./core";
import type { SeqSink } from "./notes";

export type GenCommand =
  | { type: "program"; program: GenProgram }
  /** A note in (velocity 0: let go), from the page's keys or MIDI. */
  | { type: "input"; note: number; vel: number }
  /** CHAIN forgets what it learnt. */
  | { type: "forget" }
  | { type: "ping" };

export interface GenReport {
  type: "gen";
  running: boolean;
  /** The loop step playing (−1 none). */
  step: number;
  /** The note last played on each loop step (−1 a rest). */
  recent: number[];
  /** Notes played since the item started (tests). */
  played: number;
  /** CHAIN: intervals learnt; ARP: notes held. */
  learnt: number;
  held: number;
}

const REPORT_SECONDS = 1 / 30;

export class GenCore implements HostSeq {
  readonly aims = new Uint8Array(AIM_SLOTS);
  private readonly gen: GenSeq;
  private pending: GenProgram | undefined;
  private forgetNow = false;
  private reportFrames = 0;
  private readonly report: GenReport;
  private lastStep = -2;
  private lastPlayed = -1;
  private lastLearnt = -1;
  private lastHeld = -1;

  constructor(
    private readonly port: MessagePort,
    private readonly rate: number,
  ) {
    this.gen = new GenSeq(rate);
    this.report = { type: "gen", running: false, step: -1, recent: Array(GEN_MAX_LENGTH).fill(-1), played: 0, learnt: 0, held: 0 };
    this.port.onmessage = (e: MessageEvent<GenCommand>) => this.command(e.data);
    this.port.postMessage({ type: "ready" });
  }

  private command(c: GenCommand): void {
    switch (c.type) {
      case "program":
        this.pending = c.program;
        this.aims.fill(0);
        if (c.program.slot >= 0 && c.program.slot < AIM_SLOTS) this.aims[c.program.slot] = 1;
        break;
      case "input":
        this.gen.input(c.note, c.vel);
        break;
      case "forget":
        this.forgetNow = true;
        break;
      case "ping":
        this.port.postMessage({ type: "pong" });
        break;
    }
  }

  /** A note from another sequencer, at beat `t`. */
  input(note: number, vel: number, t: number): void {
    this.gen.input(note, vel, t);
  }

  block(b0: number, bpm: number, frames: number, running: boolean, starts: number, sink: SeqSink): void {
    if (this.pending) {
      this.gen.setProgram(this.pending, sink);
      this.pending = undefined;
    }
    if (this.forgetNow) {
      this.gen.forget();
      this.forgetNow = false;
    }
    this.gen.block(b0, bpm, frames, running, starts, sink);
    this.reportFrames += frames;
    if (this.reportFrames >= this.rate * REPORT_SECONDS) {
      this.reportFrames = 0;
      const g = this.gen;
      const r = this.report;
      const moved = g.running !== r.running || g.step !== this.lastStep || g.notesPlayed !== this.lastPlayed || g.learntCount !== this.lastLearnt || g.heldCount !== this.lastHeld;
      if (!moved) return;
      r.running = g.running;
      r.step = this.lastStep = g.step;
      r.played = this.lastPlayed = g.notesPlayed;
      r.learnt = this.lastLearnt = g.learntCount;
      r.held = this.lastHeld = g.heldCount;
      for (let k = 0; k < GEN_MAX_LENGTH; k++) r.recent[k] = g.recent[k];
      this.port.postMessage(r);
    }
  }

  dispose(sink: SeqSink): void {
    this.gen.silence(sink);
    this.port.close();
  }
}
