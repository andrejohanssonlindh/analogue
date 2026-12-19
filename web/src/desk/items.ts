// Desk items that are not instruments (DK2.1).
// - Output: the desk's mix. Its audio IN takes cables (summed with every item that has no
//   audio cable out); LEVEL in dB and stereo meters after the limiter (DK2.3). One per desk.
// - Test pass-through: the kit's probe engine (audio in × GAIN, kit::probe), with an
//   audio IN and OUT, so audio chains can be tried before the pedals exist (DK3). Only
//   tests add it (window.desk.add("probe")); the Add menu does not offer it.
// - Pedals (DK3.1): any pedal of web/src/pedals, in the kit panel's pedal look.
// - Input (DK6.1): a browser input device (mic, line in) into the host's own input, which
//   audio cables take from the item's OUT. Off until a device is chosen: nothing opens on
//   load, and unpatched the input reaches nothing (no feedback). Channel picking, GAIN in
//   dB and stereo meters of what goes in. One per desk.

import type { EngineHost } from "../kit/audio/host";
import type { Synth } from "../kit/audio/synth";
import type { ControlDef, SectionDef } from "../kit/instrument";
import { Panel } from "../kit/ui/panel";
import type { SlotModule } from "./slot";
import type { Face, PedalInfo } from "../pedals";
import type { SampleLibrary } from "../kit/samples/library";
import { NoteRouter } from "../kit/input/notes";
import { engineHook, QUIET_HOOK, type ItemHook } from "./hook";

const OUTPUT_SECTIONS: readonly SectionDef[] = [{ id: "out", label: "Output" }];
const OUTPUT_CONTROLS: readonly ControlDef[] = [
  { id: "level", label: "Level", section: "out", kind: "knob", scope: "patch", programmable: false, min: -60, max: 6, default: 0, levels: 67 },
];
/** LEVEL in dB to a gain: the bottom of the knob is off. */
export const levelGain = (db: number) => (db <= -60 ? 0 : 10 ** (db / 20));
const METER_FLOOR = -60;

export class OutputModule implements SlotModule {
  readonly hook = QUIET_HOOK;
  readonly id = "output";
  readonly jacks = [];
  readonly panel: Panel;
  readonly header: HTMLElement[] = [];
  private readonly meters = new Meters("Output level");

  /** `level` and `onLevel`: LEVEL in dB, kept by the desk. */
  constructor(level: number, onLevel: (db: number) => void) {
    this.panel = new Panel({
      def: { sections: OUTPUT_SECTIONS, controls: OUTPUT_CONTROLS },
      values: true,
      onChange: (id, v) => id === "level" && onLevel(Number(v)),
      format: (c, v) => (c.id === "level" ? (v <= -60 ? "off" : `${v > 0 ? "+" : ""}${Math.round(v)} dB`) : undefined),
    });
    this.panel.set("level", level);
    this.panel.root.classList.add("desk-output-panel");
    const note = document.createElement("p");
    note.className = "desk-output-note";
    note.textContent = "The desk's mix: only what is patched here is heard. A limiter keeps it under 0 dBFS.";
    this.panel.root.append(this.meters.root, note);
  }

  /** Show the mix after the limiter, left and right, until disposed. */
  meter(left: AnalyserNode, right: AnalyserNode): void {
    this.meters.watch(left, right);
  }

  dispose(): void {
    this.meters.stop();
  }
}

/** Two peak meters, left and right, in dBFS (-60..0), read from analysers each frame. */
class Meters {
  readonly root = document.createElement("div");
  private readonly bars: HTMLElement[] = [];
  private readonly meters: HTMLElement[] = [];
  private analysers?: AnalyserNode[];
  private frame = 0;
  private readonly buf = new Float32Array(2048);

  /** `what`: the meters' label, "Output level" or "Input level". */
  constructor(what: string) {
    this.root.className = "desk-meters";
    for (const side of ["left", "right"]) {
      const m = document.createElement("div");
      m.className = "desk-meter";
      m.setAttribute("role", "meter");
      m.setAttribute("aria-label", `${what}, ${side}`);
      m.setAttribute("aria-valuemin", String(METER_FLOOR));
      m.setAttribute("aria-valuemax", "0");
      const bar = document.createElement("span");
      bar.className = "desk-meter-bar";
      m.append(bar);
      this.meters.push(m);
      this.bars.push(bar);
      this.root.append(m);
    }
    this.silent();
  }

