// DK2.4: desk scenes. A scene is a named snapshot of the whole desk: its items and their
// places, each item's sound (program, knobs, patch bay cables, data), the desk and audio
// cables with their send levels, and LEVEL. Scenes are kept in IndexedDB (database
// "desk", store "scenes"). Load and Clear first keep the desk as "previous desk (auto)".
// Export writes a scene file (<name>.desk.json); Import reads one, checks every part
// (items, cable ends, each patch and control) before anything changes, and refuses a bad
// file; a scene is stored only once it is on the desk.

import { tempoProblem, type Tempo } from "./tempo";
import type { AudioCable } from "../kit/audio/graph";
import type { DeskCable } from "./cables";

export const AUTO = "previous desk (auto)";
const FORMAT = "desk-scene";
/** 2 from DK2.6: only what is wired to OUTPUT is heard. A version 1 scene played an item
 * with no audio cable out straight into the mix; it is read with `wireUnwired` set. */
const VERSION = 2;

export interface SceneItem {
  slot: number;
  kind: string;
  x: number;
  y: number;
  midi: string;
  theme: string;
  /** Its patch bay on the left (DK8.4). */
  bay?: "left";
  /** It follows the desk clock (DK8.14). */
  clock?: "desk";
}

/** One item's sound: an instrument's program snapshot, or plain control values. */
export interface ItemSound {
  program?: string;
  patch?: unknown;
  values?: Record<string, number | boolean>;
  /** A pedal face's own state (TANGLE's pattern history, DK5.1, D-168). */
  face?: unknown;
}

export interface Scene {
  format: typeof FORMAT;
  version: typeof VERSION;
  name: string;
  desk: { items: SceneItem[]; theme: string };
  cables: DeskCable[];
  audio: AudioCable[];
  output: { level: number };
  states: Record<string, ItemSound>;
  /** The transport's tempo and source (DK4.3a); absent in older scenes. */
  transport?: Tempo;
  /** A version 1 scene (before DK2.6): the desk wires its items with no audio cable out
   * to OUTPUT, as they were heard (D-200). Never written. */
  wireUnwired?: true;
}

/** What the desk checks in a scene: the parts only the page knows. Each returns why a
 * part is wrong, or null. */
export interface SceneRules {
  item(it: SceneItem): string | null;
  theme(id: string): boolean;
  /** An item's sound (a patch for its instrument, or values of its own controls). */
  sound(kind: string, s: ItemSound): string | null;
  /** A desk (CV) cable: both ends are jacks the items have, out to in. */
  cable(c: DeskCable, kindAt: ReadonlyMap<number, string>): string | null;
  /** The audio cables: each end an item's audio jack, no loop. */
  audio(cables: AudioCable[], kindAt: ReadonlyMap<number, string>): string | null;
}

export class SceneError extends Error {}

const isObj = (v: unknown): v is Record<string, unknown> => typeof v === "object" && v !== null && !Array.isArray(v);

