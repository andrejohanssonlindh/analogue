// Desk items that are not instruments (DK2.1).
// - Output: the desk's mix. Its audio IN takes cables (summed with every item that has no
//   audio cable out); LEVEL in dB and stereo meters after the limiter (DK2.3). One per desk.
// - Test pass-through: the kit's probe engine (audio in × GAIN, kit::probe), with an
//   audio IN and OUT, so audio chains can be tried before the pedals exist (DK3). Only
//   tests add it (window.desk.add("probe")); the Add menu does not offer it.
// - Pedals (DK3.1): any pedal of web/src/pedals, in the kit panel's pedal look.

import type { EngineHost } from "../kit/audio/host";
import type { Synth } from "../kit/audio/synth";
import type { ControlDef, SectionDef } from "../kit/instrument";
import { Panel } from "../kit/ui/panel";
import type { SlotModule } from "../rack/slot";
import type { PedalInfo } from "../pedals";

const OUTPUT_SECTIONS: readonly SectionDef[] = [{ id: "out", label: "Output" }];
const OUTPUT_CONTROLS: readonly ControlDef[] = [
  { id: "level", label: "Level", section: "out", kind: "knob", scope: "patch", programmable: false, min: -60, max: 6, default: 0, levels: 67 },
];
/** LEVEL in dB to a gain: the bottom of the knob is off. */
export const levelGain = (db: number) => (db <= -60 ? 0 : 10 ** (db / 20));
const METER_FLOOR = -60;

export class OutputModule implements SlotModule {
  readonly id = "output";
  readonly jacks = [];
  readonly panel: Panel;
  readonly header: HTMLElement[] = [];
  private readonly bars: HTMLElement[] = [];
  private readonly meters: HTMLElement[] = [];
  private analysers?: AnalyserNode[];
  private frame = 0;
  private readonly buf = new Float32Array(2048);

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
    const box = document.createElement("div");
    box.className = "desk-meters";
    for (const side of ["left", "right"]) {
      const m = document.createElement("div");
      m.className = "desk-meter";
      m.setAttribute("role", "meter");
      m.setAttribute("aria-label", `Output level, ${side}`);
      m.setAttribute("aria-valuemin", String(METER_FLOOR));
      m.setAttribute("aria-valuemax", "0");
      m.setAttribute("aria-valuenow", String(METER_FLOOR));
      m.setAttribute("aria-valuetext", "silent");
      const bar = document.createElement("span");
      bar.className = "desk-meter-bar";
      m.append(bar);
      this.meters.push(m);
      this.bars.push(bar);
      box.append(m);
    }
    const note = document.createElement("p");
    note.className = "desk-output-note";
    note.textContent = "The desk's mix: what is patched here, and every item with no audio cable out. A limiter keeps it under 0 dBFS.";
    this.panel.root.append(box, note);
  }

  /** Show the mix after the limiter, left and right, until disposed. */
  meter(left: AnalyserNode, right: AnalyserNode): void {
    this.analysers = [left, right];
    if (!this.frame) this.tick();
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

  dispose(): void {
    cancelAnimationFrame(this.frame);
    this.frame = 0;
    this.analysers = undefined;
  }
}

const PROBE_SECTIONS: readonly SectionDef[] = [{ id: "pass", label: "Pass-through" }];
export const PROBE_CONTROLS: readonly ControlDef[] = [
  { id: "gain", label: "Gain", section: "pass", kind: "knob", scope: "patch", programmable: false, min: 0, max: 4, default: 1 },
];

export class ProbeModule implements SlotModule {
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
  readonly jacks = [];
  /** No patch bay: the desk patches a pedal's audio. */
  readonly bay = undefined;
  readonly panel: Panel;
  readonly header: HTMLElement[] = [];
  synth?: Synth;
  private host?: EngineHost;

  constructor(
    readonly info: PedalInfo,
    readonly slot: number,
  ) {
    this.panel = new Panel({
      def: info.def,
      look: "pedal",
      onChange: (id, v) => this.synth?.set(id, v),
    });
  }

  get id(): string {
    return this.info.id;
  }

  async attach(host: EngineHost): Promise<void> {
    if (this.synth) return;
    this.host = host;
    const s = await host.engine(this.slot, { def: this.info.def });
    for (const [id, v] of this.panel.values()) s.set(id, v);
    this.synth = s;
  }

  dispose(): void {
    if (this.synth) void this.host?.remove(this.slot);
    this.synth = undefined;
  }
}
