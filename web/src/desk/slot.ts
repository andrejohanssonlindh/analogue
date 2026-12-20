// A desk item's contents: a panel and its patch bay, plus header controls (programs).

import type { EngineHost } from "../kit/audio/host";
import type { JackDef } from "../kit/instrument";
import type { Panel } from "../kit/ui/panel";
import type { ProgramsView } from "../kit/ui/programs";
import type { ExternalCable, PatchBayView } from "../kit/ui/patchbay";
import { PatchBayView as Bay } from "../kit/ui/patchbay";
import { Panel as PanelView } from "../kit/ui/panel";
import type { ModuleInfo } from "./modules";
import { engineHook, type ItemHook } from "./hook";
import type { NoteRouter } from "../kit/input/notes";

/** What the desk gives a module's patch bay (R2c). */
export interface BayHooks {
  /** A drag from this slot's jack `from` ended on another slot's jack `el`. */
  foreignDrop(from: JackDef, el: HTMLElement): void;
  /** The slot's own cables changed (an input it patched is no longer free for a desk cable). */
  ownCables(cables: Record<string, string>): void;
  /** The desk cables that end on this slot's jacks, for its bay's list and sockets. */
  external(): readonly ExternalCable[];
  /** This slot's bay selected a jack (or none). */
  pick(j: JackDef | undefined): void;
  /** A jack of this slot's was tapped with nothing selected in its bay: true when it
   * finished another slot's selection as a desk cable (DK8.11). */
  foreignPick(j: JackDef): boolean;
}

/** A slot's patch bay options: its id, the cable menu and the desk's hooks. */
export function bayOptions(slot: number, hooks: BayHooks) {
  return {
    id: `patchbay-${slot}`,
    menu: true,
    onForeignDrop: (from: JackDef, el: HTMLElement) => hooks.foreignDrop(from, el),
    external: () => hooks.external(),
    onPick: (j: JackDef | undefined) => hooks.pick(j),
    onForeignPick: (j: JackDef) => hooks.foreignPick(j),
  };
}

export interface SlotModule {
  readonly id: string;
  readonly jacks: readonly JackDef[];
  readonly panel: Panel;
  /** Its patch bay; none for an instrument with audio out only (DK1.4). */
  readonly bay?: PatchBayView;
  /** Extra controls for the slot's header bar. */
  readonly header: HTMLElement[];
  /** A view it can show beside its panel or hide, one header button; the desk keeps which
   * (ItemState.extra; CU1.11: Curdle's dish). `label` is the button's text, `name` the view's. */
  readonly extra?: { label: string; name: string; show(on: boolean): void };
  /** Its programs (instruments): a desk scene keeps and restores the sound through it. */
  readonly programs?: ProgramsView;
  /** What it can do, for scenes, sequencers and SUPPER (DK14.1). */
  readonly hook: ItemHook;
  /** Its MIDI in (its channel's messages), for items that take MIDI. */
  readonly router?: NoteRouter;
  /** Follow the desk clock (MIDI clock from the host, DK8.14) or the item's own; present
   * on the items that can. */
  followClock?(on: boolean): void;
  /** Start sounding in the desk's engine host (playable modules). */
  attach?(host: EngineHost): Promise<void>;
  dispose(): void;
}

/** A panel-only module: controls turn, cables patch, nothing sounds yet. */
export class PreviewModule implements SlotModule {
  readonly panel: Panel;
  readonly bay: PatchBayView;
  readonly header: HTMLElement[] = [];
  readonly jacks: readonly JackDef[];

  constructor(
    readonly id: string,
    info: ModuleInfo,
    slot: number,
    hooks: BayHooks,
  ) {
    const def = info.def!;
    this.jacks = def.jacks;
    this.panel = new PanelView({ def, look: "scale", values: false });
    this.bay = new Bay(def.jacks, (c) => hooks.ownCables(c), bayOptions(slot, hooks));
    const note = document.createElement("span");
    note.className = "slot-note";
    note.textContent = "Panel only: no sound yet";
    this.header.push(note);
    this.hook = engineHook({ slot, def, panel: this.panel, synth: () => undefined });
  }
  readonly hook: ItemHook;

  dispose(): void {}
}
