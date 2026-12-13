// P15.4: Settings → Extended features (D-053). Post-original additions (the arpeggiator
// pane) stay hidden until this is on, so the default instrument is the rev3. Stored in
// the browser.

import { storageKey } from "../instrument";

const KEY = () => storageKey("extended.v1");

export function loadExtended(storage: Storage = localStorage): boolean {
  return storage.getItem(KEY()) === "true";
}

/** The switch in the settings sheet. */
export class ExtendedToggle {
  readonly root: HTMLLabelElement;
  private readonly input: HTMLInputElement;

  constructor(
    initial: boolean,
    private readonly apply: (on: boolean) => void,
    private readonly storage: Storage = localStorage,
    /** What the switch adds, for its hint (default: the arpeggiator pane). */
    hintText = "Additions that are not on the original instrument: the Arpeggiator pane.",
  ) {
    this.root = document.createElement("label");
    this.root.className = "settings-check";
    this.input = document.createElement("input");
    this.input.type = "checkbox";
    this.input.name = "extended";
    this.input.checked = initial;
    const hint = document.createElement("small");
    hint.id = "settings-hint-extended";
    hint.textContent = hintText;
    this.input.setAttribute("aria-describedby", hint.id);
    this.root.append(this.input, " Extended features", hint);
    this.input.addEventListener("change", () => {
      this.storage.setItem(KEY(), String(this.input.checked));
      this.apply(this.input.checked);
    });
  }
}
