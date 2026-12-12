// P14.6: user key map for the computer keyboard. Keys are stored by KeyboardEvent.code
// (the key's position as the OS reports it), so a mapping learned on a custom layout or
// firmware stays put whatever characters the keys type. Stored in localStorage.

export const NOTE_KEYS = 17; // C to E an octave up, as the default row

export interface KeyMap {
  /** One code per note, from the C of the current octave upwards. */
  notes: string[];
  octaveDown: string;
  octaveUp: string;
  /** What each code printed when it was learned (for display); optional. */
  labels: Record<string, string>;
}

export const DEFAULT_KEYMAP: KeyMap = {
  notes: [
    "KeyA", "KeyW", "KeyS", "KeyE", "KeyD", "KeyF", "KeyT", "KeyG", "KeyY", "KeyH", "KeyU", "KeyJ",
    "KeyK", "KeyO", "KeyL", "KeyP", "Semicolon",
  ],
  octaveDown: "KeyZ",
  octaveUp: "KeyX",
  labels: {},
};

// One key map for every instrument: it describes the computer keyboard, not the
// instrument. Before the kit, an instrument kept it under "<instrument id>.keymap.v1";
// a map found there moves to `STORE` on load.
const STORE = "kit.keymap.v1";
const isOldStore = (k: string) => k !== STORE && /^[a-z0-9-]+\.keymap\.v1$/.test(k);
const oldStores = (storage: Storage): string[] =>
  Array.from({ length: storage.length }, (_, i) => storage.key(i) ?? "").filter(isOldStore);

function migrate(storage: Storage): void {
  if (storage.getItem(STORE) !== null) return;
  for (const k of oldStores(storage)) {
    const v = storage.getItem(k);
    if (v === null) continue;
    storage.setItem(STORE, v);
    storage.removeItem(k);
    return;
  }
}

/** Keys that cannot be learned: they leave the editor, move focus or are modifiers the
 * keyboard handler ignores (it skips events with Ctrl, Alt or Meta held). */
export const RESERVED = new Set([
  "", "Escape", "Tab", "ControlLeft", "ControlRight", "AltLeft", "AltRight", "MetaLeft", "MetaRight",
  "OSLeft", "OSRight", "ContextMenu", "CapsLock", "NumLock", "Fn",
]);

export const copyKeyMap = (m: KeyMap): KeyMap => ({ ...m, notes: [...m.notes], labels: { ...m.labels } });

/** The slots in order: notes, then octave down, octave up. */
export const slots = (m: KeyMap): string[] => [...m.notes, m.octaveDown, m.octaveUp];

function fromSlots(codes: string[], labels: Record<string, string>): KeyMap {
  return { notes: codes.slice(0, NOTE_KEYS), octaveDown: codes[NOTE_KEYS], octaveUp: codes[NOTE_KEYS + 1], labels };
}

/** A usable map: right length, strings, no reserved keys, every key used once. */
export function validKeyMap(x: unknown): x is KeyMap {
  if (!x || typeof x !== "object") return false;
  const m = x as KeyMap;
  if (!Array.isArray(m.notes) || m.notes.length !== NOTE_KEYS) return false;
  const all = slots(m);
  if (!all.every((c) => typeof c === "string" && !RESERVED.has(c))) return false;
  if (new Set(all).size !== all.length) return false;
  return m.labels === undefined || (typeof m.labels === "object" && m.labels !== null);
}

export function loadKeyMap(storage: Storage = localStorage): KeyMap {
  try {
    migrate(storage);
    const raw = JSON.parse(storage.getItem(STORE) ?? "null") as unknown;
    if (validKeyMap(raw)) {
      const labels: Record<string, string> = {};
      for (const [k, v] of Object.entries(raw.labels ?? {})) if (typeof v === "string") labels[k] = v;
      return { ...copyKeyMap(raw), labels };
    }
  } catch {
    // fall through to the default
  }
  return copyKeyMap(DEFAULT_KEYMAP);
}

export function saveKeyMap(m: KeyMap, storage: Storage = localStorage): void {
  storage.setItem(STORE, JSON.stringify(m));
}

export function clearKeyMap(storage: Storage = localStorage): void {
  storage.removeItem(STORE);
  for (const k of oldStores(storage)) storage.removeItem(k);
}

/** Put `code` in slot `i`. A key used by another slot moves there in exchange, so every
 * key stays used once. */
export function assign(m: KeyMap, i: number, code: string, label?: string): KeyMap {
  const codes = slots(m);
  const j = codes.indexOf(code);
  if (j >= 0 && j !== i) codes[j] = codes[i];
  codes[i] = code;
  const labels = { ...m.labels };
  if (label) labels[code] = label;
  return fromSlots(codes, labels);
}

const PUNCT: Record<string, string> = {
  Semicolon: ";", Quote: "'", Comma: ",", Period: ".", Slash: "/", Backslash: "\\",
  BracketLeft: "[", BracketRight: "]", Minus: "-", Equal: "=", Backquote: "`", IntlBackslash: "<",
  Space: "Space", Enter: "Enter", Backspace: "⌫", ShiftLeft: "Shift", ShiftRight: "Shift",
  ArrowLeft: "←", ArrowRight: "→", ArrowUp: "↑", ArrowDown: "↓",
};

/** A short name for a key: what it printed when learned, else one derived from the code. */
export function keyLabel(m: KeyMap, code: string): string {
  const learned = m.labels[code];
  if (learned) return learned;
  if (/^Key[A-Z]$/.test(code)) return code.slice(3);
  if (/^Digit\d$/.test(code)) return code.slice(5);
  if (/^Numpad/.test(code)) return `Num ${code.slice(6)}`;
  return PUNCT[code] ?? code;
}

/** A label from a keydown: the printed character, upper-cased, when there is one. */
export function eventLabel(e: KeyboardEvent): string | undefined {
  return e.key.length === 1 && e.key !== " " ? e.key.toUpperCase() : undefined;
}
