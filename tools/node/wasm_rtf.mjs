// Real-time factor of an instrument's WASM module in Node (V8): seconds of audio
// rendered per second of wall time, in 128-frame blocks at 48 kHz, with a note-on every
// 125 ms so the voice is always busy. Any module built with kit::export_wasm! (ABI 10).
// Usage: node tools/node/wasm_rtf.mjs <module.wasm> [--seconds 20] [--rate 48000]
// Prints JSON: {"seconds": .., "wall_s": .., "rtf": ..}. The best of three runs is
// reported (the first warms up the JIT).
import { readFileSync } from "node:fs";

const [wasmPath, ...rest] = process.argv.slice(2);
const opt = { seconds: 20, rate: 48_000 };
for (let i = 0; i < rest.length; i += 2) opt[rest[i].replace(/^--/, "")] = Number(rest[i + 1]);

const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
const x = instance.exports;
if (x.inst_abi_version() !== 10) throw new Error("ABI 10 expected");

function run() {
  if (!x.inst_init(opt.rate, 1, 0)) throw new Error("init");
  const frames = Math.round(opt.seconds * opt.rate);
  const every = Math.round(0.125 * opt.rate);
  const t0 = performance.now();
  let next = 0;
  for (let pos = 0; pos < frames; pos += 128) {
    if (pos >= next) {
      x.inst_note_on(36 + ((pos / every) % 24), 110);
      next += every;
    }
    x.inst_process(Math.min(128, frames - pos));
  }
  return (performance.now() - t0) / 1000;
}
const wall = Math.min(run(), run(), run());
console.log(JSON.stringify({ seconds: opt.seconds, wall_s: wall, rtf: opt.seconds / wall }));
