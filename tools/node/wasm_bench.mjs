// P10.5 diagnostic: the native benchmark's work (5 voices, full modulation, 48 kHz) on
// the WASM module in Node (V8, as in Chromium), without the AudioWorklet around it.
// Usage: node tools/node/wasm_bench.mjs <module.wasm> [seconds] [quality 2|4]
import { readFileSync } from "node:fs";

const [path, secArg, qArg] = process.argv.slice(2);
const seconds = Number(secArg ?? 5);
const quality = Number(qArg ?? 4);
const ts = readFileSync(new URL("../../web/src/instruments/fivefold/dev/bench-patch.ts", import.meta.url), "utf-8");
const patch = [...ts.matchAll(/\["([a-z0-9_]+)", ([0-9.]+)\]/g)].map((m) => [m[1], Number(m[2])]);
const notes = ts.match(/BENCH_NOTES = \[([0-9, ]+)\]/)[1].split(",").map(Number);
const { instance } = await WebAssembly.instantiate(readFileSync(path), {});
const x = instance.exports;
const rate = 48_000;
let best = Infinity;
for (let run = 0; run < 4; run++) {
  x.inst_init(rate, 1, 0);
  new Float32Array(x.memory.buffer, x.inst_settings_in_ptr(), 7).set([5, 1, quality, 0, 440, 0, 0]);
  x.inst_apply_settings();
  const ids = new Map();
  for (let i = 0; i < x.inst_param_count(); i++) {
    const b = new Uint8Array(x.memory.buffer, x.inst_param_id_ptr(i), x.inst_param_id_len(i));
    ids.set(String.fromCharCode(...b), i);
  }
  for (const [id, v] of patch) x.inst_set(ids.get(id), v);
  x.inst_settle(0.2);
  for (const n of notes) x.inst_note_on(n, 100);
  const quanta = Math.round((seconds * rate) / 128);
  const t0 = performance.now();
  for (let q = 0; q < quanta; q++) x.inst_process(128);
  const wall = (performance.now() - t0) / 1000;
  if (run > 0) best = Math.min(best, wall);
}
console.log(JSON.stringify({ seconds, quality, realtime_factor: Number((seconds / best).toFixed(2)) }));