/** Check a scene from storage or a file; throws a SceneError naming what is wrong. */
export function parseScene(raw: unknown, rules: SceneRules): Scene {
  const no = (why: string): never => {
    throw new SceneError(why);
  };
  if (!isObj(raw) || raw.format !== FORMAT) no("not a desk scene file");
  const r = raw as Record<string, unknown>;
  if (r.version !== VERSION && r.version !== 1) no(`version ${String(r.version)} is not one this page reads (1 or ${VERSION})`);
  const name = typeof r.name === "string" && r.name.trim() ? r.name.trim().slice(0, 60) : no("it has no name");
  const desk = isObj(r.desk) ? r.desk : no("it has no desk");
  if (!Array.isArray(desk.items)) no("it has no items");
  const theme = typeof desk.theme === "string" && rules.theme(desk.theme) ? desk.theme : no(`unknown desk theme ${String(desk.theme)}`);
  const used = new Set<number>();
  const items = (desk.items as unknown[]).map((v, k) => {
    if (!isObj(v)) no(`item ${k + 1} is not an item`);
    const it = v as unknown as SceneItem;
    const why = rules.item(it);
    if (why) no(`item ${k + 1} (${String(it.kind)}): ${why}`);
    if (used.has(it.slot)) no(`two items in slot ${it.slot}`);
    used.add(it.slot);
    return { slot: it.slot, kind: it.kind, x: it.x, y: it.y, midi: it.midi, theme: it.theme, ...(it.bay === "left" ? { bay: "left" as const } : {}), ...(it.clock === "desk" ? { clock: "desk" as const } : {}) };
  });
  const kindAt = new Map(items.map((it) => [it.slot, it.kind]));
  const cables = Array.isArray(r.cables) ? r.cables : no("it has no desk cables");
  const plugged = new Set<string>();
  const desks = cables.map((c, k) => {
    const ok = isObj(c) && Number.isInteger(c.from) && Number.isInteger(c.to) && typeof c.out === "string" && typeof c.inp === "string";
    if (!ok) no(`desk cable ${k + 1} is broken`);
    const x = c as unknown as DeskCable;
    const why = rules.cable(x, kindAt);
    if (why) no(`desk cable ${k + 1}: ${why}`);
    // An input takes one plug.
    const at = `${x.to}:${x.inp}`;
    if (plugged.has(at)) no(`desk cable ${k + 1}: a second plug in one input`);
    plugged.add(at);
    return { from: x.from, out: x.out, to: x.to, inp: x.inp };
  });
  const audioRaw = Array.isArray(r.audio) ? r.audio : no("it has no audio cables");
  const audio = audioRaw.map((c, k) => {
    if (!isObj(c) || !Number.isInteger(c.from) || !Number.isInteger(c.to) || typeof c.gain !== "number") no(`audio cable ${k + 1} is broken`);
    const x = c as unknown as AudioCable;
    if (x.port !== undefined && !Number.isInteger(x.port)) no(`audio cable ${k + 1} is broken`);
    return x.port ? { from: x.from, to: x.to, gain: x.gain, port: x.port } : { from: x.from, to: x.to, gain: x.gain };
  });
  const bad = rules.audio(audio, kindAt);
  if (bad) no(`audio cables: ${bad}`);
  const out = isObj(r.output) ? r.output : no("it has no output");
  const level = typeof out.level === "number" && Number.isFinite(out.level) && out.level >= -60 && out.level <= 6 ? out.level : no("its LEVEL is out of range");
  const statesRaw = isObj(r.states) ? r.states : no("it has no item sounds");
  const states: Record<string, ItemSound> = {};
  for (const [key, v] of Object.entries(statesRaw)) {
    if (String(Number(key)) !== key) no(`a sound under slot key ${key}`);
    const kind = kindAt.get(Number(key));
    if (!kind) no(`a sound for slot ${key}, which has no item`);
    if (!isObj(v)) no(`the sound for slot ${key} is broken`);
    const s = v as ItemSound;
    const why = rules.sound(kind!, s);
    if (why) no(`the sound for slot ${key} (${kind}): ${why}`);
    states[key] = s;
  }
  let transport: Tempo | undefined;
  if (r.transport !== undefined) {
    const why = tempoProblem(r.transport);
    if (why) no(`its transport: ${why}`);
    const t = r.transport as Tempo;
    transport = { bpm: t.bpm, source: t.source };
  }
  return {
    format: FORMAT,
    version: VERSION,
    name,
    desk: { items, theme },
    cables: desks,
    audio,
    output: { level },
    states,
    ...(transport ? { transport } : {}),
    ...(r.version === 1 ? { wireUnwired: true as const } : {}),
  };
}

/** A new scene object (the desk fills it in). */
export function scene(name: string, parts: Omit<Scene, "format" | "version" | "name">): Scene {
  return { format: FORMAT, version: VERSION, name, ...parts };
}

/** Scenes in IndexedDB, keyed by name. */
export class SceneStore {
  private db?: Promise<IDBDatabase>;

  private open(): Promise<IDBDatabase> {
    this.db ??= new Promise((resolve, reject) => {
      const req = indexedDB.open("desk", 1);
      req.onupgradeneeded = () => req.result.createObjectStore("scenes", { keyPath: "name" });
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => reject(req.error ?? new Error("IndexedDB would not open"));
    });
    return this.db;
  }

  private async run<T>(mode: IDBTransactionMode, f: (s: IDBObjectStore) => IDBRequest<T>): Promise<T> {
    const db = await this.open();
    return new Promise((resolve, reject) => {
      const req = f(db.transaction("scenes", mode).objectStore("scenes"));
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => reject(req.error ?? new Error("IndexedDB request failed"));
    });
  }

  async names(): Promise<string[]> {
    const keys = await this.run("readonly", (s) => s.getAllKeys());
    return keys.map(String).sort((a, b) => (a === AUTO ? -1 : b === AUTO ? 1 : a.localeCompare(b)));
  }
  get(name: string): Promise<unknown> {
    return this.run("readonly", (s) => s.get(name));
  }
  async put(s: Scene): Promise<void> {
    await this.run("readwrite", (st) => st.put(s));
  }
  async delete(name: string): Promise<void> {
    await this.run("readwrite", (s) => s.delete(name));
  }
}

