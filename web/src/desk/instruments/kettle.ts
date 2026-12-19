// Kettle on the desk (D-075): its panel, step lights, patch bay and programs, on the
// desk's shared audio context. The Kettle page (instruments/kettle/main.ts) adds MIDI,
// settings and MIDI out; the desk gives every item the same compact face.

import { INDICATOR, KETTLE, STEPS } from "../../instruments/kettle/instrument";
import { stepLights } from "../../instruments/kettle/lights";
import type { EngineHost } from "../../kit/audio/host";
import type { Synth } from "../../kit/audio/synth";
import { NoteRouter } from "../../kit/input/notes";
import { physical } from "../../kit/ui/format";
import { Panel } from "../../kit/ui/panel";
import { PatchBayView } from "../../kit/ui/patchbay";
import { ProgramStore } from "../../kit/programs/store";
import { ProgramsView } from "../../kit/ui/programs";
import { bayOptions, type BayHooks, type SlotModule } from "../slot";
import { engineHook, type ItemHook } from "../hook";

export class KettleModule implements SlotModule {
  private ownHook?: ItemHook;
  /** What it can do, for scenes, sequencers and SUPPER (DK14.1); made once it is built. */
  get hook(): ItemHook {
    return (this.ownHook ??= engineHook({
      slot: this.slot,
      def: KETTLE,
      panel: this.panel,
      synth: () => this.synth,
      programs: () => this.programs,
      keys: () => this.synth,
      steps: { steps: STEPS, light: INDICATOR.step },
    }));
  }
  readonly id = "kettle";
  readonly jacks = KETTLE.jacks ?? [];
  private host?: EngineHost;
  readonly panel: Panel;
  readonly bay: PatchBayView;
  readonly programs: ProgramsView;
  synth?: Synth;
  /** MIDI for this slot (R3): its own router, so channels reach their own Kettle. */
  readonly router = new NoteRouter();
  private readonly lights = stepLights(STEPS);
  /** Following the desk clock (DK8.14): the engine's clock source is MIDI. */
  private clocked = false;

  constructor(
    readonly slot: number,
    hooks: BayHooks,
  ) {
    let programs: ProgramsView | undefined;
    this.panel = new Panel({
      def: KETTLE,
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
      first.before(this.lights.root);
      this.showStep(0);
    }
    this.bay = new PatchBayView(
      KETTLE.jacks ?? [],
      (cables) => {
        this.synth?.setCables(cables);
        hooks.ownCables(this.bay.get());
        programs?.changed();
      },
      bayOptions(slot, hooks),
    );
    programs = this.programs = new ProgramsView(
      new ProgramStore(localStorage, KETTLE),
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

  /** The desk clock reaches Kettle as MIDI clock, which it follows with its clock source
   * on MIDI (its other settings at their defaults, as on the desk before). */
  followClock(on: boolean): void {
    this.clocked = on;
    void this.synth?.setSettings(this.clockSettings());
  }

  private clockSettings() {
    return { ...KETTLE.settings.defaults, clockSource: this.clocked ? ("midi" as const) : ("internal" as const) };
  }

  async attach(host: EngineHost): Promise<void> {
    if (this.synth) return;
    this.host = host;
    const s = await host.engine(this.slot, { def: KETTLE });
    for (const [id, v] of this.panel.values()) s.set(id, v);
    s.setCables(this.bay.get());
    if (this.clocked) void s.setSettings(this.clockSettings());
    s.onIndicators = (v) => {
      this.showStep(v[INDICATOR.step]);
      this.panel.set("run", v[INDICATOR.running] === 1);
    };
    this.synth = s;
    this.router.attach(s);
  }

  dispose(): void {
    this.router.allOff("midi");
    this.router.attach(undefined);
    if (this.synth) void this.host?.remove(this.slot);
    this.synth = undefined;
  }

  private showStep(step: number): void {
    this.lights.show(step);
  }
}
