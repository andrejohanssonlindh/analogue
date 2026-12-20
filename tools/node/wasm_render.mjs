// P10.6: render a patch + events file with the WASM module, the way crates/render does it
// natively (same order: init, settings, patch, settle; events applied at the frame
// round(t * rate), blocks split at events and at 128 frames). Output: raw f32 LE, mono, or
// interleaved left/right for an engine with stereo out (inst_audio_out_channels 2, CU1.4).
// Any instrument module built with kit::export_wasm! (ABI 11).
// Usage: node tools/node/wasm_render.mjs <module.wasm> <patch.json> <events.json> <out.f32>
//          [--rate 48000] [--seed 0] [--settle 0.5] [--init <init_patch.json>]
//          [--settings v0,v1,...]      every setting, in the engine's SETTINGS order
//          [--controls <controls.json>] jack and data block ids, for a patch with cables
//          (format v2) or data (v3)
//          [--quality 2|4] [--voices 5] [--slop 1]   Fivefold shorthands (settings 0-2)
import { readFileSync, writeFileSync } from "node:fs";

const [wasmPath, patchPath, eventsPath, outPath, ...rest] = process.argv.slice(2);
const root = new URL("../../", import.meta.url);
const opt = { rate: 48_000, seed: 0n, settle: 0.5, init: new URL("spec/init_patch.json", root), settings: null, controls: null };
const SHORT = { voices: 0, slop: 1, quality: 2 };
const short = [];
for (let i = 0; i < rest.length; i += 2) {
  const k = rest[i].replace(/^--/, "");
  const v = rest[i + 1];
  if (k in SHORT) short.push([SHORT[k], Number(v)]);
  else if (!(k in opt)) throw new Error(`unknown option ${rest[i]}`);
  else if (k === "seed") opt.seed = BigInt(v);
  else if (k === "init" || k === "controls") opt[k] = v;
  else if (k === "settings") opt.settings = v.split(",").map(Number);
  else opt[k] = Number(v);
}
const init = JSON.parse(readFileSync(opt.init, "utf-8")).params;
const patch = JSON.parse(readFileSync(patchPath, "utf-8"));
const events = JSON.parse(readFileSync(eventsPath, "utf-8"));

const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
const x = instance.exports;
if (x.inst_abi_version() !== 11) throw new Error("ABI 11 expected");
if (!x.inst_init(opt.rate, Number(opt.seed & 0xffffffffn), Number(opt.seed >> 32n))) throw new Error("init");
// Settings: the engine's defaults, then --settings, then the shorthands.
const settings = Array.from({ length: x.inst_setting_count() }, (_, k) => x.inst_setting(k));
if (opt.settings) {
  if (opt.settings.length !== settings.length) throw new Error(`--settings needs ${settings.length} values`);
  settings.splice(0, settings.length, ...opt.settings);
}
for (const [k, v] of short) settings[k] = v;
new Float32Array(x.memory.buffer, x.inst_settings_in_ptr(), settings.length).set(settings);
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
// Cables (D-070): jack ids to the engine's indices, the controls.json order.
const cables = Object.entries(patch.cables ?? {});
if (cables.length) {
  if (!opt.controls) throw new Error("a patch with cables needs --controls <controls.json>");
  const jacks = JSON.parse(readFileSync(opt.controls, "utf-8")).jacks ?? [];
  const ins = jacks.filter((j) => j.direction === "in").map((j) => j.id);
  const outs = jacks.filter((j) => j.direction === "out").map((j) => j.id);
  if (ins.length !== x.inst_jack_in_count() || outs.length !== x.inst_jack_out_count()) throw new Error("jacks differ");
  for (const [i, o] of cables) {
    if (!ins.includes(i) || !outs.includes(o)) throw new Error(`cable ${i} <- ${o}`);
    x.inst_set_cable(ins.indexOf(i), outs.indexOf(o));
  }
}
// Data blocks (format v3, J5): block ids to the engine's indices, the controls.json order.
const data = Object.entries(patch.data ?? {});
if (data.length) {
  if (!opt.controls) throw new Error("a patch with data needs --controls <controls.json>");
  const ids = (JSON.parse(readFileSync(opt.controls, "utf-8")).data ?? []).map((b) => b.id);
  if (ids.length !== x.inst_data_count()) throw new Error("data blocks differ");
  for (const [id, values] of data) {
    const k = ids.indexOf(id);
    if (k < 0 || values.length !== x.inst_data_len(k)) throw new Error(`data ${id}`);
    new Float32Array(x.memory.buffer, x.inst_data_ptr(), values.length).set(values);
    if (!x.inst_set_data(k)) throw new Error(`data ${id} refused`);
  }
}
x.inst_settle(opt.settle);

// In time order, as crates/render sorts them (a stable sort keeps same-time events in order).
const evs = [...events.events].sort((a, b) => a.t - b.t);
const at = (e) => Math.round(e.t * opt.rate);
const frames = Math.round(events.duration_s * opt.rate);
// The output buffer holds the left channel, then the right one at BLOCK (kit MAX_FRAMES).
const BLOCK = 128;
const channels = x.inst_audio_out_channels();
const out = new Float32Array(frames * channels);
let pos = 0;
let next = 0;
while (pos < frames) {
  while (next < evs.length && at(evs[next]) <= pos) {
    const e = evs[next++];
    if (e.type === "note_on") x.inst_note_on(e.note, e.velocity ?? 100);
    else if (e.type === "note_off") x.inst_note_off(e.note);
    else if (e.type === "retune") x.inst_set(index.get("retune"), 1);
    else if (e.type === "midi" && !e.data?.length) x.inst_midi_realtime(e.status);
    else if (e.type === "midi") {
      // A channel message or song position (J4), as crates/render applies it.
      const [d1, d2 = 0] = e.data;
      const s = e.status === 0xf2 ? 0xf2 : e.status & 0xf0;
      if (s === 0x80 || (s === 0x90 && d2 === 0)) x.inst_note_off(d1);
      else if (s === 0x90) x.inst_note_on(d1, d2);
      else x.inst_midi_message(s, d1 | (d2 << 8));
    }
    else if (e.type === "action") {
      if (!index.has(e.id)) throw new Error(`action ${e.id}`);
      x.inst_set(index.get(e.id), 1);
    }
    else if (e.type === "set") {
      if (!x.inst_set(index.get(e.id), num(e.value))) throw new Error(`set ${e.id}`);
    } else throw new Error(`event type ${e.type}`);
  }
  const untilEvent = next < evs.length ? at(evs[next]) - pos : Infinity;
  const n = Math.min(128, frames - pos, untilEvent);
  x.inst_process(n);
  if (channels === 1) out.set(new Float32Array(x.memory.buffer, x.inst_out_ptr(), n), pos);
  else {
    const b = new Float32Array(x.memory.buffer, x.inst_out_ptr(), 2 * BLOCK);
    for (let f = 0; f < n; f++) {
      out[2 * (pos + f)] = b[f];
      out[2 * (pos + f) + 1] = b[BLOCK + f];
    }
  }
  pos += n;
}
writeFileSync(outPath, Buffer.from(out.buffer));
