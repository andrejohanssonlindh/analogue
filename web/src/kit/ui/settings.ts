// P11.4: the settings sheet. A dialog behind a "Settings" button: the instrument's
// global settings (its SettingsForm), then sections other kit parts add (key map,
// extended features), then Reset and Done. Stored in localStorage per instrument;
// applied at once when audio runs, and when it starts.

import { instrument, storageKey } from "../instrument";
import "./settings.css";

/** The instrument's settings fields (instruments/<id>/settings.ts). */
export interface SettingsForm<S> {
  /** Field markup: `<label>`s with named inputs; a `<small>` in a label is its hint. */
  html: string;
  read(f: HTMLFormElement): S;
  show(f: HTMLFormElement, s: S): void;
  /** Fields that apply while being dragged ("input" events), e.g. range sliders. */
  live?: readonly string[];
  /** Once, after the fields are built: wire buttons inside them (e.g. the seed's). */
  wire?(f: HTMLFormElement): void;
}

const key = () => storageKey("settings.v1");

/** Stored settings of the page's instrument, clamped; its defaults if none. */
export function loadSettings<S>(storage: Storage = localStorage): S {
  const def = instrument<S>().settings;
  try {
    const raw = JSON.parse(storage.getItem(key()) ?? "null") as Partial<S> | null;
    return def.clamp({ ...def.defaults, ...(raw ?? {}) });
  } catch {
    return { ...def.defaults };
  }
}

export class SettingsSheet<S> {
  readonly button: HTMLButtonElement;
  readonly dialog: HTMLDialogElement;
  private readonly form: HTMLFormElement;

  constructor(
    private readonly current: () => S,
    private readonly apply: (s: S) => void,
    private readonly fields: SettingsForm<S>,
    private readonly storage: Storage = localStorage,
  ) {
    this.button = document.createElement("button");
    this.button.type = "button";
    this.button.className = "settings-open";
    this.button.textContent = "Settings";
    this.dialog = document.createElement("dialog");
    this.dialog.className = "settings";
    this.dialog.setAttribute("aria-labelledby", "settings-title");
    this.dialog.innerHTML = `
      <form method="dialog">
        <h2 id="settings-title">Settings</h2>
        <div class="settings-fields">${fields.html}</div>
        <div class="settings-buttons">
          <button type="button" data-act="reset">Reset to defaults</button>
          <button value="close">Done</button>
        </div>
      </form>`;
    this.form = this.dialog.querySelector("form")!;
    const box = this.form.querySelector(".settings-fields")!;
    // The visible label text is the accessible name; the hints are descriptions.
    for (const label of box.querySelectorAll("label")) {
      const hint = label.querySelector("small");
      const input = label.querySelector("input, select");
      if (hint && input) {
        hint.id = `settings-hint-${input.getAttribute("name")}`;
        input.setAttribute("aria-describedby", hint.id);
      }
    }
    fields.wire?.(this.form);
    const live = new Set(fields.live ?? []);
    box.addEventListener("change", (e) => {
      if (!live.has((e.target as HTMLInputElement).name)) this.commit();
    });
    box.addEventListener("input", (e) => {
      if (live.has((e.target as HTMLInputElement).name)) this.commit();
    });
    this.form.querySelector('[data-act="reset"]')!.addEventListener("click", () => {
      this.storage.removeItem(key());
      const d = { ...instrument<S>().settings.defaults };
      this.apply(d);
      this.fields.show(this.form, d);
    });
    this.button.addEventListener("click", () => {
      this.fields.show(this.form, this.current());
      this.dialog.showModal();
    });
  }

  /** Add a section (e.g. the key map editor) above the buttons. */
  addSection(el: HTMLElement): void {
    this.dialog.querySelector(".settings-buttons")!.before(el);
  }

  /** Reflect settings changed elsewhere (e.g. the quality fallback). */
  refresh(): void {
    if (this.dialog.open) this.fields.show(this.form, this.current());
  }

  private commit(): void {
    const s = instrument<S>().settings.clamp(this.fields.read(this.form));
    this.storage.setItem(key(), JSON.stringify(s));
    this.apply(s);
    this.fields.show(this.form, s);
  }
}
