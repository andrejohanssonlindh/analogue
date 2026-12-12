// K5.4: Web MIDI out of an instrument's hits. The engine reports each voice trigger as
// indicators: a hit counter, the pitch in volts (1 V/oct, 0 V = middle C, note 60) and
// the hit's velocity (0..1). `NoteOut` turns a change of the counter into MIDI: a
// note-off for the note still sounding, then a note-on (velocity 0 sends none). Each
// note lasts until the next hit or until stop(). Indicators arrive at most 60 times a
// second, so faster hits are thinned to the latest; timing follows the indicator
// reports (D-073).

export type MidiMessage = [number, number, number];

/** Pure translation of hit reports into MIDI messages (exported for tests). */
export class NoteOut {
  private hits?: number;
  private sounding?: number;
  /** MIDI channel 1-16. */
  channel = 1;

  /** One indicator report: the hit count, pitch (V) and velocity (0..1). */
  update(hits: number, pitchV: number, velocity: number): MidiMessage[] {
    const first = this.hits === undefined;
    if (first || hits === this.hits) {
      this.hits = hits;
      return [];
    }
    this.hits = hits;
    const out = this.stop();
    const note = Math.round(60 + 12 * pitchV);
    const vel = Math.round(Math.min(1, Math.max(0, velocity)) * 127);
    if (vel > 0 && note >= 0 && note <= 127) {
      out.push([0x90 | (this.channel - 1), note, vel]);
      this.sounding = note;
    }
    return out;
  }

  /** The note-off for the sounding note, if any. */
  stop(): MidiMessage[] {
    if (this.sounding === undefined) return [];
    const m: MidiMessage = [0x80 | (this.channel - 1), this.sounding, 0];
    this.sounding = undefined;
    return [m];
  }
}

/** Sends to every MIDI output while enabled. */
export class MidiOutput {
  private access?: MIDIAccess;
  readonly notes = new NoteOut();
  enabled = false;

  async start(): Promise<string[]> {
    if (typeof navigator.requestMIDIAccess !== "function") return [];
    try {
      this.access = await navigator.requestMIDIAccess({ sysex: false });
    } catch {
      return [];
    }
    return this.outputs();
  }

  outputs(): string[] {
    return this.access ? [...this.access.outputs.values()].map((o) => o.name ?? o.id) : [];
  }

  /** Feed one indicator report (see NoteOut.update). */
  hit(hits: number, pitchV: number, velocity: number): void {
    const m = this.notes.update(hits, pitchV, velocity);
    if (this.enabled) this.send(m);
  }

  /** Note-off for the sounding note (stop, or MIDI out turned off). */
  silence(): void {
    this.send(this.notes.stop());
  }

  private send(messages: MidiMessage[]): void {
    if (!this.access) return;
    for (const o of this.access.outputs.values()) for (const m of messages) o.send(m);
  }
}
