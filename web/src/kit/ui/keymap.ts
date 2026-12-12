// P14.6: key map editor in the settings sheet. Click a slot, press the key you want (by
// position, KeyboardEvent.code); "Learn all in order" walks every slot. Esc cancels.
// A key already in use swaps places with the slot's old key.

import {
  assign,
  clearKeyMap,
  copyKeyMap,
  DEFAULT_KEYMAP,
  eventLabel,
  keyLabel,
  NOTE_KEYS,
  RESERVED,
  saveKeyMap,
  slots,
  type KeyMap,
} from "../input/keymap";

const NAMES = ["C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B"];
/** Slot names: notes from the octave's C (a prime marks the octave above), then the shifts. */
export const SLOT_NAMES = [
  ...Array.from({ length: NOTE_KEYS }, (_, i) => NAMES[i % 12] + (i >= 12 ? "′" : "")),
  "Octave down",
  "Octave up",
];

/** The help line under the keyboard strip. */
export function keyHelp(m: KeyMap): string {
  const notes = m.notes.slice(0, 13).map((c) => keyLabel(m, c)).join(" ");
  return `Computer keyboard: ${notes} … play, ${keyLabel(m, m.octaveDown)} / ${keyLabel(m, m.octaveUp)} octave down / up.`;
}

export class KeyMapEditor {
  readonly root: HTMLFieldSetElement;
  private map: KeyMap;
  private readonly buttons: HTMLButtonElement[] = [];
  private readonly prompt: HTMLElement;
  private queue: number[] = [];

  constructor(
    initial: KeyMap,
    private readonly apply: (m: KeyMap) => void,
    private readonly storage: Storage = localStorage,
  ) {
    this.map = copyKeyMap(initial);
    this.root = document.createElement("fieldset");
    this.root.className = "keymap";
    const legend = document.createElement("legend");
    legend.textContent = "Computer keyboard keys";
    const hint = document.createElement("small");
    hint.id = "keymap-hint";
    hint.textContent = "Choose a note, then press the key to play it. Keys are kept by position, so this works with any layout.";
    const grid = document.createElement("div");
    grid.className = "keymap-grid";
    SLOT_NAMES.forEach((_, i) => {
      const b = document.createElement("button");
      b.type = "button";
      b.className = "keymap-key";
      b.dataset.slot = String(i);
      b.setAttribute("aria-describedby", hint.id);
      b.addEventListener("click", () => this.listen([i]));
      this.buttons.push(b);
      grid.append(b);
    });
    const actions = document.createElement("div");
    actions.className = "keymap-actions";
    const learn = this.action("Learn all in order", () => this.listen(SLOT_NAMES.map((_, i) => i)));
    const reset = this.action("Default keys", () => {
      this.stop();
      clearKeyMap(this.storage);
      this.map = copyKeyMap(DEFAULT_KEYMAP);
      this.apply(this.map);
      this.paint();
    });
    actions.append(learn, reset);
    this.prompt = document.createElement("p");
    this.prompt.className = "keymap-prompt";
    this.prompt.setAttribute("role", "status");
    this.root.append(legend, hint, grid, actions, this.prompt);
    // Capture phase on the editor: a key being learned never reaches the note handler
    // on window, nor the dialog's Escape-to-close.
    this.root.addEventListener("keydown", (e) => this.onKey(e), true);
    this.paint();
  }

  /** The sheet closed: stop listening. */
  stop(): void {
    this.queue = [];
    this.paint();
  }

  private action(text: string, f: () => void): HTMLButtonElement {
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = text;
    b.addEventListener("click", f);
    return b;
  }

  private listen(order: number[]): void {
    this.queue = order;
    this.paint();
    this.buttons[order[0]].focus();
  }

  private onKey(e: KeyboardEvent): void {
    if (this.queue.length === 0) return;
    if (e.code === "Tab") {
      this.stop(); // let focus move on
      return;
    }
    e.preventDefault();
    e.stopPropagation();
    if (e.repeat) return;
    if (e.code === "Escape") {
      this.stop();
      return;
    }
    if (RESERVED.has(e.code)) {
      this.prompt.textContent = `${e.key || e.code} can't be used. Press another key, or Esc to stop.`;
      return;
    }
    const i = this.queue.shift()!;
    this.map = assign(this.map, i, e.code, eventLabel(e));
    saveKeyMap(this.map, this.storage);
    this.apply(this.map);
    this.paint();
    if (this.queue.length) this.buttons[this.queue[0]].focus();
  }

  private paint(): void {
    const codes = slots(this.map);
    const active = this.queue[0];
    this.buttons.forEach((b, i) => {
      const key = keyLabel(this.map, codes[i]);
      const waiting = i === active;
      // The name is the content ("C: A"); the colon is for screen readers only.
      b.innerHTML = `<span class="keymap-note"></span><span class="keymap-sep">: </span><span class="keymap-code"></span>`;
      b.children[0].textContent = SLOT_NAMES[i];
      b.children[2].textContent = waiting ? "…" : key;
      b.classList.toggle("listening", waiting);
    });
    this.prompt.textContent =
      active === undefined ? "" : `Press the key for ${SLOT_NAMES[active]}. Esc stops.`;
  }
}
