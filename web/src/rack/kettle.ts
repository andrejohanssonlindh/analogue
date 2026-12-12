// Kettle in a rack slot (D-075): its panel, step lights, patch bay and programs, on the
// rack's shared audio context. The Kettle page (instruments/kettle/main.ts) adds MIDI,
// settings and MIDI out; the rack gives every slot the same compact face.

import { INDICATOR, KETTLE, STEPS } from "../instruments/kettle/instrument";
import { placeLights } from "../instruments/kettle/lights";
import { Synth } from "../kit/audio/synth";
import { physical } from "../kit/ui/format";
import { Panel } from "../kit/ui/panel";
import { PatchBayView } from "../kit/ui/patchbay";
import { ProgramStore } from "../kit/programs/store";
import { ProgramsView } from "../kit/ui/programs";
import type { SlotModule } from "./slot";

export class KettleModule implements SlotModule {
  readonly id = "kettle";
  readonly panel: Panel;
  readonly bay: PatchBayView;
  readonly programs: ProgramsView;
  synth?: Synth;
  private readonly lights: HTMLElement[] = [];

  constructor(slot: number) {
    let programs: ProgramsView | undefined;
    this.panel = new Panel({
      look: "scale",
      values: false,
      onChange: (id, v) => {
        this.synth?.set(id, v);
        programs?.changed();
      },
      onAction: (id) => this.synth?.action(id),
      format: (c, v) => (c.id === "tempo" ? `${Math.round((physical(c, v) ?? 0) * 15)} BPM` : undefined),
    });
    const first = this.panel.root.querySelector<HTMLElement>('[data-control="pitch_1"]');
    if (first) {
      const row = document.createElement("div");
      row.className = "step-lights";
      row.setAttribute("aria-hidden", "true");
      for (let i = 0; i < STEPS; i++) {
        const l = document.createElement("span");
        l.className = "step-light";
        this.lights.push(l);
      }
      row.append(...this.lights);
      first.before(row);
      placeLights(this.lights);
      this.showStep(0);
    }
    this.bay = new PatchBayView(
      KETTLE.jacks ?? [],
      (cables) => {
        this.synth?.setCables(cables);
        programs?.changed();
      },
      { id: `patchbay-${slot}`, menu: true },
    );
    programs = this.programs = new ProgramsView(
      new ProgramStore(),
      this.panel,
      (params, cables) => {
        const s = this.synth;
        if (!s) return;
        const values = new Float32Array(s.patchCount);
        s.params.slice(0, s.patchCount).forEach((id, i) => (values[i] = Number(params[id])));
        void s.loadPatch(values);
        s.setCables(cables);
      },
      this.bay,
      { dropdown: true, idSuffix: `-slot${slot + 1}` },
    );
  }

  get header(): HTMLElement[] {
    return [this.programs.root];
  }

  async attach(ctx: AudioContext, out: AudioNode): Promise<void> {
    if (this.synth) return;
    const s = await Synth.create(ctx);
    s.node.connect(out);
    for (const [id, v] of this.panel.values()) s.set(id, v);
    s.setCables(this.bay.get());
    s.onIndicators = (v) => {
      this.showStep(v[INDICATOR.step]);
      this.panel.set("run", v[INDICATOR.running] === 1);
    };
    this.synth = s;
  }

  dispose(): void {
    this.synth?.node.disconnect();
    this.synth = undefined;
  }

  private showStep(step: number): void {
    this.lights.forEach((l, i) => l.classList.toggle("on", i === step));
  }
}
