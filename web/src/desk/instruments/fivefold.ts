// Fivefold as a desk item (DK1.4): its panel and programs on the desk's engine host, played
// from MIDI and the keyboard. Audio out only: it has no patch bay. Its page
// (instruments/fivefold/main.ts) adds settings, the key map and the extended panes; on the
// desk those panes stay hidden, as they are by default on its page.

import { FIVEFOLD } from "../../instruments/fivefold/instrument";
import type { EngineHost } from "../../kit/audio/host";
import type { Synth } from "../../kit/audio/synth";
import { NoteRouter } from "../../kit/input/notes";
import { Panel } from "../../kit/ui/panel";
import { ProgramStore } from "../../kit/programs/store";
import { ProgramsView } from "../../kit/ui/programs";
import type { SlotModule } from "../slot";
import { engineHook, type ItemHook } from "../hook";

export class FivefoldModule implements SlotModule {
  private ownHook?: ItemHook;
  /** What it can do, for scenes, sequencers and SUPPER (DK14.1); made once it is built. */
  get hook(): ItemHook {
    return (this.ownHook ??= engineHook({
      slot: this.slot,
      def: FIVEFOLD,
      panel: this.panel,
      synth: () => this.synth,
      programs: () => this.programs,
      keys: () => this.synth,
    }));
  }
  readonly id = "fivefold";
  readonly jacks = [];
  readonly panel: Panel;
  readonly programs: ProgramsView;
  synth?: Synth;
  readonly router = new NoteRouter();
  private host?: EngineHost;

  constructor(readonly slot: number) {
    let programs: ProgramsView | undefined;
    this.panel = new Panel({
      def: FIVEFOLD,
      onChange: (id, v) => {
        this.router.control(id, v);
        programs?.changed();
      },
      onAction: (id) => this.synth?.action(id),
    });
    programs = this.programs = new ProgramsView(
      new ProgramStore(localStorage, FIVEFOLD),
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
  }

  get header(): HTMLElement[] {
    return [this.programs.root];
  }

  async attach(host: EngineHost): Promise<void> {
    if (this.synth) return;
    this.host = host;
    const s = await host.engine(this.slot, { def: FIVEFOLD });
    for (const [id, v] of this.panel.values()) s.set(id, v);
    this.synth = s;
    this.router.attach(s);
  }

  dispose(): void {
    this.router.allOff("midi");
    this.router.attach(undefined);
    if (this.synth) void this.host?.remove(this.slot);
    this.synth = undefined;
  }
}
