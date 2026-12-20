// Curdle as a desk item (CU1.5): its panel and programs on the desk's engine host, played
// from MIDI and the keyboard. Audio out only (stereo): it has no patch bay. Its page
// (instruments/curdle/main.ts) adds settings and the key map; a slot runs at the engine's
// default settings (4 voices). The dish (the swarms drawn live) is its extra view, below
// the panel behind the header's Dish button (CU1.11).

import { CURDLE } from "../../instruments/curdle/instrument";
import { Dish } from "../../instruments/curdle/dish";
import type { EngineHost } from "../../kit/audio/host";
import type { Synth } from "../../kit/audio/synth";
import { NoteRouter } from "../../kit/input/notes";
import { Panel } from "../../kit/ui/panel";
import { ProgramStore } from "../../kit/programs/store";
import { ProgramsView } from "../../kit/ui/programs";
import type { SlotModule } from "../slot";
import { engineHook, type ItemHook } from "../hook";

export class CurdleModule implements SlotModule {
  private ownHook?: ItemHook;
  /** What it can do, for scenes, sequencers and SUPPER (DK14.1); made once it is built. */
  get hook(): ItemHook {
    return (this.ownHook ??= engineHook({
      slot: this.slot,
      def: CURDLE,
      panel: this.panel,
      synth: () => this.synth,
      programs: () => this.programs,
      keys: () => this.synth,
    }));
  }
  readonly id = "curdle";
  readonly jacks = [];
  readonly panel: Panel;
  readonly programs: ProgramsView;
  synth?: Synth;
  readonly router = new NoteRouter();
  private host?: EngineHost;
  private readonly dish: Dish;
  private dishShown = false;
  readonly extra = {
    label: "◉ Dish",
    name: "the dish",
    show: (on: boolean) => {
      this.dishShown = on;
      this.dish.root.hidden = !on;
      if (on) {
        this.dish.resize();
        if (this.synth?.indicators.length) this.dish.update(this.synth.indicators);
      }
    },
  };

  constructor(readonly slot: number) {
    let programs: ProgramsView | undefined;
    this.panel = new Panel({
      def: CURDLE,
      onChange: (id, v) => {
        this.router.control(id, v);
        programs?.changed();
      },
      onAction: (id) => this.synth?.action(id),
    });
    programs = this.programs = new ProgramsView(
      new ProgramStore(localStorage, CURDLE),
      this.panel,
      (params) => {
        const s = this.synth;
        if (!s) return; // the panel holds the values; they are sent when audio starts
        const values = new Float32Array(s.patchCount);
        s.params.slice(0, s.patchCount).forEach((id, i) => (values[i] = Number(params[id])));
        void s.loadPatch(values);
      },
      undefined,
      { dropdown: true, idSuffix: `-slot${slot + 1}` },
    );
    this.dish = new Dish(`dish-title-slot${slot + 1}`);
    this.dish.root.hidden = true;
    this.panel.root.append(this.dish.root);
  }

  get header(): HTMLElement[] {
    return [this.programs.root];
  }

  async attach(host: EngineHost): Promise<void> {
    if (this.synth) return;
    this.host = host;
    const s = await host.engine(this.slot, { def: CURDLE });
    for (const [id, v] of this.panel.values()) s.set(id, v);
    this.synth = s;
    this.router.attach(s);
    // Only a shown dish draws.
    s.onIndicators = (v) => {
      if (this.dishShown) this.dish.update(v);
    };
  }

  dispose(): void {
    this.router.allOff("midi");
    this.router.attach(undefined);
    this.dish.dispose();
    if (this.synth) void this.host?.remove(this.slot);
    this.synth = undefined;
  }
}
