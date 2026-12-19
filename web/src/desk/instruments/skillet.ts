// Skillet on the desk (S5.1a): its panel with the step, location and tempo lights,
// patch bay and programs (each carrying the active pattern), on the desk's shared audio
// context. The pattern memory is the instrument's own (the Skillet page's): it goes to the
// engine at start and is kept after each save. The Skillet page adds settings, MIDI and the
// computer keys as panel keys; on the desk, computer keys and MIDI play notes.

import { INDICATOR, SKILLET } from "../../instruments/skillet/instrument";
import { skilletLights } from "../../instruments/skillet/lights";
import type { EngineHost } from "../../kit/audio/host";
import type { Synth } from "../../kit/audio/synth";
import { NoteRouter } from "../../kit/input/notes";
import { memoryBlocks, MemoryStore } from "../../kit/programs/memory";
import { defaultData, type Data } from "../../kit/programs/patch";
import { ProgramStore } from "../../kit/programs/store";
import { Panel } from "../../kit/ui/panel";
import { PatchBayView } from "../../kit/ui/patchbay";
import { ProgramsView } from "../../kit/ui/programs";
import { bayOptions, type BayHooks, type SlotModule } from "../slot";
import { engineHook, type ItemHook } from "../hook";

const PATTERN_K = (SKILLET.data ?? []).findIndex((b) => b.id === "pattern");

export class SkilletModule implements SlotModule {
  private ownHook?: ItemHook;
  /** What it can do, for scenes, sequencers and SUPPER (DK14.1); made once it is built. */
  get hook(): ItemHook {
    return (this.ownHook ??= engineHook({
      slot: this.slot,
      def: SKILLET,
      panel: this.panel,
      synth: () => this.synth,
      programs: () => this.programs,
      keys: () => this.synth,
    }));
  }
  readonly id = "skillet";
  readonly jacks = SKILLET.jacks ?? [];
  private host?: EngineHost;
  readonly panel: Panel;
  readonly bay: PatchBayView;
  readonly programs: ProgramsView;
  synth?: Synth;
  readonly router = new NoteRouter();
  private readonly lights = skilletLights();
  private readonly memory = new MemoryStore(SKILLET);
  /** The active pattern as last read from the engine (or loaded with a program). */
  private active: Data = defaultData(SKILLET);
  private lastSaves = 0;
  private poll?: number;

  constructor(
    readonly slot: number,
    hooks: BayHooks,
  ) {
    let programs: ProgramsView | undefined;
    this.panel = new Panel({
      def: SKILLET,
      look: "scale",
      values: false,
      onChange: (id, v) => {
        this.synth?.set(id, v);
        programs?.changed();
      },
      onAction: (id) => this.synth?.action(id),
    });
    this.panel.root
      .querySelector<HTMLElement>('[data-control="step_1"]')
      ?.before(this.lights.location.root, this.lights.steps.root, this.lights.tempo.root);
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
      new ProgramStore(localStorage, SKILLET),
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
        if (PATTERN_K >= 0 && data.pattern) void s.setData(PATTERN_K, data.pattern);
      },
      this.bay,
      { dropdown: true, idSuffix: `-slot${slot + 1}`, data: { get: () => this.active, set: (d) => (this.active = d) } },
    );
  }

  get header(): HTMLElement[] {
    return [this.programs.root];
  }

  /** The desk clock reaches it as MIDI clock, which it follows as it is (DK8.14). */
  followClock(): void {}

  async attach(host: EngineHost): Promise<void> {
    if (this.synth) return;
    this.host = host;
    const s = await host.engine(this.slot, { def: SKILLET });
    for (const [id, v] of this.panel.values()) s.set(id, v);
    s.setCables(this.bay.get());
    const kept = this.memory.load();
    if (kept) for (const { block, k } of memoryBlocks(SKILLET)) await s.setData(k, kept[block.id]);
    if (PATTERN_K >= 0 && this.active.pattern) await s.setData(PATTERN_K, this.active.pattern);
    s.onIndicators = (v) => {
      this.lights.location.show(v[INDICATOR.location]);
      this.lights.steps.show(v[INDICATOR.steps]);
      this.lights.tempo.show(v[INDICATOR.tempo]);
      this.panel.setFlag("editing", v[INDICATOR.editing] === 1);
      const saves = v[INDICATOR.memory];
      if (saves !== this.lastSaves) {
        this.lastSaves = saves;
        if (saves > 0) void this.storeMemory();
      }
    };
    this.synth = s;
    this.router.attach(s);
    this.poll = window.setInterval(() => void this.pollPattern(), 500);
  }

  dispose(): void {
    if (this.poll !== undefined) window.clearInterval(this.poll);
    this.router.allOff("midi");
    this.router.attach(undefined);
    if (this.synth) void this.host?.remove(this.slot);
    this.synth = undefined;
  }

  private async storeMemory(): Promise<void> {
    const s = this.synth;
    if (!s) return;
    const data: Data = {};
    for (const { block, k } of memoryBlocks(SKILLET)) data[block.id] = await s.getData(k);
    this.memory.save(data);
  }

  /** Follows edits of the active pattern, so programs see it changed. */
  private async pollPattern(): Promise<void> {
    const s = this.synth;
    if (!s || PATTERN_K < 0) return;
    const now = await s.getData(PATTERN_K);
    const was = this.active.pattern;
    if (!was || now.length !== was.length || now.some((x, i) => Math.abs(x - was[i]) > 1e-4)) {
      this.active = { ...this.active, pattern: now.map((x) => Math.round(x * 1e4) / 1e4) };
      this.programs.changed();
    }
  }
}