/** What the Scenes control asks of the desk. */
export interface SceneHost {
  /** The desk now, as a scene called `name`. */
  capture(name: string): Scene;
  /** Put a (checked) scene on the desk. */
  apply(s: Scene): void;
  /** The empty desk (Clear). */
  empty(): Scene;
  rules: SceneRules;
}

/** The Scenes control in the top bar: a toggle that names the current scene, and a group
 * with the list, a name, and Load / Save / Save as / Clear desk / Delete / Export /
 * Import. */
export class ScenesView {
  readonly root: HTMLElement;
  readonly message: HTMLElement;
  private readonly toggle: HTMLButtonElement;
  private readonly body: HTMLElement;
  private readonly select: HTMLSelectElement;
  private readonly nameInput: HTMLInputElement;
  private current: string | undefined;
  private deleting: { name: string; until: number } | undefined;
  private busy = Promise.resolve();

  constructor(
    private readonly host: SceneHost,
    private readonly store = new SceneStore(),
    private readonly key = "desk.scene.v1",
  ) {
    this.current = localStorage.getItem(key) ?? undefined;
    this.root = document.createElement("div");
    this.root.className = "desk-scenes";
    this.root.innerHTML = `
      <button type="button" class="desk-scene-toggle" aria-expanded="false" aria-controls="desk-scene-body"></button>
      <div id="desk-scene-body" class="desk-scene-body" role="group" aria-label="Scenes" hidden>
        <select aria-label="Scenes"></select>
        <input type="text" aria-label="Scene name" placeholder="Scene name" maxlength="60" />
        <div class="desk-scene-buttons"></div>
        <input id="desk-scene-import" type="file" accept=".json,application/json" hidden />
      </div>
      <p class="desk-scene-msg" role="status"></p>`;
    this.toggle = this.root.querySelector(".desk-scene-toggle")!;
    this.body = this.root.querySelector(".desk-scene-body")!;
    this.select = this.root.querySelector("select")!;
    this.nameInput = this.root.querySelector('input[type="text"]')!;
    this.message = this.root.querySelector(".desk-scene-msg")!;
    const file = this.root.querySelector<HTMLInputElement>("#desk-scene-import")!;
    const bar = this.root.querySelector(".desk-scene-buttons")!;
    const add = (label: string, fn: () => Promise<void> | void) => {
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = label;
      b.addEventListener("click", () => this.queue(fn));
      bar.append(b);
    };
    add("Load", () => this.load());
    add("Save", () => this.save());
    add("Save as", () => this.saveAs());
    add("Clear desk", () => this.clear());
    add("Delete", () => this.remove());
    add("Export", () => this.exportFile());
    add("Import", () => file.click());
    file.addEventListener("change", () => {
      const f = file.files?.[0];
      file.value = "";
      if (f) this.queue(async () => this.importText(await f.text()));
    });
    this.toggle.addEventListener("click", () => this.show(this.body.hidden !== false));
    this.root.addEventListener("keydown", (e) => {
      if (e.key === "Escape" && !this.body.hidden) {
        e.preventDefault();
        this.show(false);
        this.toggle.focus();
      }
    });
    this.title();
    this.queue(() => this.list());
  }

  private show(on: boolean): void {
    this.body.hidden = !on;
    this.toggle.setAttribute("aria-expanded", String(on));
  }

  private title(): void {
    this.toggle.innerHTML = "";
    this.toggle.append(`Scene: ${this.current ?? "none"} `);
    const caret = document.createElement("span");
    caret.setAttribute("aria-hidden", "true");
    caret.textContent = "▾";
    this.toggle.append(caret);
    this.nameInput.value = this.current ?? "";
  }

  private setCurrent(name: string | undefined): void {
    this.current = name;
    if (name === undefined) localStorage.removeItem(this.key);
    else localStorage.setItem(this.key, name);
    this.title();
  }

  /** One action at a time, in order; an error shows as the message. */
  private queue(fn: () => Promise<void> | void): void {
    this.busy = this.busy.then(async () => {
      try {
        await fn();
      } catch (e) {
        this.say(e instanceof SceneError ? `Not a desk scene: ${e.message}.` : String(e instanceof Error ? e.message : e));
      }
    });
  }

