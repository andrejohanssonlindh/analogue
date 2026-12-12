// K5.4: Web MIDI out of an instrument's hits. The engine reports each voice trigger as
// indicators: a hit counter, the pitch in volts (1 V/oct, 0 V = middle C, note 60) and
// the hit's velocity (0..1). `NoteOut` turns a change of the counter into MIDI: a
// note-off for the note still sounding, then a note-on (velocity 0 sends none).
// Only hits while the sequencer runs are sent. A note lasts until the next hit or the
// stop. Hits while it is stopped (play mode, TRIGGER) are not sent: a play-mode note from
// MIDI in would otherwise go straight back to the device and could loop through a
// soft-thru. Indicators arrive at most 60 times a second, so faster hits are thinned to
// the latest, and timing follows the indicator reports (D-073). While MIDI out is off
// nothing is sent or tracked.

export type MidiMessage = [number, number, number];

/** Pure translation of hit reports into MIDI messages (exported for tests). */
export class NoteOut {
  private hits?: number;
  /** The sounding note and the channel it was sent on. */
  private sounding?: { note: number; status: number };
  /** MIDI channel 1-16 for new notes. */
  channel = 1;

  /** One indicator report: the hit count, pitch (V) and velocity (0..1). `emit` false:
   * follow the count without making notes (MIDI out off). */
  update(hits: number, pitchV: number, velocity: number, emit = true): MidiMessage[] {
    const fresh = this.hits !== undefined && hits !== this.hits;
    this.hits = hits;
    if (!fresh || !emit) return [];
    const out = this.stop();
    const note = Math.round(60 + 12 * pitchV);
    const vel = Math.round(Math.min(1, Math.max(0, velocity)) * 127);
    if (vel > 0 && note >= 0 && note <= 127) {
      const ch = this.channel - 1;
      out.push([0x90 | ch, note, vel]);
      this.sounding = { note, status: 0x80 | ch };
    }
    return out;
  }

  /** The note-off for the sounding note (on the channel it was sent on), if any. */
  stop(): MidiMessage[] {
    if (!this.sounding) return [];
    const m: MidiMessage = [this.sounding.status, this.sounding.note, 0];
    this.sounding = undefined;
    return [m];
  }
}

/** Sends to the chosen MIDI output (`port`, by name), or to every output, while enabled. */
export class MidiOutput {
  private access?: MIDIAccess;
  /** Output name to send to; "" = every output. */
  port = "";
  readonly notes = new NoteOut();
  private on = false;

  get enabled(): boolean {
    return this.on;
  }

  /** Turning it off ends the sounding note first. */
  set enabled(v: boolean) {
    if (!v) this.silence();
    this.on = v;
  }

  /** MIDI channel (1-16) for new notes; a sounding note ends on its own channel. */
  set channel(ch: number) {
    this.notes.channel = ch;
  }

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

  /** Feed one indicator report (see NoteOut.update); sent only while `running`. */
  hit(hits: number, pitchV: number, velocity: number, running: boolean): void {
    this.send(this.notes.update(hits, pitchV, velocity, this.on && running));
  }

  /** Note-off for the sounding note (stop, page hidden, MIDI out turned off). */
  silence(): void {
    this.send(this.notes.stop());
  }

  private send(messages: MidiMessage[]): void {
    if (!this.access) return;
    for (const o of this.access.outputs.values()) {
      if (this.port && (o.name ?? o.id) !== this.port) continue;
      for (const m of messages) o.send(m);
    }
  }
}
