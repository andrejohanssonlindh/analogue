// DK12.2 (D-189, D-190): the MIDI DEVICE item, one piece of outside gear on a Web MIDI
// output. It has a name, a port (saved by name), a channel, and up to 16 knobs, each a CC
// with a value per channel. RECIPE tracks and FERMENT aim at it like at an instrument; the
// host sends their notes and CCs on the port (kit/seq/devices.ts). A knob turned here sends
// its CC; its value is what a lock goes back to. A knob can learn its CC from the gear.

import type { EngineHost } from "../../kit/audio/host";
import type { ControlDef } from "../../kit/instrument";
import { deviceAim } from "../../kit/seq/devices";
import type { MidiPort } from "../../kit/seq/devices-send";
import { Panel } from "../../kit/ui/panel";
import type { SlotModule } from "../slot";
import "./device.css";
import { stateHook, type ItemHook } from "../hook";

export const DEVICE_KNOBS = 16;

export interface DeviceKnob {
  label: string;
  cc: number;
  /** The value on each channel (16), 0..127. */
  values: number[];
}

export interface DeviceState {
  v: 1;
  name: string;
  /** The output port's name; null none. */
  port: string | null;
  /** 1..16: the channel notes go on unless a track picks another. */
  channel: number;
  knobs: DeviceKnob[];
}

/** What the item uses of the desk. */
export interface DeviceEnv {
  /** Its device number (0..), for the host's aim ids. */
  device: number;
  /** The output ports there are now, by name; null: no Web MIDI; undefined: not asked
   * yet (Start audio asks). */
  ports(): string[] | null | undefined;
  port(name: string): MidiPort | undefined;
  /** Send on this port from now (ends the old one's notes). */
  setPort(port: MidiPort | undefined): void;
  /** The item's state changed (save it; sequencers' lists may change). */
  changed(): void;
}

const obj = (x: unknown): x is Record<string, unknown> => typeof x === "object" && x !== null && !Array.isArray(x);
const int = (v: unknown, lo: number, hi: number, d: number) => (typeof v === "number" && Number.isInteger(v) && v >= lo && v <= hi ? v : d);

export const deviceState = (): DeviceState => ({ v: 1, name: "", port: null, channel: 1, knobs: [] });

/** A saved state, checked and repaired; a string says why it cannot be read at all. */
export function cleanDevice(x: unknown): DeviceState | string {
  if (!obj(x) || x.v !== 1) return "not a MIDI device state";
  const s = deviceState();
  s.name = typeof x.name === "string" ? x.name.slice(0, 40) : "";
  s.port = typeof x.port === "string" ? x.port.slice(0, 200) : null;
  s.channel = int(x.channel, 1, 16, 1);
  if (Array.isArray(x.knobs))
    for (const k of x.knobs.slice(0, DEVICE_KNOBS)) {
      if (!obj(k)) continue;
      const values = Array.from({ length: 16 }, (_, i) => int(Array.isArray(k.values) ? k.values[i] : undefined, 0, 127, 64));
      s.knobs.push({ label: typeof k.label === "string" ? k.label.slice(0, 24) : "", cc: int(k.cc, 0, 127, 0), values });
    }
  return s;
}

function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls = "", text = ""): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text) e.textContent = text;
  return e;
}

/** A knob's label: its own, else its CC. */
export const knobName = (k: DeviceKnob) => k.label.trim() || `CC ${k.cc}`;

export class DeviceModule implements SlotModule {
  private ownHook?: ItemHook;
  /** What it can do, for scenes, sequencers and SUPPER (DK14.1). */
  get hook(): ItemHook {
    return (this.ownHook ??= stateHook({
      plays: true,
      running: () => this.attached,
      state: () => this.saveState(),
      restore: (s) => this.restoreState(s),
      controls: () => this.controls(),
      // Its knobs are MIDI CCs: cc<n> on the channel's aim (DK12.2).
      dest: (id, ch) => {
        const cc = /^cc(\d{1,3})$/.exec(id);
        return cc && Number(cc[1]) <= 127 && this.attached ? { slot: this.aim(ch ?? null), param: Number(cc[1]), min: 0, max: 127 } : undefined;
      },
      aim: (ch) => this.aim(ch),
      channel: () => this.state.channel,
    }));
  }
  readonly id = "mididevice";
  readonly jacks = [];
  readonly panel: Panel;
  readonly header: HTMLElement[] = [];
  state: DeviceState = deviceState();
  private host?: EngineHost;
  /** The channel whose knob values the face shows (1..16). */
  private showing = 1;
  /** The knob waiting to learn its CC from the gear; −1 none. */
  private learning = -1;
  private readonly root: HTMLElement;
  private readonly settings: HTMLElement;
  private readonly knobsEl: HTMLElement;
  private readonly status: HTMLElement;

