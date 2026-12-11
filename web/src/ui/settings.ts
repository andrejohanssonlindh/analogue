// P11.4: the settings sheet. The global settings of PLAN Phase 9 (D-041) on one screen,
// replacing the original's button-combination menus. Stored in localStorage; applied to
// the engine at once when audio runs, and when it starts.

import { DEFAULT_SETTINGS } from "../audio/runtime";
import type { Settings } from "../audio/synth";
import "./settings.css";

const KEY = "fivefold.settings.v1";
// Ranges from crates/engine/src/settings.rs (D-041).
const SLOP_MAX = 2;
const A4_MIN = 415;
const A4_MAX = 466;

export function loadSettings(storage: Storage = localStorage): Settings {
  try {
    const raw = JSON.parse(storage.getItem(KEY) ?? "null") as Partial<Settings> | null;
    return clampSettings({ ...DEFAULT_SETTINGS, ...(raw ?? {}) });
  } catch {
    return { ...DEFAULT_SETTINGS };
  }
}

const finite = (x: unknown, d: number) => (typeof x === "number" && Number.isFinite(x) ? x : d);
const clamp = (x: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, x));

export function clampSettings(s: Settings): Settings {
  return {
    voices: clamp(Math.round(finite(s.voices, 5)), 1, 10),
    slop: clamp(finite(s.slop, 1), 0, SLOP_MAX),
    quality: s.quality === 2 ? 2 : 4,
    stepped: s.stepped === true,
    a4Hz: clamp(finite(s.a4Hz, 440), A4_MIN, A4_MAX),
    velocity: s.velocity === true,
    midiChannel: clamp(Math.round(finite(s.midiChannel, 0)), 0, 16),
  };
}

const SLOP_WORDS = (v: number) => (v === 0 ? "ideal" : v < 0.75 ? "tight" : v <= 1.25 ? "typical" : v < 1.75 ? "loose" : "worn");

export class SettingsSheet {
  readonly button: HTMLButtonElement;
  readonly dialog: HTMLDialogElement;
  private readonly inputs: {
    voices: HTMLSelectElement;
    slop: HTMLInputElement;
    quality: HTMLSelectElement;
    stepped: HTMLSelectElement;
    a4Hz: HTMLInputElement;
    midiChannel: HTMLSelectElement;
    velocity: HTMLInputElement;
  };
  private readonly slopOut: HTMLOutputElement;

