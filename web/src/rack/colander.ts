// Colander in a rack slot (C5.1): its panel with the sequencers' step lights, patch bay
// and programs, on the rack's shared audio context. The Colander page adds settings; a
// slot runs at the engine's default settings (rhythm logic OR, last-note priority, no fine
// tune, MIDI transport on; D-119). In the rack, computer keys and MIDI play notes (both
// oscillators while stopped, a transpose while playing); the bay's MIDI IN light shows the
// MIDI data the slot receives (D-125).

import { COLANDER, INDICATOR } from "../instruments/colander/instrument";
import { seqLights } from "../instruments/colander/lights";
import type { EngineHost } from "../kit/audio/host";
import type { Synth } from "../kit/audio/synth";
import { NoteRouter } from "../kit/input/notes";
import { ProgramStore } from "../kit/programs/store";
import { Panel } from "../kit/ui/panel";
import { PatchBayView } from "../kit/ui/patchbay";
import { ProgramsView } from "../kit/ui/programs";
import type { BayHooks, SlotModule } from "./slot";

export class ColanderModule implements SlotModule {
  readonly id = "colander";
  readonly jacks = COLANDER.jacks ?? [];
  private host?: EngineHost;
  readonly panel: Panel;
  readonly bay: PatchBayView;
  readonly programs: ProgramsView;
  synth?: Synth;
  readonly router = new NoteRouter();
  private readonly lights = [seqLights(1), seqLights(2)];

  constructor(
    readonly slot: number,
    hooks: BayHooks,
  ) {
    let programs: ProgramsView | undefined;
    this.panel = new Panel({
      def: COLANDER,
      look: "scale",
      values: false,
      onChange: (id, v) => {
        this.synth?.set(id, v);
        programs?.changed();
      },
      onAction: (id) => this.synth?.action(id),
    });
    this.panel.root.querySelector<HTMLElement>('[data-control="seq1_step1"]')?.before(this.lights[0].root);
    this.panel.root.querySelector<HTMLElement>('[data-control="seq2_step1"]')?.before(this.lights[1].root);
    this.lights[0].show(0);
    this.lights[1].show(0);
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
      new ProgramStore(localStorage, COLANDER),
      this.panel,
      (params, cables) => {
        const s = this.synth;
        if (!s) return;
        const values = new Float32Array(s.patchCount);
        s.params.slice(0, s.patchCount).forEach((id, i) => (values[i] = Number(params[id])));
        void s.loadPatch(values);
        s.setCables(cables);
        hooks.ownCables(cables);
      },
      this.bay,
      { dropdown: true, idSuffix: `-slot${slot + 1}` },
    );
  }

  get header(): HTMLElement[] {
    return [this.programs.root];
  }

  async attach(host: EngineHost, out: AudioNode): Promise<void> {
    if (this.synth) return;
    this.host = host;
    const s = await host.engine(this.slot, { wasmUrl: COLANDER.wasmUrl() });
    s.connect(out);
    for (const [id, v] of this.panel.values()) s.set(id, v);
    s.setCables(this.bay.get());
    s.onIndicators = (v) => {
      this.lights[0].show(v[INDICATOR.seq1Step]);
      this.lights[1].show(v[INDICATOR.seq2Step]);
      const playing = v[INDICATOR.playing] === 1;
      if (this.panel.get("play") !== playing) this.panel.set("play", playing);
    };
    this.synth = s;
    this.router.attach(s);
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
    this.router.allOff("midi");
    this.router.attach(undefined);
    this.synth?.disconnect();
    if (this.synth) void this.host?.remove(this.slot);
    this.synth = undefined;
  }
}
