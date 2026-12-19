// Whisk on the desk (W5.1): its panel with the sequencers' bit lights, patch bay and
// programs (with the sequencer state and the buffer, D-134), on the desk's shared audio
// context. The Whisk page adds settings; a slot runs at the engine's default settings
// (MIDI omni, bipolar SEQ CV, RESET without recall). On the desk, computer keys and MIDI
// trigger the envelopes while stopped and transpose the quantizer while running; the bay's
// MIDI IN light shows the MIDI data the slot receives.

import { EngineData, INDICATOR, Follower, WHISK } from "../../instruments/whisk/instrument";
import { bitLights } from "../../instruments/whisk/lights";
import type { EngineHost } from "../../kit/audio/host";
import type { Synth } from "../../kit/audio/synth";
import { NoteRouter } from "../../kit/input/notes";
import { ProgramStore } from "../../kit/programs/store";
import { Panel } from "../../kit/ui/panel";
import { PatchBayView } from "../../kit/ui/patchbay";
import { ProgramsView } from "../../kit/ui/programs";
import { bayOptions, type BayHooks, type SlotModule } from "../slot";
import { engineHook, type ItemHook } from "../hook";


export class WhiskModule implements SlotModule {
  private ownHook?: ItemHook;
  /** What it can do, for scenes, sequencers and SUPPER (DK14.1); made once it is built. */
  get hook(): ItemHook {
    return (this.ownHook ??= engineHook({
      slot: this.slot,
      def: WHISK,
      panel: this.panel,
      synth: () => this.synth,
      programs: () => this.programs,
      keys: () => this.synth,
    }));
  }
  readonly id = "whisk";
  readonly jacks = WHISK.jacks ?? [];
  private host?: EngineHost;
  readonly panel: Panel;
  readonly bay: PatchBayView;
  readonly programs: ProgramsView;
  synth?: Synth;
  readonly router = new NoteRouter();
  private readonly lights = [bitLights(1), bitLights(2)];
  private readonly engineData = new EngineData();
  private readonly follower: Follower;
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
        this.follower.touch(id);
        this.synth?.set(id, v);
        programs?.changed();
      },
      onAction: (id) => this.synth?.action(id),
    });
    this.follower = new Follower(this.panel);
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
      bayOptions(slot, hooks),
    );
    programs = this.programs = new ProgramsView(
      new ProgramStore(localStorage, WHISK),
      this.panel,
      (params, cables, data) => {
        const s = this.synth;
        if (!s) return this.engineData.set(data);
        const values = new Float32Array(s.patchCount);
        s.params.slice(0, s.patchCount).forEach((id, i) => (values[i] = Number(params[id])));
        void s.loadPatch(values);
        s.setCables(cables);
        hooks.ownCables(cables);
        void this.engineData.send(s, data);
      },
      this.bay,
      {
        dropdown: true,
        idSuffix: `-slot${slot + 1}`,
        data: { get: () => this.engineData.get(), set: (d) => this.engineData.set(d) },
      },
    );
  }

  get header(): HTMLElement[] {
    return [this.programs.root];
  }

  /** Reads the sequencer state and buffer back, so programs see them change. */
  private async pollData(): Promise<void> {
    const s = this.synth;
    if (s && (await this.engineData.poll(s))) this.programs.changed();
  }

  /** The desk clock reaches it as MIDI clock, which it follows as it is (DK8.14). */
  followClock(): void {}

  async attach(host: EngineHost): Promise<void> {
    if (this.synth) return;
    this.host = host;
    const s = await host.engine(this.slot, { def: WHISK });
    for (const [id, v] of this.panel.values()) s.set(id, v);
    s.setCables(this.bay.get());
    s.onIndicators = (v) => {
      this.lights[0].show(v[INDICATOR.seq1Lights]);
      this.lights[1].show(v[INDICATOR.seq2Lights]);
      this.follower.update(v);
    };
    this.synth = s;
    this.router.attach(s);
    await this.engineData.send(s, this.engineData.get());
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
    if (this.synth) void this.host?.remove(this.slot);
    this.synth = undefined;
  }
}