  watch(left: AnalyserNode, right: AnalyserNode): void {
    this.analysers = [left, right];
    if (!this.frame) this.tick();
  }

  /** Stop reading; the meters show silence. */
  stop(): void {
    cancelAnimationFrame(this.frame);
    this.frame = 0;
    this.analysers = undefined;
    this.silent();
  }

  private silent(): void {
    this.meters.forEach((m, k) => {
      m.setAttribute("aria-valuenow", String(METER_FLOOR));
      m.setAttribute("aria-valuetext", "silent");
      this.bars[k].style.width = "0%";
      m.dataset.hot = "false";
    });
  }

  private tick = () => {
    this.frame = requestAnimationFrame(this.tick);
    this.analysers?.forEach((a, k) => {
      a.getFloatTimeDomainData(this.buf);
      let p = 0;
      for (const v of this.buf) p = Math.max(p, Math.abs(v));
      const db = p > 0 ? Math.max(METER_FLOOR, 20 * Math.log10(p)) : METER_FLOOR;
      const m = this.meters[k];
      m.setAttribute("aria-valuenow", db.toFixed(1));
      m.setAttribute("aria-valuetext", db <= METER_FLOOR ? "silent" : `${db.toFixed(1)} dBFS`);
      this.bars[k].style.width = `${((db - METER_FLOOR) / -METER_FLOOR) * 100}%`;
      m.dataset.hot = String(db > -1);
    });
  };
}

const INPUT_SECTIONS: readonly SectionDef[] = [{ id: "in", label: "Input" }];
const INPUT_CONTROLS: readonly ControlDef[] = [
  { id: "gain", label: "Gain", section: "in", kind: "knob", scope: "patch", programmable: false, min: -60, max: 24, default: 0, levels: 85 },
];
/** The Input item's settings, kept by the desk (desk.input.v1). Not the device: each load
 * starts Off. */
export interface InputSettings {
  /** GAIN in dB (-60 = off .. +24). */
  gain: number;
  /** The channels taken: "1+2" (a pair, left and right), "1" (one, on both sides), ... */
  channels: string;
}
/** The channel choices of a device with `n` channels: its pairs, then each channel. */
export function channelChoices(n: number): string[] {
  const out: string[] = [];
  for (let k = 1; k + 1 <= n; k += 2) out.push(`${k}+${k + 1}`);
  for (let k = 1; k <= Math.max(1, n); k++) out.push(String(k));
  return out;
}

export class InputModule implements SlotModule {
  readonly hook = QUIET_HOOK;
  readonly id = "input";
  readonly jacks = [];
  readonly panel: Panel;
  readonly header: HTMLElement[] = [];
  readonly device = document.createElement("select");
  readonly channels = document.createElement("select");
  /** What happened: the device in use, or why none is (a refusal, no device). */
  readonly message = document.createElement("p");
  private readonly meters = new Meters("Input level");
  private stream?: MediaStream;
  /** Channels the open device has (1 until one is open). */
  private count = 1;
  /** The audio path, while audio runs: source → splitter → merger → gain → the host. */
  private ctx?: AudioContext;
  private dest?: AudioNode;
  private nodes: AudioNode[] = [];
  private gainNode?: GainNode;
  /** Bumped on each device change: an answer from getUserMedia for an older pick is dropped. */
  private pick = 0;

