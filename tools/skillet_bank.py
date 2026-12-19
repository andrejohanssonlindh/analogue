#!/usr/bin/env python3
"""S5.4: write presets/skillet/factory/*.json and presets/skillet/index.json.

Nine programs re-create the owner's manual patch sheets [SM p.65-67] (knob positions read
from the drawings to about a quarter turn of a dial unit) under our own names; three
are our own. Every program carries an 8-step pattern (the `pattern` data block).
Usage: py -3 tools/skillet_bank.py, then tools/render_presets.py --instrument skillet."""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import patch_model  # noqa: E402

CONTROLS = ROOT / "spec" / "skillet" / "controls.json"
M = patch_model.PatchModel.load("skillet", CONTROLS)
OUT = ROOT / "presets" / "skillet"

BASE = dict(vco_frequency=5, vco_pulse=True, vco_pulse_width=5, mix=0, vcf_cutoff=5, vcf_resonance=0,
            vcf_highpass=False, vca_on=False, volume=5, glide=0, vco_mod_eg=False, vco_mod_amount=0,
            vco_mod_pw=False, vcf_mod_eg=True, vcf_mod_amount=5, vcf_mod_invert=False, tempo=7.5,
            lfo_rate=5, lfo_square=False, eg_attack=0, eg_sustain=False, eg_decay=5, vc_mix=0)


def pattern(notes, gates=None, accents=(), rests=(), glides=(), ratchets=None, division=16, swing=0.0):
    """8 steps; notes in volts (0 V = the KB's C at octave 5), gates in eighths."""
    n = len(notes)
    d = [0.0] * 228
    d[0] = n - 1
    d[1] = division - 16
    d[2] = swing
    for i, v in enumerate(notes):
        o = 4 + 7 * i
        d[o] = round(v + 1.0, 4)
        d[o + 1] = (gates[i] if gates else 4) - 4
        d[o + 2] = float(i in accents)
        d[o + 3] = float(i in rests)
        d[o + 4] = float(i in glides)
        d[o + 5] = (ratchets[i] if ratchets else 1) - 1
        d[o + 6] = 1.0
    return d


def st(x):
    return x / 12