  private say(text: string): void {
    this.message.textContent = text;
  }

  private async list(select?: string): Promise<void> {
    const names = await this.store.names();
    const keep = select ?? this.select.value;
    this.select.replaceChildren(...names.map((n) => new Option(n, n)));
    if (names.includes(keep)) this.select.value = keep;
    else if (this.current && names.includes(this.current)) this.select.value = this.current;
  }

  /** Put `s` on the desk, then keep the desk as it was as the automatic scene: only once
   * the new one is on (a failed load keeps the old automatic scene, DK2.5a). */
  private async swap(s: Scene): Promise<void> {
    const previous = this.host.capture(AUTO);
    this.host.apply(s);
    await this.store.put(previous);
  }

  /** The stored scenes' names (SUPPER's scene picker, DK14.5). */
  sceneNames(): Promise<string[]> {
    return this.store.names().then((n) => n.filter((x) => x !== AUTO));
  }

  /** Load stored scene `name` as Load does, after `adjust` (SUPPER keeps itself on the desk,
   * DK14.5). False when it is gone or broken (the desk stays as it is). */
  async loadNamed(name: string, adjust: (s: Scene) => Scene = (s) => s): Promise<boolean> {
    const raw = await this.store.get(name);
    if (raw === undefined) {
      this.say(`“${name}” is gone.`);
      return false;
    }
    let s: Scene;
    try {
      s = adjust(parseScene(raw, this.host.rules));
    } catch (e) {
      this.say(`“${name}” is broken (${e instanceof Error ? e.message : String(e)}).`);
      return false;
    }
    await this.swap(s);
    this.setCurrent(name);
    await this.list(name);
    this.say(`Loaded “${name}”.`);
    return true;
  }

  private async load(): Promise<void> {
    const name = this.select.value;
    if (!name) return this.say("No scene to load: save one first.");
    const raw = await this.store.get(name);
    if (raw === undefined) return this.say(`“${name}” is gone.`);
    const s = parseScene(raw, this.host.rules);
    await this.swap(s);
    this.setCurrent(name);
    await this.list(name);
    this.say(`Loaded “${name}”.`);
  }

  private async put(name: string): Promise<void> {
    await this.store.put(this.host.capture(name));
    this.setCurrent(name);
    await this.list(name);
    this.say(`Saved “${name}”.`);
  }

  private async save(): Promise<void> {
    if (!this.current) return this.say("Name the scene and use Save as first.");
    await this.put(this.current);
  }

  private async saveAs(): Promise<void> {
    const name = this.nameInput.value.trim().slice(0, 60) || "Untitled";
    if (name === AUTO) return this.say("That name is the automatic one: pick another.");
    await this.put(name);
  }

  private async clear(): Promise<void> {
    await this.swap(this.host.empty());
    this.setCurrent(undefined);
    await this.list();
    this.say(`Cleared the desk (“${AUTO}” has it).`);
  }

  private async remove(): Promise<void> {
    const name = this.select.value;
    if (!name) return;
    const d = this.deleting;
    if (!d || d.name !== name || performance.now() > d.until) {
      this.deleting = { name, until: performance.now() + 5000 };
      return this.say(`Press Delete again to delete “${name}”.`);
    }
    this.deleting = undefined;
    await this.store.delete(name);
    if (this.current === name) this.setCurrent(undefined);
    await this.list();
    this.say(`Deleted “${name}”.`);
  }

  private exportFile(): void {
    const name = this.current ?? (this.nameInput.value.trim() || "Desk");
    const json = JSON.stringify(this.host.capture(name), null, 2) + "\n";
    const url = URL.createObjectURL(new Blob([json], { type: "application/json" }));
    const a = document.createElement("a");
    a.href = url;
    a.download = `${name.replace(/[\\/:*?"<>|]/g, "_")}.desk.json`;
    document.body.append(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
    this.say(`Exported “${name}”.`);
  }

  private async importText(text: string): Promise<void> {
    let raw: unknown;
    try {
      raw = JSON.parse(text);
    } catch {
      throw new SceneError("the file is not JSON");
    }
    const s = parseScene(raw, this.host.rules);
    if (s.name === AUTO) s.name = "Imported desk";
    await this.swap(s);
    // A version 1 scene is kept as the desk now has it: wired to the Output (DK2.6).
    await this.store.put(s.wireUnwired ? this.host.capture(s.name) : s);
    this.setCurrent(s.name);
    await this.list(s.name);
    this.say(`Imported “${s.name}”.`);
  }
}