  constructor(
    readonly slot: number,
    private readonly env: DeviceEnv,
  ) {
    this.panel = new Panel({ def: { sections: [], controls: [] }, look: "scale", values: false, place: false });
    this.root = el("div", "device");
    this.root.setAttribute("role", "group");
    this.root.setAttribute("aria-label", "MIDI device");
    this.settings = el("div", "device-settings");
    this.knobsEl = el("div", "device-knobs");
    this.status = el("p", "device-status");
    this.status.setAttribute("aria-live", "polite");
    this.root.append(this.settings, this.status, this.knobsEl);
    this.panel.root.prepend(this.root);
    this.render();
  }

  /** The knobs as controls (a sequencer's lanes and LFOs aim at them), id `cc<n>`. */
  controls(): ControlDef[] {
    const seen = new Set<number>();
    return this.state.knobs.flatMap((k): ControlDef[] => {
      if (seen.has(k.cc)) return [];
      seen.add(k.cc);
      return [{ id: `cc${k.cc}`, label: knobName(k), section: "knobs", kind: "knob", scope: "patch", programmable: false, min: 0, max: 127, default: 64 }];
    });
  }

  /** The host aim id for `channel` (1..16; null: the item's own). */
  aim(channel: number | null): number {
    return deviceAim(this.env.device, (channel ?? this.state.channel) - 1);
  }

  /** Taken by the host: the knobs' values are the CCs' own values (not sent: the gear
   * keeps what it has until a knob turns or a lock lets go). */
  async attach(host: EngineHost): Promise<void> {
    this.host = host;
    await host.deviceDrop(this.env.device);
    const all: Promise<void>[] = [];
    for (const k of this.state.knobs) for (let ch = 1; ch <= 16; ch++) all.push(host.deviceSet(this.aim(ch), k.cc, k.values[ch - 1], false));
    await Promise.all(all);
    this.connect();
  }

  get attached(): boolean {
    return !!this.host;
  }

  /** Find the saved port again (on start, and when ports come and go). */
  connect(): void {
    const name = this.state.port;
    this.env.setPort(name === null ? undefined : this.env.port(name));
    this.render();
  }

  /** A message from the desk's MIDI in: a knob that is learning takes a CC's number. */
  heard(d: Uint8Array): void {
    if (this.learning < 0 || (d[0] & 0xf0) !== 0xb0 || d.length < 3) return;
    const k = this.state.knobs[this.learning];
    this.learning = -1;
    if (!k) return;
    k.cc = d[1] & 127;
    k.values[(d[0] & 15)] = d[2] & 127;
    void this.host?.deviceSet(this.aim((d[0] & 15) + 1), k.cc, d[2] & 127, false);
    this.changed();
  }

  private changed(): void {
    this.render();
    this.env.changed();
  }

  private turn(k: DeviceKnob, v: number): void {
    k.values[this.showing - 1] = v;
    void this.host?.deviceSet(this.aim(this.showing), k.cc, v, true);
    this.env.changed();
  }