C = 0.0
DRUM8 = [C] * 8
PROGRAMS = [
    # --- the nine patch sheets [SM p.65-67]
    ("Bouncing Octaves", "lead", "run-stop", "Sheet: VC MIX into LIN FM with GATE on MIX 2, so each note bounces an octave as it is held; turn VC MIX to set the interval. Decay longer than the sheet's (ours).",
     dict(vco_pulse=True, mix=1, vcf_cutoff=6, vcf_resonance=3, vco_mod_amount=5, vco_mod_pw=True,
          vcf_mod_eg=False, vcf_mod_amount=1, tempo=3.5, lfo_rate=2.5, eg_attack=2, eg_decay=6, vc_mix=7),
     {"in_vco_lin_fm": "out_vc_mix", "in_mix_2": "out_gate"},
     pattern([st(0), st(3), st(7), st(10), st(7), st(3), st(12), st(5)], gates=[6] * 8)),
    ("Noise Burst", "percussion", "run-stop", "Sheet: the EG raises the noise in the mix (MIX CV from VC MIX, EG on MIX 2), so every hit starts with a burst of noise over the pulse. Decay longer than the sheet's (ours).",
     dict(vco_pulse=True, vco_pulse_width=4, mix=0.5, vcf_cutoff=4, vcf_resonance=0.5, vco_mod_amount=4,
          vco_mod_pw=True, vcf_mod_amount=7, tempo=5, lfo_rate=2.5, eg_attack=0.5, eg_decay=5.5, vc_mix=7),
     {"in_mix_cv": "out_vc_mix", "in_mix_2": "out_eg"},
     pattern([C, C, st(-5), C, C, st(-5), C, st(2)], rests=(1, 5))),
    ("Tin Snare", "percussion", "run-stop", "Sheet: noise-heavy mix with a fast square LFO on the pulse width; the EG opens the VCA and KB pitch tracks the filter. Tempo, cutoff and decay ours (the sheet's tempo is near the minimum).",
     dict(vco_pulse=True, vco_pulse_width=5.5, mix=9.5, vcf_cutoff=6, vcf_resonance=0.5, vco_mod_amount=0.5,
          vco_mod_pw=True, vcf_mod_amount=7.5, tempo=6.5, lfo_rate=9.5, lfo_square=True, eg_attack=0.5,
          eg_decay=6.5, vc_mix=0.5),
     {"in_vca_cv": "out_eg", "in_vcf_cutoff": "out_kb"},
     pattern(DRUM8, rests=(1, 3, 5, 7), accents=(2, 6))),
    ("Step Bass", "bass", "run-stop", "Sheet: pulse bass, the EG sweeping the pulse width and a low-pass with the keyboard voltage on CUTOFF.",
     dict(vco_pulse=True, vco_pulse_width=3.5, mix=1, vcf_cutoff=5, vcf_resonance=2, glide=3, vco_mod_eg=True,
          vco_mod_amount=3.5, vco_mod_pw=True, vcf_mod_amount=3, tempo=8, lfo_rate=3.5, eg_attack=0.5,
          eg_decay=5, vc_mix=0.5),
     {"in_vcf_cutoff": "out_kb"},
     pattern([st(-12), st(-12), st(-5), st(-12), st(-9), st(-12), st(-2), st(-7)], accents=(0, 4), glides=(5,))),
    ("High-Pass Ring", "filter", "run-stop", "Sheet: the VCF output patched back into EXT AUDIO with the filter on high-pass, the LFO moving the cutoff. On the original this rings; here the loop cannot self-oscillate yet (S4.4a).",
     dict(vco_pulse=True, mix=5, vcf_cutoff=4, vcf_resonance=0.5, vcf_highpass=True, glide=0.5, vco_mod_amount=0.5,
          vcf_mod_eg=False, vcf_mod_amount=5, tempo=6.5, lfo_rate=2.5, eg_attack=0.5, eg_sustain=True,
          eg_decay=0.5, vc_mix=0.5),
     {"in_ext_audio": "out_vcf"},
     pattern([st(0), st(7), st(12), st(7), st(0), st(5), st(10), st(5)], gates=[6] * 8)),
    ("Chip Hits", "percussion", "run-stop", "Sheet: saw and noise with the VCA held open and the EG on VCA CV, the VCO saw on CUTOFF for a gritty, bit-crushed edge.",
     dict(vco_pulse=False, vco_pulse_width=6, mix=9.5, vcf_cutoff=0.5, vcf_resonance=3, vca_on=True, glide=0.5,
          vco_mod_amount=0.5, vcf_mod_amount=9.5, tempo=8.5, lfo_rate=2.5, eg_attack=0.5, eg_decay=7, vc_mix=0.5),
     {"in_vca_cv": "out_eg", "in_vcf_cutoff": "out_vco_saw"},
     pattern([C, st(12), C, st(7), C, st(12), st(5), st(7)], gates=[2] * 8, rests=(3,))),
    ("Tom Run", "percussion", "run-stop", "Sheet: the EG sweeps the VCO down for a tom; the steps tune a fill down the kit. VCO MOD AMOUNT 4.5 and DECAY 5 (ours; the sheet's 8 and 6 swept about five octaves, a laser zap rather than a tom).",
     dict(vco_pulse=True, mix=5, vcf_cutoff=7.5, vcf_resonance=0.5, glide=3, vco_mod_eg=True, vco_mod_amount=4.5,
          vcf_mod_amount=9.5, tempo=7.5, lfo_rate=3.5, eg_attack=0.5, eg_decay=5.5, vc_mix=0.5),
     {"in_vcf_cutoff": "out_kb"},
     pattern([st(12), st(12), st(7), st(7), st(3), st(3), C, C], rests=(1, 3, 5))),
    ("Brass Stab", "lead", "lead", "Sheet: the saw into EXT AUDIO beside the pulse, the EG on pulse width, a short low-pass envelope for a brassy attack. Cutoff, filter envelope and decay higher than the sheet's (ours).",
     dict(vco_pulse=True, vco_pulse_width=2.5, mix=6, vcf_cutoff=5.5, vcf_resonance=0.5, glide=2, vco_mod_eg=True,
          vco_mod_amount=8, vco_mod_pw=True, vcf_mod_amount=7, tempo=7.5, lfo_rate=3.5, eg_attack=1,
          eg_decay=7, vc_mix=0.5),
     {"in_ext_audio": "out_vco_saw", "in_vcf_cutoff": "out_kb"},
     pattern([C, st(3), st(7), st(10), C, st(3), st(7), st(12)], gates=[3] * 8)),
    ("Thump Kick", "percussion", "run-stop", "Sheet: the pulse into EXT AUDIO and a high resonance high-pass, the EG sweeping a low cutoff: a short, pitched thump.",
     dict(vco_pulse=True, vco_pulse_width=0.5, mix=9.5, vcf_cutoff=2, vcf_resonance=9.5, vcf_highpass=True,
          glide=0.5, vco_mod_amount=0.5, vcf_mod_amount=5, tempo=7.5, lfo_rate=0.5, eg_attack=0.5, eg_decay=4,
          vc_mix=0.5),
     {"in_ext_audio": "out_vco_pulse", "in_vcf_cutoff": "out_kb"},
     pattern([st(-12)] * 8, rests=(1, 3, 5, 6), accents=(0,))),
    # --- our own
    ("Acid Steps", "bass", "run-stop", "Our own: saw through a resonant low-pass, accents opening the filter and glides between steps.",
     dict(vco_pulse=False, mix=0, vcf_cutoff=6.5, vcf_resonance=5, vcf_mod_amount=7, glide=4, tempo=7.8,
          eg_attack=0, eg_decay=5.5, vc_mix=0),
     {},
     pattern([st(-12), st(0), st(-12), st(-9), st(-12), st(3), st(-7), st(-12)], accents=(1, 5), glides=(2, 6),
             gates=[5, 5, 8, 5, 5, 5, 8, 5])),
    ("Slow Sweep", "drone", "hold", "Our own: VCA open, the triangle LFO slowly sweeping a resonant low-pass over a held pulse.",
     dict(vco_pulse=True, vco_pulse_width=3, mix=0, vcf_cutoff=3.5, vcf_resonance=5, vca_on=True, volume=3.5,
          vcf_mod_eg=False, vcf_mod_amount=8, lfo_rate=2.5, vco_mod_amount=2, vco_mod_pw=True, eg_sustain=True,
          eg_attack=3, eg_decay=6),
     {},
     pattern([C] * 8)),
    ("Glide Lead", "lead", "lead", "Our own: a saw lead with glide and a gentle filter envelope, played from the keys.",
     dict(vco_pulse=False, mix=0, vcf_cutoff=5.5, vcf_resonance=2.5, glide=4.5, vcf_mod_amount=6.5,
          eg_sustain=True, eg_attack=1, eg_decay=5.5),
     {},
     pattern([C, st(2), st(3), st(7), C, st(2), st(3), st(5)])),
]