  constructor(
    private settings: InputSettings,
    private readonly onSettings: (s: InputSettings) => void,
  ) {
    this.panel = new Panel({
      def: { sections: INPUT_SECTIONS, controls: INPUT_CONTROLS },
      values: true,
      onChange: (id, v) => {
        if (id !== "gain") return;
        this.settings = { ...this.settings, gain: Number(v) };
        this.onSettings(this.settings);
        if (this.gainNode) this.gainNode.gain.value = levelGain(this.settings.gain);
      },
      format: (c, v) => (c.id === "gain" ? (v <= -60 ? "off" : `${v > 0 ? "+" : ""}${Math.round(v)} dB`) : undefined),
    });
    this.panel.set("gain", settings.gain);
    this.panel.root.classList.add("desk-output-panel", "desk-input-panel");
    const pickers = document.createElement("div");
    pickers.className = "desk-input-pickers";
    const label = (text: string, el: HTMLSelectElement) => {
      const l = document.createElement("label");
      l.textContent = text;
      l.append(el);
      return l;
    };
    this.device.setAttribute("aria-label", "Input device");
    this.channels.setAttribute("aria-label", "Input channels");
    this.device.addEventListener("change", () => void this.choose(this.device.value));
    this.channels.addEventListener("change", () => {
      this.settings = { ...this.settings, channels: this.channels.value };
      this.onSettings(this.settings);
      this.route();
    });
    pickers.append(label("Device", this.device), label("Channels", this.channels));
    this.message.className = "desk-output-note desk-input-msg";
    this.message.setAttribute("role", "status");
    this.message.textContent = "Off. Choose a device to bring it onto the desk; patch its OUT to hear it.";
    this.panel.root.append(pickers, this.meters.root, this.message);
    this.devices([]);
    this.showChannels();
    void this.list();
  }

  /** The devices the browser names (labels once permission is given). */
  private async list(): Promise<void> {
    const md = navigator.mediaDevices;
    if (!md?.enumerateDevices) return;
    try {
      this.devices((await md.enumerateDevices()).filter((d) => d.kind === "audioinput"));
    } catch {
      // keep what is listed
    }
  }

  private devices(list: MediaDeviceInfo[]): void {
    const now = this.device.value || "off";
    const opts: [string, string][] = [
      ["off", "Off"],
      ["default", "Default input"],
    ];
    list.forEach((d, k) => {
      if (d.deviceId && d.deviceId !== "default") opts.push([d.deviceId, d.label || `Input ${k + 1}`]);
    });
    this.device.replaceChildren(
      ...opts.map(([v, t]) => {
        const o = document.createElement("option");
        o.value = v;
        o.textContent = t;
        return o;
      }),
    );
    this.device.value = opts.some(([v]) => v === now) ? now : "off";
  }

  private showChannels(): void {
    const choices = channelChoices(this.count);
    this.channels.replaceChildren(
      ...choices.map((c) => {
        const o = document.createElement("option");
        o.value = c;
        o.textContent = c.includes("+") ? `${c} (stereo)` : `${c} (mono)`;
        return o;
      }),
    );
    this.channels.value = choices.includes(this.settings.channels) ? this.settings.channels : choices[0];
    this.channels.disabled = !this.stream;
  }

  /** Open `id` ("off" closes), or say why it cannot be. */
  async choose(id: string): Promise<void> {
    const pick = ++this.pick;
    this.close();
    this.device.value = id;
    if (id === "off") {
      this.message.textContent = "Off. Choose a device to bring it onto the desk; patch its OUT to hear it.";
      return;
    }
    const md = navigator.mediaDevices;
    if (!md?.getUserMedia) {
      this.device.value = "off";
      this.message.textContent = "This browser gives the page no audio input.";
      return;
    }
    this.message.textContent = "Asking the browser for the input…";
    try {
      const stream = await md.getUserMedia({
        audio: {
          ...(id === "default" ? {} : { deviceId: { exact: id } }),
          echoCancellation: false,
          noiseSuppression: false,
          autoGainControl: false,
          channelCount: { ideal: 2 },
        },
      });
      if (pick !== this.pick) {
        for (const t of stream.getTracks()) t.stop();
        return;
      }
      this.stream = stream;
      const track = stream.getAudioTracks()[0];
      this.count = Math.max(1, track?.getSettings().channelCount ?? 1);
      this.showChannels();
      await this.list();
      this.device.value = id === "default" || [...this.device.options].some((o) => o.value === id) ? id : "default";
      this.message.textContent = `${track?.label || "The input"}: ${this.count === 1 ? "1 channel" : `${this.count} channels`}. Patch its OUT to hear it.`;
      this.route();
    } catch (e) {
      if (pick !== this.pick) return;
      this.device.value = "off";
      const name = e instanceof DOMException ? e.name : "";
      this.message.textContent =
        name === "NotAllowedError" || name === "SecurityError"
          ? "The browser refused the input: allow the microphone for this page (in the address bar) and choose the device again."
          : name === "NotFoundError" || name === "OverconstrainedError"
            ? "No such input device: plug one in, or choose another."
            : `The input could not open: ${e instanceof Error ? e.message : String(e)}.`;
    }
  }

