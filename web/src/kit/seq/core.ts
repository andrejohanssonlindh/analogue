// DK10.2 (D-182): a sequencer in the desk host, with its own MessagePort (the host's port
// answers commands in order, so positions cannot go there). The page posts programs; the
// sequencer posts where it plays about 30 times a second. Instrument-neutral.

import { StepSeq } from "./engine";
import type { SeqProgram } from "./model";
import type { SeqSink } from "./notes";

/** The kinds of sequencer the host can run: a step sequencer, a generator (gen-core.ts),
 * a step-order clock (timer-core.ts), a song arranger (song-core.ts). */
export type SeqKind = "step" | "gen" | "timer" | "song";

/** Host slots a sequencer can aim at (engines and sequencers both number below this). */
export const AIM_SLOTS = 64;

/** What the host runs each block, whatever the kind. */
export interface HostSeq {
  /** 1 for each slot its program sends notes to (the host runs a sequencer before the
   * sequencers it plays, DK11.6). */
  readonly aims: Uint8Array;
  block(b0: number, bpm: number, frames: number, running: boolean, starts: number, sink: SeqSink): void;
  /** A note from another sequencer aimed at this one (velocity 0: let go), at beat `t`. */
  input(note: number, vel: number, t: number): void;
  /** Start pattern `pattern` from its first step at beat `t` (a pattern sequencer; DK14.2). */
  cue?(pattern: number, t: number): void;
  dispose(sink: SeqSink): void;
}

export type SeqCommand =
  | { type: "program"; program: SeqProgram }
  /** FILL on or off (also in the program; this is quicker to send while it is held). */
  | { type: "fill"; on: boolean }
  /** Answered with a "pong" once the commands before it are taken (tests, scenes). */
  | { type: "ping" };

export interface SeqReport {
  type: "pos";
  running: boolean;
  playing: number;
  queued: number;
  /** Each track's step (−1 none). */
  steps: number[];
  /** Trigs played by each track so far. */
  played: number[];
}

const REPORT_SECONDS = 1 / 30;

export class SeqCore implements HostSeq {
  readonly aims = new Uint8Array(AIM_SLOTS);
  private readonly seq: StepSeq;
  private pendingProgram: SeqProgram | undefined;
  private reportFrames = 0;
  private readonly report: SeqReport;
  private lastRunning = false;
  private lastPlaying = -1;
  private lastQueued = -1;

  constructor(
    readonly kind: SeqKind,
    private readonly port: MessagePort,
    private readonly rate: number,
    owner: number,
  ) {
    this.seq = new StepSeq(rate, owner);
    this.report = { type: "pos", running: false, playing: 0, queued: 0, steps: Array(this.seq.position.length).fill(-1), played: Array(this.seq.played.length).fill(0) };
    this.port.onmessage = (e: MessageEvent<SeqCommand>) => this.command(e.data);
    this.port.postMessage({ type: "ready" });
  }

  private command(c: SeqCommand): void {
    switch (c.type) {
      case "program":
        // Taken at the next block, where the sink is at hand.
        this.pendingProgram = c.program;
        this.aims.fill(0);
        for (const pt of c.program.patterns) for (const t of pt.tracks) if (t.slot >= 0 && t.slot < AIM_SLOTS) this.aims[t.slot] = 1;
        break;
      case "fill":
        if (this.pendingProgram) this.pendingProgram.fill = c.on;
        else this.fill = c.on;
        break;
      case "ping":
        this.port.postMessage({ type: "pong" });
        break;
    }
  }

  private fill: boolean | undefined;

  /** A step sequencer takes no notes in the host. */
  input(): void {}

  cue(pattern: number, t: number): void {
    this.seq.cue(pattern, t);
  }

  block(b0: number, bpm: number, frames: number, running: boolean, starts: number, sink: SeqSink): void {
    if (this.pendingProgram) {
      this.seq.setProgram(this.pendingProgram, sink);
      this.pendingProgram = undefined;
    }
    if (this.fill !== undefined) {
      this.seq.setFill(this.fill);
      this.fill = undefined;
    }
    this.seq.block(b0, bpm, frames, running, starts, sink);
    this.reportFrames += frames;
    if (this.reportFrames >= this.rate * REPORT_SECONDS) {
      this.reportFrames = 0;
      const r = this.report;
      let moved = this.seq.running !== this.lastRunning || this.seq.playing !== this.lastPlaying || this.seq.queued !== this.lastQueued;
      r.running = this.lastRunning = this.seq.running;
      r.playing = this.lastPlaying = this.seq.playing;
      r.queued = this.lastQueued = this.seq.queued;
      for (let k = 0; k < r.steps.length; k++) {
        if (r.steps[k] !== this.seq.position[k] || r.played[k] !== this.seq.played[k]) moved = true;
        r.steps[k] = this.seq.position[k];
        r.played[k] = this.seq.played[k];
      }
      // Only when something moved (a stopped sequencer is quiet).
      if (moved) this.port.postMessage(r);
    }
  }

  /** The item left: its notes end and its locks let go. */
  dispose(sink: SeqSink): void {
    this.seq.silence(sink);
    this.port.close();
  }
}
