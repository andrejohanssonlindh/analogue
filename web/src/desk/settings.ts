// DK8.12: the desk's Settings sheet: knob values (a bubble while a knob is pointed at or
// turned, or the values under every instrument's knobs) and the computer keyboard's keys
// (the store the instrument pages share, P14.6). Kept in localStorage.

import type { KeyMap } from "../kit/input/keymap";
import { KeyMapEditor } from "../kit/ui/keymap";
import "../kit/ui/settings.css";

export type KnobValues = "touch" | "always";
export interface DeskSettings {
  values: KnobValues;
}

const KEY = "desk.settings.v1";

export function loadDeskSettings(storage: Storage = localStorage): DeskSettings {
  try {
    const raw = JSON.parse(storage.getItem(KEY) ?? "null") as Partial<DeskSettings> | null;
    return { values: raw?.values === "always" ? "always" : "touch" };
  } catch {
    return { values: "touch" };
  }
}

export class DeskSettingsSheet {
  readonly button: HTMLButtonElement;
  readonly dialog: HTMLDialogElement;
  private readonly keys: KeyMapEditor;

  constructor(
    private settings: DeskSettings,
    private readonly apply: (s: DeskSettings) => void,
    keyMap: KeyMap,
    applyKeys: (m: KeyMap) => void,
    private readonly storage: Storage = localStorage,
  ) {
    this.button = document.createElement("button");
    this.button.type = "button";
    this.button.className = "desk-settings-open";
    this.button.textContent = "Settings";
    this.dialog = document.createElement("dialog");
    this.dialog.className = "settings";
    this.dialog.setAttribute("aria-labelledby", "desk-settings-title");
    this.dialog.innerHTML = `
      <form method="dialog">
        <h2 id="desk-settings-title">Settings</h2>
        <div class="settings-fields">
          <label>Knob values
            <select name="values" aria-describedby="desk-settings-values-hint">
              <option value="touch">In a bubble while pointed at or turned</option>
              <option value="always">Always, under every instrument's knobs</option>
            </select>
            <small id="desk-settings-values-hint">Effects always show theirs.</small></label>
        </div>
        <div class="settings-buttons">
          <button value="close">Done</button>
        </div>
      </form>`;
    const select = this.dialog.querySelector<HTMLSelectElement>('select[name="values"]')!;
    select.addEventListener("change", () => {
      this.settings = { ...this.settings, values: select.value === "always" ? "always" : "touch" };
      this.storage.setItem(KEY, JSON.stringify(this.settings));
      this.apply(this.settings);
    });
    this.keys = new KeyMapEditor(keyMap, applyKeys, storage);
    this.dialog.querySelector(".settings-buttons")!.before(this.keys.root);
    this.dialog.addEventListener("close", () => this.keys.stop());
    this.button.addEventListener("click", () => {
      select.value = this.settings.values;
      this.dialog.showModal();
    });
  }
}