  private render(): void {
    const s = this.state;
    const ports = this.env.ports();
    // Name, port, channel.
    const name = el("input", "device-name");
    name.type = "text";
    name.value = s.name;
    name.placeholder = "Name it (e.g. drum machine)";
    name.maxLength = 40;
    name.setAttribute("aria-label", "Device name");
    name.addEventListener("change", () => {
      s.name = name.value.trim();
      this.env.changed();
    });
    const port = el("select", "device-port");
    port.setAttribute("aria-label", "MIDI port");
    const opts: [string, string][] = [["", "— no port —"], ...(ports ?? []).map((p): [string, string] => [p, p])];
    if (s.port !== null && !(ports ?? []).includes(s.port)) opts.push([s.port, `${s.port} (not connected)`]);
    for (const [v, t] of opts) port.append(new Option(t, v, false, v === (s.port ?? "")));
    port.disabled = !ports;
    port.addEventListener("change", () => {
      s.port = port.value === "" ? null : port.value;
      this.connect();
      this.env.changed();
    });
    const channel = el("select", "device-channel");
    channel.setAttribute("aria-label", "MIDI channel");
    for (let c = 1; c <= 16; c++) channel.append(new Option(`Ch ${c}`, String(c), false, c === s.channel));
    channel.addEventListener("change", () => {
      s.channel = Number(channel.value);
      this.env.changed();
    });
    const label = (text: string, input: HTMLElement) => {
      const l = el("label", "device-field");
      l.append(el("span", "", text), input);
      return l;
    };
    this.settings.replaceChildren(label("Name", name), label("Port", port), label("Channel", channel));
    this.status.textContent =
      ports === undefined
        ? "Start audio to reach the MIDI ports."
        : ports === null
        ? "This browser has no Web MIDI: use a Chromium browser or Firefox to reach outside gear."
        : s.port === null
          ? "Choose the gear's MIDI port. Aim a Recipe track or Ferment at this item to play it."
          : !ports.includes(s.port)
            ? `${s.port} is not connected: plug it in, or choose another port.`
            : !this.host
              ? `On ${s.port}. Start audio to play it from the desk.`
              : `On ${s.port}, channel ${s.channel}.`;
    // The knobs, for the channel shown.
    const head = el("div", "device-knobs-head");
    const show = el("select", "device-show");
    show.setAttribute("aria-label", "Knob values for channel");
    for (let c = 1; c <= 16; c++) show.append(new Option(`Ch ${c}`, String(c), false, c === this.showing));
    show.addEventListener("change", () => {
      this.showing = Number(show.value);
      this.render();
    });
    const addKnob = el("button", "device-add", "+ Knob");
    addKnob.type = "button";
    addKnob.title = "Add a knob for one of the gear's CCs";
    addKnob.disabled = s.knobs.length >= DEVICE_KNOBS;
    addKnob.addEventListener("click", () => {
      const used = new Set(s.knobs.map((k) => k.cc));
      let cc = 74;
      while (used.has(cc) && cc < 127) cc++;
      s.knobs.push({ label: "", cc, values: Array(16).fill(64) });
      this.changed();
    });
    head.append(el("span", "device-knobs-title", "Knobs"), label("Values for", show), addKnob);
    const rows = s.knobs.map((k, i) => {
      const row = el("div", "device-knob");
      row.setAttribute("role", "group");
      row.setAttribute("aria-label", `Knob ${i + 1}`);
      const lab = el("input", "device-knob-label");
      lab.type = "text";
      lab.value = k.label;
      lab.placeholder = `CC ${k.cc}`;
      lab.maxLength = 24;
      lab.setAttribute("aria-label", `Knob ${i + 1} name`);
      lab.addEventListener("change", () => {
        k.label = lab.value.trim();
        this.changed();
      });
      const cc = el("input", "device-knob-cc");
      cc.type = "number";
      cc.min = "0";
      cc.max = "127";
      cc.value = String(k.cc);
      cc.setAttribute("aria-label", `Knob ${i + 1} CC number`);
      cc.addEventListener("change", () => {
        const v = Math.round(Number(cc.value));
        if (Number.isInteger(v) && v >= 0 && v <= 127) {
          k.cc = v;
          for (let ch = 1; ch <= 16; ch++) void this.host?.deviceSet(this.aim(ch), v, k.values[ch - 1], false);
        }
        this.changed();
      });
      const val = el("input", "device-knob-value");
      val.type = "range";
      val.min = "0";
      val.max = "127";
      val.value = String(k.values[this.showing - 1]);
      val.setAttribute("aria-label", knobName(k));
      const out = el("output", "device-knob-out", String(k.values[this.showing - 1]));
      val.addEventListener("input", () => {
        out.textContent = val.value;
        this.turn(k, Number(val.value));
      });
      const learn = el("button", "device-learn", this.learning === i ? "…" : "Learn");
      learn.type = "button";
      learn.setAttribute("aria-pressed", String(this.learning === i));
      learn.setAttribute("aria-label", `Learn knob ${i + 1}'s CC from the gear`);
      learn.title = "Learn: turn a knob on the gear and this one takes its CC";
      learn.addEventListener("click", () => {
        this.learning = this.learning === i ? -1 : i;
        this.render();
      });
      const del = el("button", "device-del", "×");
      del.type = "button";
      del.setAttribute("aria-label", `Remove knob ${i + 1}`);
      del.addEventListener("click", () => {
        s.knobs.splice(i, 1);
        if (this.learning === i) this.learning = -1;
        this.changed();
      });
      row.append(lab, cc, val, out, learn, del);
      return row;
    });
    this.knobsEl.replaceChildren(head, ...rows);
  }

  saveState(): DeviceState {
    return JSON.parse(JSON.stringify(this.state)) as DeviceState;
  }

  restoreState(x: unknown): void {
    const r = cleanDevice(x);
    if (typeof r === "string") return;
    this.state = r;
    if (this.host) void this.attach(this.host);
    else this.render();
    this.env.changed();
  }

  /** The ports came or went: show them, and find the saved one again. */
  portsChanged(): void {
    this.connect();
  }

  dispose(): void {
    this.env.setPort(undefined);
    void this.host?.deviceDrop(this.env.device);
    this.host = undefined;
  }
}