  /** Audio runs: the input goes to `dest` (the host node's input). */
  connect(ctx: AudioContext, dest: AudioNode): void {
    this.ctx = ctx;
    this.dest = dest;
    this.route();
  }

  /** Rebuild the audio path for the open device and the chosen channels. */
  private route(): void {
    for (const n of this.nodes) n.disconnect();
    this.nodes = [];
    this.gainNode = undefined;
    this.meters.stop();
    const ctx = this.ctx;
    if (!ctx || !this.dest || !this.stream) return;
    const src = ctx.createMediaStreamSource(this.stream);
    const n = Math.max(2, this.count);
    const split = ctx.createChannelSplitter(n);
    const merge = ctx.createChannelMerger(2);
    src.connect(split);
    const ch = this.channels.value || "1";
    const [a, b] = ch.includes("+") ? ch.split("+").map((x) => Number(x) - 1) : [Number(ch) - 1, Number(ch) - 1];
    split.connect(merge, a, 0);
    split.connect(merge, b, 1);
    const gain = ctx.createGain();
    gain.gain.value = levelGain(this.settings.gain);
    merge.connect(gain);
    gain.connect(this.dest);
    const tap = ctx.createChannelSplitter(2);
    gain.connect(tap);
    const meter = (k: number) => {
      const an = ctx.createAnalyser();
      an.fftSize = 2048;
      tap.connect(an, k);
      return an;
    };
    const [l, r] = [meter(0), meter(1)];
    this.meters.watch(l, r);
    this.nodes = [src, split, merge, gain, tap, l, r];
    this.gainNode = gain;
  }

  /** Close the device (Off, another device, or the item goes). */
  private close(): void {
    for (const t of this.stream?.getTracks() ?? []) t.stop();
    this.stream = undefined;
    this.count = 1;
    this.route();
    this.showChannels();
  }

  /** The device is open (tests). */
  get open(): boolean {
    return !!this.stream;
  }

  dispose(): void {
    this.pick++;
    this.close();
    this.ctx = undefined;
    this.dest = undefined;
  }
}

const PROBE_SECTIONS: readonly SectionDef[] = [{ id: "pass", label: "Pass-through" }];
export const PROBE_CONTROLS: readonly ControlDef[] = [
  { id: "gain", label: "Gain", section: "pass", kind: "knob", scope: "patch", programmable: false, min: 0, max: 4, default: 1 },
];

export class ProbeModule implements SlotModule {
  private ownHook?: ItemHook;
  /** What it can do, for scenes, sequencers and SUPPER (DK14.1). */
  get hook(): ItemHook {
    return (this.ownHook ??= engineHook({ slot: this.slot, def: { controls: PROBE_CONTROLS }, panel: this.panel, synth: () => this.synth }));
  }
  readonly id = "probe";
  readonly jacks = [];
  readonly panel: Panel;
  readonly header: HTMLElement[] = [];
  synth?: Synth;
  private host?: EngineHost;

  constructor(readonly slot: number) {
    this.panel = new Panel({
      def: { sections: PROBE_SECTIONS, controls: PROBE_CONTROLS },
      onChange: (id, v) => this.synth?.set(id, v),
    });
  }

  async attach(host: EngineHost): Promise<void> {
    if (this.synth) return;
    this.host = host;
    const s = await host.engine(this.slot, { wasmUrl: `${import.meta.env.BASE_URL}wasm/probe.wasm` });
    for (const [id, v] of this.panel.values()) s.set(id, v);
    this.synth = s;
  }

  dispose(): void {
    if (this.synth) void this.host?.remove(this.slot);
    this.synth = undefined;
  }
}

