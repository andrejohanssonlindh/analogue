// P10.4: Web MIDI input (Chromium-based browsers; others fall back to the keyboards).
// Notes (note-on velocity 0 = note-off), pitch bend → PITCH wheel (−1..1), CC1 → MOD
// wheel (0..1), CC64 → release footswitch, CC120/123 → all notes off. Channel filter:
// 0 = omni, else 1–16 (global setting, D-041). Clock, start, continue and stop (system
// real-time, no channel) go to the engine; instruments that do not follow MIDI clock
// ignore them. Every channel message other than notes (pressure, CC, program change,
// pitch bend) and song position also go to the engine as messages (J4, ABI 8), after
// the mappings above; engines ignore what they do not use.

import type { NoteRouter } from "./notes";

export interface MidiStatus {
  supported: boolean;
  inputs: string[];
  error?: string;
}

/** Handle one MIDI message (exported for tests). */
export function handleMidi(router: NoteRouter, data: Uint8Array, channel: number): void {
  if (data.length < 1) return;
  if (data[0] === 0xf8 || data[0] === 0xfa || data[0] === 0xfb || data[0] === 0xfc) {
    router.realtime(data[0]);
    return;
  }
  if (data[0] === 0xf2) {
    router.message(0xf2, (data[1] ?? 0) & 0x7f, (data[2] ?? 0) & 0x7f);
    return;
  }
  const status = data[0] & 0xf0;
  const ch = (data[0] & 0x0f) + 1;
  if (status < 0x80 || status > 0xe0) return; // system messages
  if (channel !== 0 && ch !== channel) return;
  const d1 = data[1] ?? 0;
  const d2 = data[2] ?? 0;
  switch (status) {
    case 0x90:
      if (d2 > 0) router.on(d1, d2, "midi");
      else router.off(d1, "midi");
      break;
    case 0x80:
      router.off(d1, "midi");
      break;
    case 0xe0: {
      const v = ((d2 << 7) | d1) - 8192;
      router.control("pitch_wheel", Math.max(-1, Math.min(1, v / 8191)));
      break;
    }
    case 0xb0:
      if (d1 === 1) router.control("mod_wheel", d2 / 127);
      else if (d1 === 64) router.control("release_pedal", d2 >= 64);
      else if (d1 === 120 || d1 === 123) router.allOff("midi");
      break;
  }
  // Program change and channel pressure have one data byte.
  if (status >= 0xa0) router.message(status, d1 & 0x7f, status === 0xc0 || status === 0xd0 ? 0 : d2 & 0x7f);
}

export class MidiInput {
  private access?: MIDIAccess;
  channel = 0;
  /** When set, every message goes here instead of to the router (a page that routes
   * by channel to several instruments, R3; it calls handleMidi per destination). */
  onMessage?: (data: Uint8Array) => void;
  /** Every incoming message, any channel, before it is routed (an activity light). */
  onActivity?: () => void;
  /** Every input went away (release held notes where onMessage sent them). */
  onUnplug?: () => void;

  constructor(private readonly router?: NoteRouter) {}

  /** Ask for MIDI access (the browser may prompt). Resolves with what is available. */
  async start(): Promise<MidiStatus> {
    if (typeof navigator.requestMIDIAccess !== "function") return { supported: false, inputs: [] };
    try {
      this.access = await navigator.requestMIDIAccess({ sysex: false });
    } catch (err) {
      return { supported: true, inputs: [], error: String(err) };
    }
    const bind = () => {
      for (const input of this.access!.inputs.values()) {
        input.onmidimessage = (e: MIDIMessageEvent) => {
          if (!e.data) return;
          this.onActivity?.();
          if (this.onMessage) this.onMessage(e.data);
          else if (this.router) handleMidi(this.router, e.data, this.channel);
        };
      }
    };
    bind();
    this.access.onstatechange = () => {
      bind();
      // A device unplugged with keys down: release them.
      if ([...this.access!.inputs.values()].length === 0) {
        this.router?.allOff("midi");
        this.onUnplug?.();
      }
    };
    return { supported: true, inputs: this.inputs() };
  }

  inputs(): string[] {
    return this.access ? [...this.access.inputs.values()].map((i) => i.name ?? i.id) : [];
  }
}
