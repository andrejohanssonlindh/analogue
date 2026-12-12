// P10.6: render a patch + events file with the WASM module, the way crates/render does it
// natively (same order: init, settings, patch, settle; events applied at the frame
// round(t * rate), blocks split at events and at 128 frames). Output: raw f32 LE mono.
// Usage: node tools/node/wasm_render.mjs <module.wasm> <patch.json> <events.json> <out.f32>
//          [--rate 48000] [--seed 0] [--settle 0.5] [--quality 2|4] [--voices 5] [--slop 1]
import { readFileSync, writeFileSync } from "node:fs";

const [wasmPath, patchPath, eventsPath, outPath, ...rest] = process.argv.slice(2);
const opt = { rate: 48_000, seed: 0n, settle: 0.5, quality: 4, voices: 5, slop: 1 };
for (let i = 0; i < rest.length; i += 2) {
  const k = rest[i].replace(/^--/, "");
  if (!(k in opt)) throw new Error(`unknown option ${rest[i]}`);
  opt[k] = k === "seed" ? BigInt(rest[i + 1]) : Number(rest[i + 1]);
}
const root = new URL("../../", import.meta.url);
const init = JSON.parse(readFileSync(new URL("spec/init_patch.json", root), "utf-8")).params;
const patch = JSON.parse(readFileSync(patchPath, "utf-8"));
const events = JSON.parse(readFileSync(eventsPath, "utf-8"));

const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
const x = instance.exports;
if (x.inst_abi_version() !== 4) throw new Error("ABI 4 expected");
if (!x.inst_init(opt.rate, Number(opt.seed & 0xffffffffn), Number(opt.seed >> 32n))) throw new Error("init");
new Float32Array(x.memory.buffer, x.inst_settings_in_ptr(), x.inst_setting_count()).set([opt.voices, opt.slop, opt.quality, 0, 440, 0, 0]);
x.inst_apply_settings();
const ids = [];
for (let i = 0; i < x.inst_param_count(); i++) {
  const b = new Uint8Array(x.memory.buffer, x.inst_param_id_ptr(i), x.inst_param_id_len(i));
  ids.push(String.fromCharCode(...b));
}
const index = new Map(ids.map((id, i) => [id, i]));
const num = (v) => (typeof v === "boolean" ? Number(v) : v);
const patchIn = new Float32Array(x.memory.buffer, x.inst_patch_in_ptr(), x.inst_patch_count());
for (let i = 0; i < patchIn.length; i++) patchIn[i] = num({ ...init, ...patch.params }[ids[i]]);
if (!x.inst_load_patch()) throw new Error("load_patch");
x.inst_settle(opt.settle);

const evs = events.events;
const at = (e) => Math.round(e.t * opt.rate);
const frames = Math.round(events.duration_s * opt.rate);
const out = new Float32Array(frames);
let pos = 0;
let next = 0;
while (pos < frames) {
  while (next < evs.length && at(evs[next]) <= pos) {
    const e = evs[next++];
    if (e.type === "note_on") x.inst_note_on(e.note, e.velocity ?? 100);
    else if (e.type === "note_off") x.inst_note_off(e.note);
    else if (e.type === "retune") x.inst_set(index.get("retune"), 1);
    else if (e.type === "set") {
      if (!x.inst_set(index.get(e.id), num(e.value))) throw new Error(`set ${e.id}`);
    } else throw new Error(`event type ${e.type}`);
  }
  const untilEvent = next < evs.length ? at(evs[next]) - pos : Infinity;
  const n = Math.min(128, frames - pos, untilEvent);
  x.inst_process(n);
  out.set(new Float32Array(x.memory.buffer, x.inst_out_ptr(), n), pos);
  pos += n;
}
writeFileSync(outPath, Buffer.from(out.buffer));
