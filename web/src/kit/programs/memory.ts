// S5.2: an instrument's own memory (controls.json data blocks with `memory`, such as a
// sequencer's pattern banks): kept in localStorage across sessions, and exported or
// imported as a whole as a file "<instrument>-memory", version 1, {"data": {block: [..]}}.
// It is not part of programs (patch.ts `blocks()` leaves memory blocks out).

import { instrument, type DataBlockDef } from "../instrument";
import { PatchError, readBlocks, type Data } from "./patch";

export const MEMORY_VERSION = 1;

/** The registered instrument's memory blocks, with their engine index (the `data` order). */
export function memoryBlocks(): { block: DataBlockDef; k: number }[] {
  return (instrument().data ?? []).flatMap((block, k) => (block.memory ? [{ block, k }] : []));
}

export const memoryFormat = () => `${instrument().id}-memory`;

/** A memory file's text, validated: every memory block (missing ones at their defaults). */
export function parseMemory(text: string): Data {
  let o: unknown;
  try {
    o = JSON.parse(text);
  } catch {
    throw new PatchError("not a JSON file");
  }
  if (typeof o !== "object" || o === null || Array.isArray(o)) throw new PatchError("not a memory file");
  const d = o as Record<string, unknown>;
  if (d.format !== memoryFormat()) throw new PatchError(`format must be "${memoryFormat()}"`);
  if (d.version !== MEMORY_VERSION) throw new PatchError(`version must be ${MEMORY_VERSION}`);
  const extra = Object.keys(d).filter((k) => !["format", "version", "data"].includes(k));
  if (extra.length) throw new PatchError(`unknown keys ${extra.sort().join(", ")}`);
  return readBlocks(d.data ?? {}, memoryBlocks().map((m) => m.block));
}

export function memoryText(data: Data): string {
  const blocks = Object.fromEntries(memoryBlocks().map(({ block }) => [block.id, data[block.id]]));
  return JSON.stringify({ format: memoryFormat(), version: MEMORY_VERSION, data: blocks }) + "\n";
}

/** The memory kept in localStorage under "<instrument>.memory.v1". */
export class MemoryStore {
  constructor(private readonly key = `${instrument().id}.memory.v1`) {}

  /** The stored memory, or null when none is kept (or it no longer validates). */
  load(): Data | null {
    const text = localStorage.getItem(this.key);
    if (!text) return null;
    try {
      return parseMemory(text);
    } catch {
      return null;
    }
  }

  save(data: Data): void {
    localStorage.setItem(this.key, memoryText(data));
  }

  clear(): void {
    localStorage.removeItem(this.key);
  }
}