  constructor(
    private readonly current: () => Settings,
    private readonly apply: (s: Settings) => void,
    private readonly storage: Storage = localStorage,
  ) {
    this.button = document.createElement("button");
    this.button.type = "button";
    this.button.className = "settings-open";
    this.button.textContent = "Settings";
    this.dialog = document.createElement("dialog");
    this.dialog.className = "settings";
    this.dialog.setAttribute("aria-labelledby", "settings-title");
    const voiceOpts = Array.from({ length: 10 }, (_, i) => `<option value="${i + 1}">${i + 1}${i === 4 ? " (the instrument)" : ""}</option>`).join("");
    const chOpts = ['<option value="0">Omni (all channels)</option>']
      .concat(Array.from({ length: 16 }, (_, i) => `<option value="${i + 1}">${i + 1}</option>`))
      .join("");
    this.dialog.innerHTML = `
      <form method="dialog">
        <h2 id="settings-title">Settings</h2>
        <label>Voices <select name="voices">${voiceOpts}</select>
          <small>Fewer voices use less CPU.</small></label>
        <label>Analog imperfection
          <span class="settings-range"><input name="slop" type="range" min="0" max="${SLOP_MAX}" step="0.05" />
          <output></output></span>
          <small>Tolerances, drift and tuning errors: 0 ideal, 1 typical, 2 worn.</small></label>
        <label>Filter quality <select name="quality">
          <option value="4">High (4× oversampling)</option>
          <option value="2">Standard (2×, less CPU)</option></select></label>
        <label>Knob mode <select name="stepped">
          <option value="smooth">Smooth</option>
          <option value="stepped">Stepped (stored resolution)</option></select></label>
        <label>Tuning reference <span class="settings-unit"><input name="a4Hz" type="number" min="${A4_MIN}" max="${A4_MAX}" step="0.1" inputmode="decimal" /> Hz for A4</span></label>
        <label>MIDI channel <select name="midiChannel">${chOpts}</select></label>
        <label class="settings-check"><input name="velocity" type="checkbox" /> Velocity
          <small>Key velocity sets the note level (the original has none).</small></label>
        <div class="settings-buttons">
          <button type="button" data-act="reset">Reset to defaults</button>
          <button value="close">Done</button>
        </div>
      </form>`;
    const f = this.dialog.querySelector("form")!;
    const el = <T extends Element>(n: string) => f.elements.namedItem(n) as unknown as T;
    this.inputs = {
      voices: el("voices"),
      slop: el("slop"),
      quality: el("quality"),
      stepped: el("stepped"),
      a4Hz: el("a4Hz"),
      midiChannel: el("midiChannel"),
      velocity: el("velocity"),
    };
    // The visible label text is the accessible name; the hints are descriptions.
    for (const label of f.querySelectorAll("label")) {
      const hint = label.querySelector("small");
      const input = label.querySelector("input, select");
      if (hint && input) {
        hint.id = `settings-hint-${input.getAttribute("name")}`;
        input.setAttribute("aria-describedby", hint.id);
      }
    }
    this.slopOut = f.querySelector("output")!;
    for (const k of ["voices", "quality", "stepped", "midiChannel", "velocity"] as const) {
      this.inputs[k].addEventListener("change", () => this.commit());
    }
    this.inputs.slop.addEventListener("input", () => this.commit());
    this.inputs.a4Hz.addEventListener("change", () => this.commit());
    f.querySelector('[data-act="reset"]')!.addEventListener("click", () => {
      this.storage.removeItem(KEY);
      this.apply({ ...DEFAULT_SETTINGS });
      this.show(DEFAULT_SETTINGS);
    });
    this.button.addEventListener("click", () => {
      this.show(this.current());
      this.dialog.showModal();
    });
  }

  /** Add a section (e.g. the key map editor) above the buttons. */
  addSection(el: HTMLElement): void {
    this.dialog.querySelector(".settings-buttons")!.before(el);
  }

  /** Reflect settings changed elsewhere (e.g. the quality fallback). */
  refresh(): void {
    if (this.dialog.open) this.show(this.current());
  }

  private read(): Settings {
    const i = this.inputs;
    return clampSettings({
      voices: Number(i.voices.value),
      slop: Number(i.slop.value),
      quality: i.quality.value === "2" ? 2 : 4,
      stepped: i.stepped.value === "stepped",
      a4Hz: i.a4Hz.value === "" ? NaN : Number(i.a4Hz.value),
      velocity: i.velocity.checked,
      midiChannel: Number(i.midiChannel.value),
    });
  }

  private commit(): void {
    const s = this.read();
    this.storage.setItem(KEY, JSON.stringify(s));
    this.apply(s);
    this.show(s);
  }

  private show(s: Settings): void {
    const i = this.inputs;
    i.voices.value = String(s.voices);
    i.slop.value = String(s.slop);
    this.slopOut.textContent = `${s.slop.toFixed(2)} · ${SLOP_WORDS(s.slop)}`;
    i.quality.value = String(s.quality);
    i.stepped.value = s.stepped ? "stepped" : "smooth";
    if (document.activeElement !== i.a4Hz || i.a4Hz.value === "" || Number(i.a4Hz.value) !== s.a4Hz) i.a4Hz.value = String(s.a4Hz);
    i.midiChannel.value = String(s.midiChannel);
    i.velocity.checked = s.velocity;
  }
}
