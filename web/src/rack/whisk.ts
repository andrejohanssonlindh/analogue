// Whisk in a rack slot (W5.1): its panel with the sequencers' bit lights, patch bay and
// programs (with the sequencer state and the buffer, D-134), on the rack's shared audio
// context. The Whisk page adds settings; a slot runs at the engine's default settings
// (MIDI omni, bipolar SEQ CV, RESET without recall). In the rack, computer keys and MIDI
// trigger the envelopes while stopped and transpose the quantizer while running; the bay's
// MIDI IN light shows the MIDI data the slot receives.

import { follow, INDICATOR, WHISK } from "../instruments/whisk/instrument";
import { bitLights } from "../instruments/whisk/lights";
import type { EngineHost } from "../kit/audio/host";
import type { Synth } from "../kit/audio/synth";
import { NoteRouter } from "../kit/input/notes";
import { defaultData, type Data } from "../kit/programs/patch";
import { ProgramStore } from "../kit/programs/store";
import { Panel } from "../kit/ui/panel";
import { PatchBayView } from "../kit/ui/patchbay";
import { ProgramsView } from "../kit/ui/programs";
import type { BayHooks, SlotModule } from "./slot";

const BLOCKS = (WHISK.data ?? []).map((block, k) => ({ block, k }));
const round = (xs: number[]) => xs.map((x) => Math.round(x * 1e4) / 1e4);

export class WhiskModule implements SlotModule {
  readonly id = "whisk";
  readonly jacks = WHISK.jacks ?? [];
  private host?: EngineHost;
  readonly panel: Panel;
  readonly bay: PatchBayView;
  readonly programs: ProgramsView;
  synth?: Synth;
  readonly router = new NoteRouter();
  private readonly lights = [bitLights(1), bitLights(2)];
  private active: Data = defaultData(WHISK);
  private poll = 0;

  constructor(
    readonly slot: number,
    hooks: BayHooks,
  ) {
    let programs: ProgramsView | undefined;
    this.panel = new Panel({
      def: WHISK,
      look: "scale",
      values: false,
      onChange: (id, v) => {
        this.synth?.set(id, v);
        programs?.changed();
      },
      onAction: (id) => this.synth?.action(id),
    });
    for (const [k, row] of this.lights.entries()) {
      this.panel.root.querySelector<HTMLElement>(`[data-control="corrupt_${k + 1}"]`)?.after(row.root);
      row.show(0);
    }
    this.bay = new PatchBayView(
      this.jacks,
      (cables) => {
        this.synth?.setCables(cables);
        hooks.ownCables(this.bay.get());
        programs?.changed();
      },
      { id: `patchbay-${slot}`, menu: true, onForeignDrop: (from, el) => hooks.foreignDrop(from, el), external: () => hooks.external() },
    );
    programs = this.programs = new ProgramsView(
      new ProgramStore(localStorage, WHISK),
      this.panel,
      (params, cables, data) => {
        this.active = data;
        const s = this.synth;
        if (!s) return;
        const values = new Float32Array(s.patchCount);
        s.params.slice(0, s.patchCount).forEach((id, i) => (values[i] = Number(params[id])));
        void s.loadPatch(values);
        s.setCables(cables);
        hooks.ownCables(cables);
        void this.sendData(data);
      },
      this.bay,
      {
        dropdown: true,
        idSuffix: `-slot${slot + 1}`,
        data: { get: () => this.active, set: (d) => (this.active = d) },
      },
    );
  }

  get header(): HTMLElement[] {
    return [this.programs.root];
  }

  private async sendData(data: Data): Promise<void> {
    const s = this.synth;
    if (!s) return;
    for (const { block, k } of BLOCKS) if (data[block.id]) await s.setData(k, data[block.id]);
  }

  /** Reads the sequencer state and buffer back, so programs see them change. */
  private async pollData(): Promise<void> {
    const s = this.synth;
    if (!s) return;
    let changed = false;
    const next: Data = { ...this.active };
    for (const { block, k } of BLOCKS) {
      const now = round(await s.getData(k));
      const was = this.active[block.id];
      if (!was || now.length !== was.length || now.some((x, i) => Math.abs(x - was[i]) > 1e-4)) {
        next[block.id] = now;
        changed = true;
      }
    }
    if (changed) {
      this.active = next;
      this.programs.changed();
    }
  }

  async attach(host: EngineHost, out: AudioNode): Promise<void> {
    if (this.synth) return;
    this.host = host;
    const s = await host.engine(this.slot, { wasmUrl: WHISK.wasmUrl() });
    s.connect(out);
    for (const [id, v] of this.panel.values()) s.set(id, v);
    s.setCables(this.bay.get());
    s.onIndicators = (v) => {
      this.lights[0].show(v[INDICATOR.seq1Lights]);
      this.lights[1].show(v[INDICATOR.seq2Lights]);
      follow(v, this.panel);
    };
    this.synth = s;
    this.router.attach(s);
    await this.sendData(this.active);
    this.poll = window.setInterval(() => void this.pollData(), 500);
  }

  private midiLightOff = 0;

  /** MIDI data reached this slot: light the MIDI IN socket for a moment. */
  midiActivity(): void {
    this.bay.light("in_midi", true);
    window.clearTimeout(this.midiLightOff);
    this.midiLightOff = window.setTimeout(() => this.bay.light("in_midi", false), 60);
  }

  dispose(): void {
    window.clearTimeout(this.midiLightOff);
    window.clearInterval(this.poll);
    this.router.allOff("midi");
    this.router.attach(undefined);
    this.synth?.disconnect();
    if (this.synth) void this.host?.remove(this.slot);
    this.synth = undefined;
  }
}
