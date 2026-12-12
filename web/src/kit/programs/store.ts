// P11.3: program storage. Factory programs (presets/, bundled, read-only) and the
// user's own programs (localStorage). Replaces the original's bank/group/number and
// Record workflow with a named, searchable list.

import { instrument, storageKey } from "../instrument";
import { fromDict, PatchError, toDict, type Cables, type Params } from "./patch";

export interface Program {
  id: string;
  name: string;
  params: Params;
  /** Patch bay cables (instruments with jacks; empty otherwise). */
  cables: Cables;
  factory: boolean;
  category?: string;
}

/** The instrument's factory bank (InstrumentDef.factory), validated as patch files. */
function factoryPrograms(): Program[] {
  return (instrument().factory?.() ?? []).map((e) => {
    const p = fromDict(e.data);
    return { id: `factory:${e.file}`, name: p.name, params: p.params, cables: p.cables, factory: true, category: e.category };
  });
}

export class ProgramStore {
  private readonly factory = factoryPrograms();
  private user: Program[] = [];

  constructor(private readonly storage: Storage = localStorage) {
    try {
      const raw = JSON.parse(this.storage.getItem(storageKey("programs.v1")) ?? "[]") as { id: string; patch: unknown }[];
      for (const r of raw) {
        const p = fromDict(r.patch);
        this.user.push({ id: r.id, name: p.name, params: p.params, cables: p.cables, factory: false });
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
  save(id: string, params: Params, cables: Cables = {}): Program {
    const p = this.user.find((u) => u.id === id);
    if (!p) throw new Error("factory programs are read-only: use Save as");
    p.params = { ...params };
    p.cables = { ...cables };
    this.persist();
    return p;
  }

  saveAs(name: string, params: Params, cables: Cables = {}): Program {
    const p: Program = {
      id: `user:${crypto.randomUUID()}`,
      name: this.unique(name),
      params: { ...params },
      cables: { ...cables },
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
    return JSON.stringify(toDict(p.name, p.params, p.cables), null, 2) + "\n";
  }

  /** Import a patch file as a new user program. Throws PatchError with the reason. */
  importJson(text: string, fallbackName: string): Program {
    let data: unknown;
    try {
      data = JSON.parse(text);
    } catch {
      throw new PatchError("not a JSON file");
    }
    const p = fromDict(data);
    return this.saveAs(p.name || fallbackName, p.params, p.cables);
  }

  private unique(name: string, self?: string): string {
    const taken = new Set(this.all().filter((p) => p.id !== self).map((p) => p.name));
    if (!taken.has(name)) return name;
    for (let i = 2; ; i++) if (!taken.has(`${name} ${i}`)) return `${name} ${i}`;
  }

  private persist(): void {
    const raw = this.user.map((u) => ({ id: u.id, patch: toDict(u.name, u.params, u.cables) }));
    this.storage.setItem(storageKey("programs.v1"), JSON.stringify(raw));
  }
}