/** A pedal on the desk (DK3.1): its face in the pedal look, its engine in the desk's host
 * (audio in and out), no programs or patch bay. */
export class PedalModule implements SlotModule {
  private ownHook?: ItemHook;
  /** What it can do, for scenes, sequencers and SUPPER (DK14.1). */
  get hook(): ItemHook {
    return (this.ownHook ??= engineHook({
      slot: this.slot,
      def: this.info.def,
      panel: this.panel,
      synth: () => this.synth,
      keys: this.info.notes ? () => this.synth : undefined,
      face: this.face?.state ? { state: () => this.faceState(), restore: (s) => this.restoreFace(s) } : undefined,
    }));
  }
  readonly jacks = [];
  /** No patch bay: the desk patches a pedal's audio. */
  readonly bay = undefined;
  readonly panel: Panel;
  readonly header: HTMLElement[] = [];
  synth?: Synth;
  private host?: EngineHost;
  /** The pedal's own face, if it has one (DK4.1). */
  private readonly face?: Face;
  /** Its notes (a pedal that plays them, DK5.2): its own router, as an instrument's, so
   * its MIDI channel, the computer keys and its face's strip reach it. */
  readonly router?: NoteRouter;

  constructor(
    readonly info: PedalInfo,
    readonly slot: number,
    /** What a pedal's own face may use of the desk (DK4.3). */
    env: {
      library?: () => SampleLibrary;
      name?: () => string;
      /** Its audio ins (DK7.1): a jack of the face's, cables into a port, their sources. */
      jack?: (el: HTMLElement, port: number) => void;
      unplug?: (port: number) => void;
      sources?: (port: number) => string[];
      relabel?: () => void;
    } = {},
  ) {
    this.panel = new Panel({
      def: info.def,
      look: "pedal",
      onChange: (id, v) => {
        this.synth?.set(id, v);
        this.face?.changed(id);
      },
    });
    if (info.notes || info.midi) this.router = new NoteRouter();
    this.face = info.face?.({
      panel: this.panel,
      set: (id, v) => this.panel.set(id, v, true),
      action: (id) => this.synth?.action(id),
      synth: () => this.synth,
      library: () => env.library?.(),
      name: () => env.name?.() ?? info.name,
      play: (note, on) => (on ? this.router?.on(note, 100, "screen") : this.router?.off(note, "screen")),
      jack: (el, port) => env.jack?.(el, port),
      unplug: (port) => env.unplug?.(port),
      sources: (port) => env.sources?.(port) ?? [],
      relabel: () => env.relabel?.(),
    });
    // A pedal that takes MIDI without notes (DK9.8): its channel messages go to its face.
    if (info.midi && !info.notes) this.router?.attach({ noteOn() {}, noteOff() {}, set() {}, midi: (s, a, b) => this.face?.midi?.(s, a, b) });
  }

  /** The desk's audio cables changed (the face may name its ins after them). */
  cablesChanged(): void {
    this.face?.cables?.();
  }

  /** The name of audio in `port` (a pedal with several), or undefined. */
  portName(port: number): string | undefined {
    return (this.info.ports ?? 1) > 1 ? this.face?.portName?.(port) : undefined;
  }

  get id(): string {
    return this.info.id;
  }

  async attach(host: EngineHost): Promise<void> {
    if (this.synth) return;
    this.host = host;
    const s = await host.engine(this.slot, { def: this.info.def });
    for (const [id, v] of this.panel.values()) s.set(id, v);
    if (this.face) s.onIndicators = (v) => this.face?.indicators(v);
    this.synth = s;
    if (this.info.notes) this.router?.attach(s);
  }

  /** The face's own state (DK5.1), if it keeps one. */
  faceState(): unknown {
    return this.face?.state?.();
  }

  /** Give the face its saved state back, after the controls (undefined: none saved). */
  restoreFace(s: unknown): void {
    this.face?.restore?.(s);
  }

  dispose(): void {
    this.router?.allOff();
    this.router?.attach(undefined);
    if (this.synth) void this.host?.remove(this.slot);
    this.synth = undefined;
    this.face?.dispose();
  }
}
