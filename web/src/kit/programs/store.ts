// P11.3: program storage. Factory programs (presets/, bundled, read-only) and the
// user's own programs (localStorage). Replaces the original's bank/group/number and
// Record workflow with a named, searchable list.

import { instrument, type InstrumentDef } from "../instrument";
import { defaultData, fromDict, PatchError, toDict, type Cables, type Data, type Params } from "./patch";

export interface Program {
  id: string;
  name: string;
  params: Params;
  /** Patch bay cables (instruments with jacks; empty otherwise). */
  cables: Cables;
  /** Data blocks (instruments with InstrumentDef.data, J5a; empty otherwise). */
  data: Data;
  factory: boolean;
  category?: string;
}

/** The instrument's factory bank (InstrumentDef.factory), validated as patch files. */
function factoryPrograms(def: InstrumentDef<unknown>): Program[] {
  return (def.factory?.() ?? []).map((e) => {
    const p = fromDict(e.data, def);
    return { id: `factory:${e.file}`, name: p.name, params: p.params, cables: p.cables, data: p.data, factory: true, category: e.category };
  });
}

/** A deep copy of data blocks (programs never share arrays with the page). */
export function copyData(d: Data): Data {
  return Object.fromEntries(Object.entries(d).map(([k, v]) => [k, [...v]]));
}

export class ProgramStore {
  private readonly factory: Program[];
  private user: Program[] = [];
  private readonly key: string;

  /** `def`: the instrument (default the page's registered one, S5.1a). */
  constructor(
    private readonly storage: Storage = localStorage,
    readonly def: InstrumentDef<unknown> = instrument(),
  ) {
    this.factory = factoryPrograms(def);
    this.key = `${def.id}.programs.v1`;
    try {
      const raw = JSON.parse(this.storage.getItem(this.key) ?? "[]") as { id: string; patch: unknown }[];
      for (const r of raw) {
        const p = fromDict(r.patch, def);
        this.user.push({ id: r.id, name: p.name, params: p.params, cables: p.cables, data: p.data, factory: false });
      }
    } catch {
      this.user = []; // unreadable storage: start empty rather than fail
    }
  }

  all(): Program[] {
    return [...this.user, ...this.factory];
  }

  /** Case-insensitive match on name or category; every word must match. */
  search(query: string): Program[] {
    const words = query.toLowerCase().split(/\s+/).filter(Boolean);
    return this.all().filter((p) => {
      const hay = `${p.name} ${p.category ?? ""} ${p.factory ? "factory" : "user"}`.toLowerCase();
      return words.every((w) => hay.includes(w));
    });
  }

  get(id: string): Program | undefined {
    return this.all().find((p) => p.id === id);
  }

  /** Overwrite a user program's values (factory programs are read-only). */
  save(id: string, params: Params, cables: Cables = {}, data: Data = defaultData(this.def)): Program {
    const p = this.user.find((u) => u.id === id);
    if (!p) throw new Error("factory programs are read-only: use Save as");
    p.params = { ...params };
    p.cables = { ...cables };
    p.data = copyData(data);
    this.persist();
    return p;
  }

  saveAs(name: string, params: Params, cables: Cables = {}, data: Data = defaultData(this.def)): Program {
    const p: Program = {
      id: `user:${crypto.randomUUID()}`,
      name: this.unique(name),
      params: { ...params },
      cables: { ...cables },
      data: copyData(data),
      factory: false,
    };
    this.user.unshift(p);
    this.persist();
    return p;
  }

  rename(id: string, name: string): Program {
    const p = this.user.find((u) => u.id === id);
    if (!p) throw new Error("factory programs cannot be renamed: duplicate first");
    p.name = this.unique(name.trim() || p.name, id);
    this.persist();
    return p;
  }

  remove(id: string): void {
    this.user = this.user.filter((u) => u.id !== id);
    this.persist();
  }

  exportJson(id: string): string {
    const p = this.get(id);
    if (!p) throw new Error("no such program");
    return JSON.stringify(toDict(p.name, p.params, p.cables, p.data, this.def), null, 2) + "\n";
  }

  /** Import a patch file as a new user program. Throws PatchError with the reason. */
  importJson(text: string, fallbackName: string): Program {
    let data: unknown;
    try {
      data = JSON.parse(text);
    } catch {
      throw new PatchError("not a JSON file");
    }
    const p = fromDict(data, this.def);
    return this.saveAs(p.name || fallbackName, p.params, p.cables, p.data);
  }

  private unique(name: string, self?: string): string {
    const taken = new Set(this.all().filter((p) => p.id !== self).map((p) => p.name));
    if (!taken.has(name)) return name;
    for (let i = 2; ; i++) if (!taken.has(`${name} ${i}`)) return `${name} ${i}`;
  }

  private persist(): void {
    const raw = this.user.map((u) => ({ id: u.id, patch: toDict(u.name, u.params, u.cables, u.data, this.def) }));
    this.storage.setItem(this.key, JSON.stringify(raw));
  }
}
