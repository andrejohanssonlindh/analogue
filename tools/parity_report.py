#!/usr/bin/env python3
"""P10.6: native/WASM parity. Renders the same patch, events, seed and settings with the
native render CLI and with the WASM module (tools/node/wasm_render.mjs, in Node's V8)
and reports the largest sample difference per case. Threshold: parity.max_abs_diff
(tests/thresholds.toml).

Per instrument (K0.2): CASES maps each instrument id to its cases; the committed report
and metric are Fivefold's.

Usage: tools/parity_report.py [--instrument ID] [--write]   (--write updates
reports/parity.json and reports/metrics/parity.json)
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
import soundfile as sf

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(Path(__file__).resolve().parent))
import instruments  # noqa: E402

# A busy patch: every waveform, sync, poly-mod and wheel-mod to every destination,
# resonance, noise, envelopes moving.
BUSY = {
    "osc_a_saw": True, "osc_a_pulse": True, "osc_a_sync": True, "osc_b_saw": True,
    "osc_b_tri": True, "osc_b_pulse": True, "mix_osc_b": 7.0, "mix_noise": 3.0,
    "filter_cutoff": 5.0, "filter_resonance": 7.0, "filter_env_amount": 5.0,
    "filter_kbd": True, "filter_attack": 3.0, "filter_decay": 6.0, "filter_sustain": 4.0,
    "pmod_osc_b": 4.0, "pmod_filt_env": 4.0, "pmod_freq_a": True, "pmod_pw_a": True,
    "pmod_filter": True, "wmod_freq_a": True, "wmod_freq_b": True, "wmod_pw_a": True,
    "wmod_pw_b": True, "wmod_filter": True, "wmod_source_mix": 3.0, "lfo_freq": 6.0,
    "lfo_tri": True, "lfo_saw": True,
}


def _events_live() -> dict:
    """Init patch; the busy patch arrives as `set` events (smoothed knobs), then chords,
    wheels, a knob move mid-note, note-offs at odd frames and a retune."""
    ev = [{"t": 0.0, "type": "set", "id": k, "value": v} for k, v in BUSY.items()]
    ev += [{"t": 0.01, "type": "note_on", "note": n, "velocity": 90} for n in (48, 55, 60, 64, 67)]
    ev += [
        {"t": 0.4, "type": "set", "id": "mod_wheel", "value": 0.6},
        {"t": 0.55, "type": "set", "id": "pitch_wheel", "value": -0.4},
        {"t": 0.7, "type": "set", "id": "filter_cutoff", "value": 2.5},
        {"t": 0.90137, "type": "note_off", "note": 60},
        {"t": 0.95, "type": "note_on", "note": 72},
        {"t": 1.20011, "type": "note_off", "note": 48},
        {"t": 1.3, "type": "retune"},
        {"t": 1.35, "type": "note_on", "note": 57, "velocity": 30},
        {"t": 1.7, "type": "note_off", "note": 57},
    ]
    return {"duration_s": 2.0, "events": ev}


def _events_program() -> dict:
    ev = [{"t": 0.0, "type": "note_on", "note": n} for n in (36, 43, 52, 59, 62, 66, 69, 74)]
    ev += [{"t": 0.8, "type": "note_off", "note": n} for n in (36, 52, 69)]
    ev += [{"t": 1.0, "type": "note_on", "note": 40}]
    return {"duration_s": 1.5, "events": ev}


FIVEFOLD_CASES = [
    # name, params loaded as the patch, events, render options
    ("live-sets-48k-4x", {}, _events_live(),
     {"rate": 48000, "seed": 7, "settle": 0.5, "quality": 4, "voices": 5, "slop": 1.0}),
    ("program-44k1-2x-8v-slop2", dict(BUSY), _events_program(),
     {"rate": 44100, "seed": 1234567890123, "settle": 1.0, "quality": 2, "voices": 8, "slop": 2.0}),
    ("unison-96k-4x", {**BUSY, "unison": True, "glide": 3.0}, _events_live(),
     {"rate": 96000, "seed": 3, "settle": 0.3,
      "settings": {"quality": 4, "voices": 5, "slop": 0.5, "stepped": 1, "a4_hz": 432}}),
]


def _events_kettle_seq() -> dict:
    ev = [{"t": 0.0, "type": "set", "id": "run", "value": 1},
          {"t": 0.31, "type": "set", "id": "tempo", "value": 6.0},
          {"t": 0.52, "type": "action", "id": "advance"},
          {"t": 0.8, "type": "set", "id": "run", "value": 0},
          {"t": 0.9, "type": "note_on", "note": 67, "velocity": 90},
          {"t": 1.05, "type": "action", "id": "trigger"}]
    return {"duration_s": 1.3, "events": ev}


def _events_kettle_midi() -> dict:
    ev = [{"t": 0.05, "type": "midi", "status": 250}]
    ev += [{"t": round(0.06 + k * 0.0208333, 6), "type": "midi", "status": 248} for k in range(40)]
    ev += [{"t": 0.95, "type": "midi", "status": 252}]
    return {"duration_s": 1.1, "events": ev}


KETTLE_BUSY = {"fm_amount": 3.0, "hard_sync": True, "vco2_level": 5.0, "noise_level": 2.0, "noise_pink": True,
               "vcf_resonance": 6.0, "vcf_noise_mod": 3.0, "pitch_2": 7.0, "pitch_5": 2.5, "velocity_3": 4.0}

KETTLE_CASES = [
    # The sequencer, transport, a play-mode note and cables (VCO 2 into its own FM,
    # the VCF EG into VCO 1's pitch, the trigger out into the tempo).
    ("seq-cables-44k1", dict(KETTLE_BUSY), _events_kettle_seq(),
     {"rate": 44100, "seed": 11, "settle": 0.2,
      "cables": {"in_fm_amount": "out_vco2", "in_vco1_cv": "out_vcf_eg", "in_tempo": "out_trigger"}}),
    # MIDI clock at 120 BPM (24 ppqn) with Clock Scale 1/16, at 96 kHz.
    ("midi-clock-96k", dict(KETTLE_BUSY), _events_kettle_midi(),
     {"rate": 96000, "seed": 12, "settle": 0.2, "settings": {"clock_source": 1}}),
]


def _events_skillet() -> dict:
    ev = [{"t": 0.0, "type": "note_on", "note": 48, "velocity": 100},
          {"t": 0.2, "type": "note_on", "note": 55, "velocity": 90},
          {"t": 0.35, "type": "midi", "status": 224, "data": [0, 96]},
          {"t": 0.4, "type": "note_off", "note": 55},
          {"t": 0.5, "type": "set", "id": "vcf_cutoff", "value": 7.5},
          {"t": 0.6, "type": "midi", "status": 176, "data": [101, 0]},
          {"t": 0.6, "type": "midi", "status": 176, "data": [100, 0]},
          {"t": 0.6, "type": "midi", "status": 176, "data": [6, 2]},
          {"t": 0.7, "type": "note_off", "note": 48},
          {"t": 0.8, "type": "note_on", "note": 126, "velocity": 127},
          {"t": 1.1, "type": "note_off", "note": 126}]
    return {"duration_s": 1.3, "events": ev}


SKILLET_BUSY = {"vco_pulse": True, "vco_pulse_width": 3.0, "mix": 3.0, "vcf_resonance": 7.0, "glide": 4.0,
                "vco_mod_amount": 3.0, "vco_mod_pw": True, "vcf_mod_eg": True, "vcf_mod_amount": 6.0,
                "eg_attack": 2.0, "eg_decay": 6.0, "lfo_rate": 6.0, "volume": 8.0}

SKILLET_CASES = [
    # Live notes with glide, a bend and its RPN depth, the note fold (126 plays as 114),
    # and cables: the LFO square into LIN FM, the EG into MIX CV.
    ("live-bend-cables-48k", {**SKILLET_BUSY, "volume": 10.0, "vcf_cutoff": 6.0}, _events_skillet(),
     {"rate": 48000, "seed": 21, "settle": 0.2,
      "cables": {"in_vco_lin_fm": "out_lfo_sq", "in_mix_cv": "out_eg"}}),
    ("hp-44k1", {**SKILLET_BUSY, "vcf_highpass": True, "vca_on": True}, _events_skillet(),
     {"rate": 44100, "seed": 22, "settle": 0.2}),
]


def _events_colander() -> dict:
    ev = [{"t": 0.0, "type": "note_on", "note": 48, "velocity": 100},
          {"t": 0.25, "type": "note_on", "note": 55, "velocity": 90},
          {"t": 0.4, "type": "set", "id": "cutoff", "value": 5.5},
          {"t": 0.5, "type": "note_off", "note": 55},
          {"t": 0.6, "type": "set", "id": "vco1_sub1_freq", "value": 12.0},
          {"t": 0.8, "type": "note_off", "note": 48},
          {"t": 0.9, "type": "set", "id": "eg", "value": 2.0},
          {"t": 1.2, "type": "set", "id": "eg", "value": 1.0}]
    return {"duration_s": 1.5, "events": ev}


COLANDER_BUSY = {"vco1_wave": 1.0, "vco2_wave": 2.0, "vco1_freq": 2.0, "vco2_freq": 3.7, "vco1_level": 6.0,
                 "vco2_level": 5.0, "vco1_sub1_level": 5.0, "vco1_sub2_level": 3.0, "vco2_sub1_level": 4.0,
                 "vco2_sub2_level": 6.0, "vco1_sub1_freq": 13.0, "vco1_sub2_freq": 10.0, "vco2_sub1_freq": 14.0,
                 "vco2_sub2_freq": 8.0, "cutoff": 6.5, "resonance": 6.0, "vcf_eg_amount": 7.0, "volume": 8.0,
                 "vcf_attack": 1.0, "vcf_decay": 4.0, "vca_attack": 0.5, "vca_decay": 5.0, "quantize": 3.0}

COLANDER_CASES = [
    # Notes on both VCOs with all six sources, a sub divisor and cutoff change, Held and back.
    ("notes-subs-48k", dict(COLANDER_BUSY), _events_colander(), {"rate": 48000, "seed": 31, "settle": 0.1}),
    ("fine-tune-96k", {**COLANDER_BUSY, "resonance": 8.0, "quantize": 0.0}, _events_colander(),
     {"rate": 96000, "seed": 32, "settle": 0.1, "settings": {"fine_tune": 23.0}}),
]


def _events_whisk() -> dict:
    ev = [{"t": 0.0, "type": "set", "id": "trigger", "value": 1.0},
          {"t": 0.01, "type": "set", "id": "trigger", "value": 0.0},
          {"t": 0.3, "type": "set", "id": "fold", "value": 7.0},
          {"t": 0.4, "type": "note_on", "note": 60, "velocity": 100},
          {"t": 0.5, "type": "set", "id": "order", "value": 0.0},
          {"t": 0.6, "type": "note_off", "note": 60},
          {"t": 0.7, "type": "set", "id": "cutoff", "value": 4.0},
          {"t": 0.8, "type": "set", "id": "trigger", "value": 1.0},
          {"t": 0.85, "type": "set", "id": "trigger", "value": 0.0},
          {"t": 1.0, "type": "set", "id": "order", "value": 2.0},
          {"t": 1.1, "type": "set", "id": "trigger", "value": 1.0},
          {"t": 1.15, "type": "set", "id": "trigger", "value": 0.0}]
    return {"duration_s": 1.5, "events": ev}


WHISK_BUSY = {"vco_freq": 4.0, "fm_amt": 3.0, "mod_vco_freq": 7.0, "vco_level": 6.0, "ring_level": 4.0,
              "mod_vco_level": 3.0, "noise_level": 2.0, "noise_tone": 3.0, "fold": 3.0, "fold_eg1_amt": 7.0,
              "bias": 6.5, "cutoff": 6.0, "cutoff_eg1_amt": 7.5, "resonance": 7.0, "filter_mode": 4.0,
              "vco_eg1_amt": 6.0, "mod_vco_eg1_amt": 3.0, "eg1_decay": 5.0, "eg2_decay": 6.0}

WHISK_CASES = [
    # Thru-zero FM, ring, noise, folder and filter in each ORDER, triggers from the button and a note.
    ("trigger-order-48k", dict(WHISK_BUSY), _events_whisk(), {"rate": 48000, "seed": 41, "settle": 0.1}),
    ("trigger-order-96k", {**WHISK_BUSY, "resonance": 9.5, "fm_amt": 8.0}, _events_whisk(),
     {"rate": 96000, "seed": 42, "settle": 0.1, "settings": {"midi_channel": 0.0}}),
    # W3: the sequencers run on TEMPO; CORRUPT turns bits on, the SEQ CVs move pitch, fold
    # and cutoff and EG TRIG MIX fires the envelopes.
    ("seq-corrupt-48k", {**WHISK_BUSY, "tempo": 9.0, "corrupt_1": 9.0, "corrupt_2": 8.0,
                         "seq1_cv_range": 8.0, "seq2_cv_range": 6.0, "vco_seq1_amt": 10.0,
                         "cutoff_seq2_amt": 6.0, "fold_seq1_amt": 4.0, "eg_trig_mix": 5.0},
     {"duration_s": 1.5, "events": [{"t": 0.0, "type": "set", "id": "run", "value": 1.0}]},
     {"rate": 48000, "seed": 43, "settle": 0.1, "settings": {"cv_unipolar": 1.0}}),
    # W3.7: MIDI START and clock drive the sequencers; a note transposes the quantizer,
    # Song Position 0 resets, STOP stops.
    ("midi-clock-48k", {**WHISK_BUSY, "corrupt_1": 9.0, "corrupt_2": 9.0, "seq1_cv_range": 6.0,
                        "seq2_cv_range": 6.0, "vco_seq1_amt": 10.0, "mod_vco_seq2_amt": 10.0,
                        "eg_trig_mix": 3.0},
     {"duration_s": 1.5, "events": sorted(
      [{"t": 0.02, "type": "midi", "status": 250}]
      + [{"t": round(0.03 + k * 0.0125, 6), "type": "midi", "status": 248} for k in range(100)]
      + [{"t": 0.5, "type": "note_on", "note": 67, "velocity": 100},
         {"t": 0.8, "type": "midi", "status": 242, "data": [0, 0]},
         {"t": 1.3, "type": "midi", "status": 252}], key=lambda e: e["t"])},
     {"rate": 48000, "seed": 44, "settle": 0.1}),
    # W3.8: a program's sequencer and buffer blocks (format v3), chained, with CORRUPT.
    ("program-96k", {**WHISK_BUSY, "tempo": 8.5, "corrupt_1": 6.0, "seq1_cv_range": 9.0,
                     "seq2_cv_range": 5.0, "vco_seq1_amt": 10.0, "cutoff_seq2_amt": 7.0,
                     "eg_trig_mix": 4.0},
     {"duration_s": 1.5, "events": [{"t": 0.0, "type": "set", "id": "run", "value": 1.0},
                                    {"t": 0.6, "type": "set", "id": "buffer", "value": 1.0},
                                    {"t": 0.65, "type": "set", "id": "buffer", "value": 0.0}]},
     {"rate": 96000, "seed": 45, "settle": 0.1, "data": {
         "sequencer": [1, 0, 1, 1, 0, 1, 0, 0, 0, 1, 0, 0, 1, 0, 0, 1]
         + [round(-4.0 + 0.55 * i, 3) for i in range(16)] + [1, 2, 0, 1, 1, 7, 2, 0, 3],
         "buffer": [1] + [0, 1, 0, 0, 1, 0, 0, 1] * 2 + [round(3.0 - 0.4 * i, 3) for i in range(16)]
         + [0, 0, 0, 0, 0, -1]}}),
    # W4.2: the manual's bay tips together: MOD VCO and EG2 write the bits, SEQ1 TRIG bends
    # the pitch, U MIX (ring plus MOD VCO) feeds the folder, EG1 opens the VCF VCA.
    ("bay-tips-48k", {**WHISK_BUSY, "tempo": 8.0, "umix1_level": 7.0, "seq1_cv_range": 7.0,
                      "vco_seq1_amt": 8.0, "eg_trig_mix": 3.0, "blend": 4.0},
     {"duration_s": 1.5, "events": [{"t": 0.0, "type": "set", "id": "run", "value": 1.0},
                                    {"t": 0.02, "type": "set", "id": "trigger", "value": 1.0},
                                    {"t": 0.03, "type": "set", "id": "trigger", "value": 0.0}]},
     {"rate": 48000, "seed": 46, "settle": 0.1, "cables": {
         "in_bit_flip1": "out_mvco", "in_bit_flip2": "out_eg2", "in_vco_1voct": "out_seq1_trig",
         "in_vcw": "out_umix", "in_umix2": "out_mvco", "in_vcf_vca": "out_eg1"}}),
    # W4.2: feedback and audio-rate cables: the VCA into FOLD, NOISE into SYNC, SEQ2 CV into
    # CUTOFF, EG2 into BLEND, the MIXER into U MIX 1 and back into VCF IN.
    ("bay-feedback-96k", {**WHISK_BUSY, "tempo": 7.0, "corrupt_2": 8.0, "seq2_cv_range": 8.0,
                          "umix1_level": 6.0, "eg_trig_mix": 6.0},
     {"duration_s": 1.5, "events": [{"t": 0.0, "type": "set", "id": "run", "value": 1.0}]},
     {"rate": 96000, "seed": 47, "settle": 0.1, "cables": {
         "in_fold": "out_vca", "in_mvco_sync": "out_noise", "in_cutoff": "out_seq2_cv",
         "in_blend": "out_eg2", "in_umix1": "out_mixer", "in_vcf": "out_umix"}}),
]


# Render options: rate, seed, settle, Fivefold's quality/voices/slop shorthands,
# "settings": {name: value} for any engine setting (render CLI --setting name=value), and
# "cables": {input jack: output jack} (patch format v2, D-070).
def _events_curdle() -> dict:
    ev = [{"t": 0.0, "type": "note_on", "note": 48, "velocity": 90},
          {"t": 0.05, "type": "note_on", "note": 52, "velocity": 100},
          {"t": 0.1, "type": "note_on", "note": 55, "velocity": 110},
          {"t": 0.3, "type": "set", "id": "clusters", "value": 1.0},
          {"t": 0.4, "type": "set", "id": "mod_wheel", "value": 0.6},
          {"t": 0.5, "type": "note_off", "note": 52},
          {"t": 0.6, "type": "note_on", "note": 64, "velocity": 80},
          {"t": 0.7, "type": "set", "id": "pitch_wheel", "value": 0.5},
          {"t": 0.9, "type": "note_off", "note": 48},
          {"t": 1.0, "type": "set", "id": "twist", "value": 6.0}]
    return {"duration_s": 1.4, "events": ev}


CURDLE_BUSY = {"couple": 6.0, "spread": 5.0, "heat": 3.0, "inertia": 3.0, "bond": 8.0, "tide_rate": 6.0,
               "tide_depth": 5.0, "grain": 7.0, "reso": 5.0, "filter_mode": 3.0, "env_amt": 3.0, "attack": 1.0,
               "release": 3.0, "set": 2.0}

CURDLE_CASES = [
    # Four swarms with bonds, clusters, the tide, inertia, heat, both wheels and a twist.
    ("swarms-48k", dict(CURDLE_BUSY), _events_curdle(), {"rate": 48000, "seed": 51, "settle": 0.1}),
    ("swarms-96k-2v", {**CURDLE_BUSY, "start": 6.0, "range": 4.0}, _events_curdle(),
     {"rate": 96000, "seed": 52, "settle": 0.1, "settings": {"voices": 2.0}}),
]

CASES = {"fivefold": FIVEFOLD_CASES, "kettle": KETTLE_CASES, "skillet": SKILLET_CASES,
         "colander": COLANDER_CASES, "whisk": WHISK_CASES, "curdle": CURDLE_CASES}
SETTING_FLAGS = ("quality", "voices", "slop")


def build(inst: instruments.Instrument) -> Path:
    subprocess.run(["cargo", "build", "-q", "--release", "-p", "render"], cwd=ROOT, check=True)
    subprocess.run(["cargo", "build", "-q", "-p", inst.wasm_crate, "--target", "wasm32-unknown-unknown",
                    "--profile", "wasm-release"], cwd=ROOT, check=True)
    exe = ROOT / "target" / "release" / "render.exe"
    return exe if exe.exists() else exe.with_suffix("")


def known_ids(inst: instruments.Instrument) -> set[str]:
    return set(json.loads(inst.init_patch.read_text(encoding="utf-8"))["params"])


def _native_settings(o: dict) -> list[str]:
    named = [a for k, v in o.get("settings", {}).items() for a in ("--setting", f"{k}={v}")]
    return [a for k in SETTING_FLAGS if k in o for a in (f"--{k}", str(o[k]))] + named


def run_case(inst: instruments.Instrument, exe: Path, tmp: Path, name: str, params: dict,
             events: dict, o: dict) -> dict:
    ids = known_ids(inst)
    version = json.loads(inst.init_patch.read_text(encoding="utf-8"))["version"]
    patch = {"format": inst.patch_format, "version": version, "name": name,
             "params": {k: v for k, v in params.items() if k in ids}}
    if "cables" in o:
        patch["cables"] = o["cables"]
    if "data" in o:
        patch["data"] = o["data"]
    pp, ep = tmp / f"{name}.patch.json", tmp / f"{name}.events.json"
    pp.write_text(json.dumps(patch), encoding="utf-8")
    ep.write_text(json.dumps(events), encoding="utf-8")
    wav, raw, mp = tmp / f"{name}.wav", tmp / f"{name}.f32", tmp / f"{name}.metrics.json"
    subprocess.run([str(exe), "--instrument", inst.id, "--patch", str(pp), "--events", str(ep),
                    "--out", str(wav), "--sample-rate", str(o["rate"]), "--seed", str(o["seed"]),
                    "--settle-s", str(o["settle"]), "--metrics", str(mp), *_native_settings(o)],
                   cwd=ROOT, check=True, capture_output=True)
    # The WASM side gets every setting the native render used, in SETTINGS order.
    used = json.loads(mp.read_text(encoding="utf-8"))["settings"]
    web_opts = [a for k in ("rate", "seed", "settle") for a in (f"--{k}", str(o[k]))]
    web_opts += ["--settings", ",".join(repr(float(v)) for _, v in used)]
    subprocess.run(["node", str(ROOT / "tools" / "node" / "wasm_render.mjs"), str(inst.wasm_artifact),
                    str(pp), str(ep), str(raw), "--init", str(inst.init_patch), "--controls", str(inst.controls),
                    *web_opts],
                   cwd=ROOT, check=True, capture_output=True)
    native, _ = sf.read(wav, dtype="float32")
    web = np.fromfile(raw, dtype="<f4")
    if native.ndim == 2:  # stereo: the WASM side writes interleaved frames
        web = web.reshape(-1, native.shape[1])
    if native.shape != web.shape:
        raise AssertionError(f"{name}: lengths {native.shape} vs {web.shape}")
    d = np.abs(native.astype(np.float64) - web.astype(np.float64))
    return {"case": name, "frames": int(native.size), "rms": float(np.sqrt(np.mean(native.astype(np.float64) ** 2))),
            "max_abs_diff": float(d.max()), "first_diff_frame": int(np.argmax(d > 0)) if d.max() > 0 else None}


def report(instrument: str = "fivefold") -> dict:
    inst = instruments.get(instrument)
    exe = build(inst)
    with tempfile.TemporaryDirectory() as t:
        cases = [run_case(inst, exe, Path(t), *c) for c in CASES[instrument]]
    return {"cases": cases, "max_abs_diff": max(c["max_abs_diff"] for c in cases)}


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--instrument", default="fivefold", choices=sorted(CASES))
    ap.add_argument("--write", action="store_true")
    a = ap.parse_args()
    r = report(a.instrument)
    print(json.dumps(r, indent=2))
    if a.write and a.instrument == "fivefold":
        (ROOT / "reports" / "parity.json").write_text(json.dumps(r, indent=2) + "\n", encoding="utf-8", newline="\n")
        (ROOT / "reports" / "metrics" / "parity.json").write_text(
            json.dumps({"parity.max_abs_diff": r["max_abs_diff"]}) + "\n", encoding="utf-8", newline="\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
