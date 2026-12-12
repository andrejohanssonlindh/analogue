// P10.4: one place where every note source (MIDI, computer keyboard, on-screen keyboard)
// meets the engine. A key held by two sources sounds once and is released when the last
// source lets go.

export interface NoteSink {
  noteOn(note: number, velocity: number): void;
  noteOff(note: number): void;
  set(id: string, value: number | boolean): void;
  /** MIDI real-time bytes, for instruments that follow MIDI clock. */
  realtime?(status: number): void;
  /** Other MIDI channel messages (channel nibble 0) and song position (J4). */
  midi?(status: number, d1: number, d2: number): void;
}

export type Source = "midi" | "keyboard" | "screen";

export class NoteRouter {
  private readonly holders = new Map<number, Set<Source>>();
  private sink?: NoteSink;
  private readonly listeners = new Set<(held: number[]) => void>();

  /** Attach the engine (notes played before this are dropped). */
  attach(sink: NoteSink | undefined): void {
    this.sink = sink;
  }

  on(note: number, velocity: number, source: Source): void {
    if (note < 0 || note > 127) return;
    let h = this.holders.get(note);
    if (!h) {
      h = new Set();
      this.holders.set(note, h);
    }
    const first = h.size === 0;
    h.add(source);
    if (first) this.sink?.noteOn(note, Math.max(1, Math.min(127, velocity)));
    if (first) this.changed();
  }

  off(note: number, source: Source): void {
    const h = this.holders.get(note);
    if (!h || !h.delete(source)) return;
    if (h.size === 0) {
      this.holders.delete(note);
      this.sink?.noteOff(note);
      this.changed();
    }
  }

  /** Release every note held by `source` (all sources if omitted). */
  allOff(source?: Source): void {
    for (const [note, h] of [...this.holders]) {
      for (const s of [...h]) if (!source || s === source) this.off(note, s);
    }
  }

  control(id: string, value: number | boolean): void {
    this.sink?.set(id, value);
  }

  /** A channel message or song position, for the engine (J4). */
  message(status: number, d1: number, d2: number): void {
    this.sink?.midi?.(status, d1, d2);
  }

  /** A MIDI real-time byte (clock, start, continue, stop) for the engine. */
  realtime(status: number): void {
    this.sink?.realtime?.(status);
  }

  held(): number[] {
    return [...this.holders.keys()].sort((a, b) => a - b);
  }

  subscribe(f: (held: number[]) => void): () => void {
    this.listeners.add(f);
    return () => this.listeners.delete(f);
  }

  private changed(): void {
    const h = this.held();
    for (const f of this.listeners) f(h);
  }
}
