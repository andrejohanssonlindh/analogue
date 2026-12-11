// P10.5 diagnostic: the native benchmark's work (5 voices, full modulation, 48 kHz) on
// the WASM module in Node (V8, as in Chromium), without the AudioWorklet around it.
// Usage: node tools/node/wasm_bench.mjs <module.wasm> [seconds] [quality 2|4]
import { readFileSync } from "node:fs";

const [path, secArg, qArg] = process.argv.slice(2);
const seconds = Number(secArg ?? 5);
const quality = Number(qArg ?? 4);
const ts = readFileSync(new URL("../../web/src/dev/bench-patch.ts", import.meta.url), "utf-8");
const patch = [...ts.matchAll(/\["([a-z0-9_]+)", ([0-9.]+)\]/g)].map((m) => [m[1], Number(m[2])]);
const notes = ts.match(/BENCH_NOTES = \[([0-9, ]+)\]/)[1].split(",").map(Number);
const { instance } = await WebAssembly.instantiate(readFileSync(path), {});
const x = instance.exports;
const rate = 48_000;
let best = Infinity;
for (let run = 0; run < 4; run++) {
  x.fivefold_init(rate, 1, 0);
  x.fivefold_set_settings(5, 1, quality, 0, 440, 0, 0);
  const ids = new Map();
  for (let i = 0; i < x.fivefold_param_count(); i++) {
    const b = new Uint8Array(x.memory.buffer, x.fivefold_param_id_ptr(i), x.fivefold_param_id_len(i));
    ids.set(String.fromCharCode(...b), i);
  }
  for (const [id, v] of patch) x.fivefold_set(ids.get(id), v);
  x.fivefold_settle(0.2);
  for (const n of notes) x.fivefold_note_on(n, 100);
  const quanta = Math.round((seconds * rate) / 128);
  const t0 = performance.now();
  for (let q = 0; q < quanta; q++) x.fivefold_process(128);
  const wall = (performance.now() - t0) / 1000;
  if (run > 0) best = Math.min(best, wall);
}
console.log(JSON.stringify({ seconds, quality, realtime_factor: Number((seconds / best).toFixed(2)) }));
