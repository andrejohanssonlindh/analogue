// Desk items that are not instruments (DK2.1).
// - Output: the desk's mix. Its audio IN takes cables (summed with every item that has no
//   audio cable out); LEVEL, meters and the limiter come with DK2.3. One per desk.
// - Test pass-through: the kit's probe engine (audio in × GAIN, kit::probe), with an
//   audio IN and OUT, so audio chains can be tried before the pedals exist (DK3). Only
//   tests add it (window.desk.add("probe")); the Add menu does not offer it.

import type { EngineHost } from "../kit/audio/host";
import type { Synth } from "../kit/audio/synth";
import type { ControlDef, SectionDef } from "../kit/instrument";
import { Panel } from "../kit/ui/panel";
import type { SlotModule } from "../rack/slot";

export class OutputModule implements SlotModule {
  readonly id = "output";
  readonly jacks = [];
  readonly panel: Panel;
  readonly header: HTMLElement[] = [];

  constructor() {
    this.panel = new Panel({ def: { sections: [], controls: [] }, values: false });
    this.panel.root.classList.add("desk-output-panel");
    const note = document.createElement("p");
    note.className = "desk-output-note";
    note.textContent = "The desk's mix: what is patched here, and every item with no audio cable out.";
    this.panel.root.append(note);
  }

  dispose(): void {}
}

const PROBE_SECTIONS: readonly SectionDef[] = [{ id: "pass", label: "Pass-through" }];
const PROBE_CONTROLS: readonly ControlDef[] = [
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