# VOLUME per program, levelled to the bank's median (tools/render_presets.py, +-3 LU).
LEVEL = {"Bouncing Octaves": 8.59, "Noise Burst": 9.49, "Tin Snare": 9.46, "Step Bass": 8.23, "High-Pass Ring": 7.36, "Chip Hits": 8.46, "Tom Run": 8.77, "Brass Stab": 9.77, "Thump Kick": 9.14, "Acid Steps": 8.44, "Slow Sweep": 6.87, "Glide Lead": 7.03}


def main():
    (OUT / "factory").mkdir(parents=True, exist_ok=True)
    for f in (OUT / "factory").glob("*.json"):
        f.unlink()
    index = []
    for i, (name, cat, demo, notes, params, cables, pat) in enumerate(PROGRAMS, 1):
        vol = {}
        p = {**BASE, **params}
        lv = LEVEL.get(name)
        if lv is not None:
            p["volume"] = lv
            vol = {"level_note": "VOLUME set to level the bank (ours)"}
        d = {"format": "skillet-patch", "version": 3, "name": name, "params": p, "cables": cables,
             "data": {"pattern": pat}}
        d = M.to_dict(M.from_dict(d))
        slug = name.lower().replace(" ", "-").replace("'", "")
        file = f"factory/{i:02d}-{slug}.json"
        (OUT / file).write_text(M.dumps(M.from_dict(d)), encoding="utf-8", newline="\n")
        index.append({"file": file, "name": name, "category": cat, "demo": demo, "notes": notes, **vol})
    (OUT / "index.json").write_text(json.dumps({"bank": "Factory", "presets": index}, indent=2, ensure_ascii=False) + "\n",
                                     encoding="utf-8", newline="\n")
    print(len(index), "programs")


main()
