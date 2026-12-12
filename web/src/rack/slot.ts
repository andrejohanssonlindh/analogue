// A rack slot's contents: a panel and its patch bay, plus header controls (programs).

import type { Panel } from "../kit/ui/panel";
import type { PatchBayView } from "../kit/ui/patchbay";
import { PatchBayView as Bay } from "../kit/ui/patchbay";
import { Panel as PanelView } from "../kit/ui/panel";
import type { ModuleInfo } from "./modules";

export interface SlotModule {
  readonly id: string;
  readonly panel: Panel;
  readonly bay: PatchBayView;
  /** Extra controls for the slot's header bar. */
  readonly header: HTMLElement[];
  /** Start sounding on the rack's audio context (playable modules). */
  attach?(ctx: AudioContext, out: AudioNode): Promise<void>;
  dispose(): void;
}

/** A panel-only module: controls turn, cables patch, nothing sounds yet. */
export class PreviewModule implements SlotModule {
  readonly panel: Panel;
  readonly bay: PatchBayView;
  readonly header: HTMLElement[] = [];

  constructor(
    readonly id: string,
    info: ModuleInfo,
    slot: number,
  ) {
    const def = info.def!;
    this.panel = new PanelView({ def, look: "scale", values: false });
    this.bay = new Bay(def.jacks, () => {}, { id: `patchbay-${slot}`, menu: true });
    const note = document.createElement("span");
    note.className = "slot-note";
    note.textContent = "Panel only: no sound yet";
    this.header.push(note);
  }

  dispose(): void {}
}
