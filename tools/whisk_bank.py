#!/usr/bin/env python3
"""W5.3: write presets/whisk/factory/*.json and presets/whisk/index.json.

Twelve programs after the owner's manual's patch sheets (pp.48–53), under our own names:
knob positions read off the sheet drawings (to the nearest half unit; a sheet's notes win
where they differ from its drawing), the bits drawn on its BITS rows, the QTZ mode its notes
name and the cables it draws. A program stores its sequencer state (D-134): the bits, a
voltage for each set bit (seeded draws in ±5 V, as a flip draws them), the lengths, the
chain and the QTZ mode. The buffer is empty. The RUN switch is not stored.
Usage: py -3 tools/whisk_bank.py, then tools/render_presets.py --instrument whisk;
`py -3 tools/whisk_bank.py --suggest-levels [LUFS]` prints VOLUME values from that report."""
import json
import random
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import patch_model  # noqa: E402

CONTROLS = ROOT / "spec" / "whisk" / "controls.json"
M = patch_model.PatchModel.load("whisk", CONTROLS)
OUT = ROOT / "presets" / "whisk"
INIT = json.loads((ROOT / "spec" / "whisk" / "init_patch.json").read_text(encoding="utf-8"))["params"]

STEPS = 8
VOLTS = 5.0
# QTZ modes, 0-based (the manual counts from 1: #13 Minor 7th is 12). Power-on: Major.
QTZ = {"unquantized": 0, "chromatic": 1, "major": 2, "pentatonic": 3, "melodic minor": 4, "harmonic minor": 5,
       "dim6": 6, "whole tone": 7, "hirajoshi": 8, "7sus4": 9, "maj7": 10, "maj13": 11, "min7": 12, "min11": 13,
       "handpan": 14, "quads": 15}
DEFAULT_QTZ = QTZ["major"]
# ORDER positions.
VCW_VCF, PARALLEL, VCF_VCW = range(3)


def sequencer(bits1, bits2, qtz, seed, lengths=(8, 8), chain=False) -> list[float]:
    """The sequencer data block (D-134, crates/whisk seq::Snapshot then the QTZ mode and
    three rotations), relative to the power-on state."""
    rng = random.Random(seed)
    out = [0.0] * 41
    for k, bits in enumerate((bits1, bits2)):
        for b in bits:
            assert 1 <= b <= STEPS
            out[k * STEPS + b - 1] = 1.0
            out[2 * STEPS + k * STEPS + b - 1] = round(float(rng.uniform(-VOLTS, VOLTS)), 4)
        out[4 * STEPS + k] = float(STEPS - lengths[k])
    out[4 * STEPS + 4] = 1.0 if chain else 0.0
    out[37] = float(qtz - DEFAULT_QTZ)
    return out


# (name, category, demo, notes, params, cables {input: output}, sequencer kwargs)
PROGRAMS = [
    # Sheet: "A Simple Start".
    ("First Steps", "sequence", "pattern",
     "A first sequence: SEQ1 plays the sine through the quantizer (Minor 7th) and the wavefolder, SEQ2 the filter path, both sides blended evenly. A little FM AMT adds vibrato; MOD VCO FREQUENCY sets its rate.",
     dict(vco_freq=4.9, vco_eg1_amt=5, vco_seq1_amt=10, fm_amt=0.5, mod_vco_freq=5, mod_vco_eg1_amt=5, mod_vco_seq2_amt=0.5, vco_level=9.5, noise_level=0.5, ring_level=0.5, noise_tone=5, mod_vco_level=0.5, fold=3, fold_eg1_amt=5, fold_seq1_amt=9.5, bias=0, order=1, cutoff=9.5, cutoff_eg1_amt=5, cutoff_seq2_amt=0, resonance=0, filter_mode=0, blend=5, volume=8, umix1_level=0, tempo=6.5, corrupt_1=0.5, seq1_cv_range=9.5, corrupt_2=0.5, seq2_cv_range=0.5, eg_trig_mix=5, eg1_decay=2, eg2_decay=2),
     {},
     dict(bits1=[3, 4, 5, 7], bits2=[2, 3, 4, 5, 7], qtz=QTZ["min7"], seed=1)),
    # Sheet: the second one (its title names the product).
    ("Hedge Maze", "sequence", "pattern",
     "A resonant band-pass line in Major 13th (BLEND turned from the filter side towards the middle, along the sheet's sweep): SEQ1's trigger flips SEQ2's bits as it plays, so the second sequence keeps rewriting itself. MOD VCO FREQUENCY and LVL make it more metallic.",
     dict(vco_freq=5, vco_eg1_amt=5, vco_seq1_amt=9.5, fm_amt=0.5, mod_vco_freq=3, mod_vco_eg1_amt=5, mod_vco_seq2_amt=0.5, vco_level=8, noise_level=3.5, ring_level=0.5, noise_tone=1.5, mod_vco_level=3.5, fold=1.5, fold_eg1_amt=4.5, fold_seq1_amt=0.5, bias=7, order=0, cutoff=4, cutoff_eg1_amt=5, cutoff_seq2_amt=9.5, resonance=7.5, filter_mode=9.5, blend=6, volume=8, umix1_level=0, tempo=6.5, corrupt_1=3.5, seq1_cv_range=6.5, corrupt_2=3.5, seq2_cv_range=6.5, eg_trig_mix=6.5, eg1_decay=4, eg2_decay=5),
     {"in_bit_flip2": "out_seq1_trig"},
     dict(bits1=[1, 3, 4, 6, 8], bits2=[7], qtz=QTZ["maj13"], seed=2)),
    # Sheet: "Dry Brushes".
    ("Bristle Kit", "percussion", "pattern",
     "Brushed percussion: bright noise and the folded triangle through a closed low-pass that EG1 opens, CORRUPT high on both rows so the pattern keeps shifting. Change the row lengths for fills; MOD VCO FREQUENCY low adds harmonics.",
     dict(vco_freq=5, vco_eg1_amt=4.5, vco_seq1_amt=9.5, fm_amt=0.5, mod_vco_freq=6.5, mod_vco_eg1_amt=4.5, mod_vco_seq2_amt=5, vco_level=9.5, noise_level=8, ring_level=0.5, noise_tone=9.5, mod_vco_level=9.5, fold=4.5, fold_eg1_amt=4, fold_seq1_amt=0.5, bias=5, order=1, cutoff=0, cutoff_eg1_amt=9.5, cutoff_seq2_amt=6, resonance=0, filter_mode=0, blend=5, volume=6.5, umix1_level=0, tempo=7.5, corrupt_1=9.5, seq1_cv_range=4, corrupt_2=9.5, seq2_cv_range=8, eg_trig_mix=4, eg1_decay=3.5, eg2_decay=2),
     {"in_vcw": "out_mvco", "in_blend": "out_eg1"},
     dict(bits1=[2, 4, 5, 7, 8], bits2=[2, 6, 8], qtz=QTZ["min7"], seed=3)),
    # Sheet: "Celestial Conversations".
    ("Satellite Chatter", "sequence", "pattern",
     "Two voices answering each other in the Handpan tuning: the ring modulator feeds the utility mixer, EG1 flips SEQ1's bits and EG2 moves BLEND. U MIX 1 LVL opens the sine path (the sheet starts it at 0 and sweeps it up; it starts halfway here); EG1 DECAY adds a chorus-like smear.",
     dict(vco_freq=7.5, vco_eg1_amt=5, vco_seq1_amt=9.5, fm_amt=0.5, mod_vco_freq=5, mod_vco_eg1_amt=5, mod_vco_seq2_amt=4, vco_level=9, noise_level=0.5, ring_level=6.5, noise_tone=0.5, mod_vco_level=6, fold=5, fold_eg1_amt=6.5, fold_seq1_amt=6.5, bias=2, order=0, cutoff=2, cutoff_eg1_amt=9.5, cutoff_seq2_amt=9.5, resonance=6, filter_mode=5, blend=1.5, volume=8, umix1_level=5.0, tempo=4.5, corrupt_1=9.5, seq1_cv_range=9.5, corrupt_2=9.5, seq2_cv_range=5, eg_trig_mix=8, eg1_decay=3.5, eg2_decay=6.5),
     {"in_blend": "out_eg2", "in_umix1": "out_mvco", "in_bit_flip1": "out_eg1", "in_vcw_vca": "out_umix"},
     dict(bits1=[], bits2=[], qtz=QTZ["handpan"], seed=4)),
    # Sheet: "Spiral Enigma".
    ("Slow Coil", "drone", "pattern-long",
     "A slow evolving drone: TEMPO at its slowest, long decays, deep FM and a self-resonant filter, unquantized. EG1 bends the sine's pitch and the triangle tracks itself; turn VCO FREQUENCY and the EG decays for variations.",
     dict(vco_freq=7.5, vco_eg1_amt=9.5, vco_seq1_amt=3.5, fm_amt=9.5, mod_vco_freq=7, mod_vco_eg1_amt=9.5, mod_vco_seq2_amt=0.5, vco_level=9, noise_level=0.5, ring_level=0.5, noise_tone=0.5, mod_vco_level=9.5, fold=4, fold_eg1_amt=6.5, fold_seq1_amt=3.5, bias=2.5, order=0, cutoff=3, cutoff_eg1_amt=9.5, cutoff_seq2_amt=9.5, resonance=10, filter_mode=5, blend=5, volume=7, umix1_level=0, tempo=0, corrupt_1=9.5, seq1_cv_range=9.5, corrupt_2=5, seq2_cv_range=5, eg_trig_mix=6, eg1_decay=6.5, eg2_decay=9.5),
     {"in_vco_1voct": "out_eg1", "in_mvco_1voct": "out_mvco", "in_vcw": "out_mixer"},
     dict(bits1=[1, 3, 4, 6], bits2=[2, 3, 5], qtz=QTZ["unquantized"], seed=5)),
    # Sheet: "Swirling Magenta".
    ("Violet Eddy", "sequence", "pattern",
     "Hirajoshi Pentatonic swirls: the triangle and the mixer through the utility mixer into the wavefolder, SEQ2's trigger flipping SEQ1's bits. Try U MIX 1 LVL and VCW BIAS for colour. (The sheet also patches EG2 into TRIGGER; in this model that cable replaces the sequencers' triggers and nothing would start, so it is left out: task W5.3a.)",
     dict(vco_freq=5, vco_eg1_amt=5, vco_seq1_amt=9.5, fm_amt=0.5, mod_vco_freq=1, mod_vco_eg1_amt=6, mod_vco_seq2_amt=8, vco_level=9.5, noise_level=0.5, ring_level=0.5, noise_tone=0.5, mod_vco_level=9.5, fold=4, fold_eg1_amt=5, fold_seq1_amt=3.5, bias=0, order=2, cutoff=1, cutoff_eg1_amt=6.5, cutoff_seq2_amt=0.5, resonance=4, filter_mode=6, blend=5, volume=10, umix1_level=5, tempo=7, corrupt_1=5, seq1_cv_range=3.5, corrupt_2=6.5, seq2_cv_range=0.5, eg_trig_mix=5, eg1_decay=6.5, eg2_decay=6.5),
     {"in_umix2": "out_mvco", "in_vcw": "out_umix", "in_umix1": "out_mixer", "in_bit_flip1": "out_seq2_trig"},
     dict(bits1=[1, 2, 4], bits2=[1, 4, 5], qtz=QTZ["hirajoshi"], seed=6)),
    # Sheet: "New Frontiers".
    ("Far Field", "sequence", "pattern",
     "Pentatonic leads over a slow triangle that drives the fold: the mixer into the wavefolder, a low-pass opened by EG1, SEQ2's trigger flipping SEQ1. BLEND balances the two paths; MOD VCO FREQUENCY sets the fold movement.",
     dict(vco_freq=6.5, vco_eg1_amt=5, vco_seq1_amt=0.5, fm_amt=1, mod_vco_freq=1, mod_vco_eg1_amt=5, mod_vco_seq2_amt=3.5, vco_level=9.5, noise_level=0.5, ring_level=0.5, noise_tone=9.5, mod_vco_level=9.5, fold=3, fold_eg1_amt=2, fold_seq1_amt=3.5, bias=6, order=0, cutoff=0, cutoff_eg1_amt=9.5, cutoff_seq2_amt=6.5, resonance=0, filter_mode=4, blend=5, volume=7, umix1_level=0, tempo=7.5, corrupt_1=3.5, seq1_cv_range=8.5, corrupt_2=9.5, seq2_cv_range=8, eg_trig_mix=5.5, eg1_decay=3.5, eg2_decay=3.5),
     {"in_fold": "out_mvco", "in_vcw": "out_mixer", "in_bit_flip1": "out_seq2_trig"},
     dict(bits1=[2, 3, 6, 8], bits2=[1, 6], qtz=QTZ["pentatonic"], seed=7)),
    # Sheet: "Syndrums".
    ("Tom Kit", "percussion", "pattern",
     "A drum kit: the filter path rings at full resonance as a tuned tom, the clock pulses into FOLD for clicks, SEQ2 tunes the cutoff per step. BLEND mixes the drums; more CORRUPT on SEQ1 varies the pattern.",
     dict(vco_freq=5, vco_eg1_amt=0.5, vco_seq1_amt=0.5, fm_amt=0.5, mod_vco_freq=7.5, mod_vco_eg1_amt=6.5, mod_vco_seq2_amt=0.5, vco_level=9.5, noise_level=0.5, ring_level=0.5, noise_tone=9.5, mod_vco_level=9.5, fold=1, fold_eg1_amt=6.5, fold_seq1_amt=0.5, bias=0, order=2, cutoff=0, cutoff_eg1_amt=8, cutoff_seq2_amt=9.5, resonance=10, filter_mode=4, blend=6, volume=10, umix1_level=0, tempo=7.5, corrupt_1=3.5, seq1_cv_range=0.5, corrupt_2=9.5, seq2_cv_range=3.5, eg_trig_mix=6, eg1_decay=6.5, eg2_decay=3.5),
     {"in_vcw": "out_mvco", "in_fold": "out_clock"},
     dict(bits1=[1, 2, 4], bits2=[2, 3, 6, 8], qtz=QTZ["major"], seed=8)),
    # Sheet: "Telemechanical Birds".
    ("Clockwork Finches", "effects", "pattern",
     "Chirps: the triangle clocks the sequencers at audio-related rates, the utility mixer bends the sine's pitch and the mixer opens the wavefolder's VCA. EG1 DECAY makes the birds more or less artificial.",
     dict(vco_freq=9, vco_eg1_amt=3.5, vco_seq1_amt=2, fm_amt=0.5, mod_vco_freq=5, mod_vco_eg1_amt=6, mod_vco_seq2_amt=9.5, vco_level=5, noise_level=0.5, ring_level=2, noise_tone=5, mod_vco_level=0.5, fold=6, fold_eg1_amt=2, fold_seq1_amt=0.5, bias=5, order=0, cutoff=8, cutoff_eg1_amt=3.5, cutoff_seq2_amt=2, resonance=6, filter_mode=10, blend=10, volume=8, umix1_level=8, tempo=5, corrupt_1=9.5, seq1_cv_range=5, corrupt_2=9.5, seq2_cv_range=5, eg_trig_mix=5, eg1_decay=2.5, eg2_decay=5),
     {"in_vco_1voct": "out_umix", "in_clock1": "out_mvco", "in_vcw_vca": "out_mixer"},
     dict(bits1=[], bits2=[], qtz=QTZ["major"], seed=9)),
    # Sheet: "Where You Lead Kicks Follow".
    ("Kick Shadow", "percussion", "pattern",
     "A kick under a lead: EG1 DECAY is the kick's length, EG2 DECAY the lead's. The triangle rings the filter path for the kick while the folded sine leads; SEQ1's trigger fires EG2.",
     dict(vco_freq=7.5, vco_eg1_amt=6, vco_seq1_amt=9.5, fm_amt=0.5, mod_vco_freq=6.5, mod_vco_eg1_amt=6, mod_vco_seq2_amt=9.5, vco_level=5, noise_level=0.5, ring_level=8, noise_tone=5, mod_vco_level=0.5, fold=8, fold_eg1_amt=6, fold_seq1_amt=0.5, bias=8, order=1, cutoff=2, cutoff_eg1_amt=6, cutoff_seq2_amt=0, resonance=8, filter_mode=0, blend=6, volume=8, umix1_level=10, tempo=8, corrupt_1=9.5, seq1_cv_range=5, corrupt_2=0.5, seq2_cv_range=5, eg_trig_mix=10, eg1_decay=2.5, eg2_decay=2.5),
     {"in_vcf": "out_mvco", "in_vcf_vca": "out_eg1", "in_eg2_trig": "out_seq1_trig"},
     dict(bits1=[], bits2=[1], qtz=QTZ["major"], seed=10, lengths=(8, 4))),
    # Sheet: "Twinkle Toes".
    ("Light Feet", "sequence", "pattern",
     "Two light voices: the sine and an octave-up triangle, SEQ1 clocking SEQ2, EG2 moving the cutoff. The CV RANGE knobs scale each voice's sequence and BLEND favours one or the other; try other quantizer scales.",
     dict(vco_freq=5.5, vco_eg1_amt=5, vco_seq1_amt=9.5, fm_amt=0.5, mod_vco_freq=9.5, mod_vco_eg1_amt=5, mod_vco_seq2_amt=9.5, vco_level=5, noise_level=0.5, ring_level=0.5, noise_tone=5, mod_vco_level=0.5, fold=1.5, fold_eg1_amt=5, fold_seq1_amt=0.5, bias=5, order=1, cutoff=3.5, cutoff_eg1_amt=6, cutoff_seq2_amt=9.5, resonance=2.5, filter_mode=10, blend=7.5, volume=8, umix1_level=0, tempo=6.5, corrupt_1=0.5, seq1_cv_range=4.5, corrupt_2=9.5, seq2_cv_range=4.5, eg_trig_mix=0, eg1_decay=6.5, eg2_decay=6.5),
     {"in_vcf": "out_mvco", "in_vcw_vca": "out_eg1", "in_cutoff": "out_eg2", "in_eg2_trig": "out_seq2_trig", "in_clock2": "out_seq1_trig"},
     dict(bits1=[1, 3, 5, 7], bits2=[], qtz=QTZ["major"], seed=11, lengths=(8, 7))),
    # Sheet: "The Ooze".
    ("Tar Seep", "sequence", "pattern-long",
     "Slow, thick motion with the sequencers chained: the utility mixer bends the pitch, noise wobbles the triangle and SEQ2 sweeps BLEND. U MIX 1 LVL sets the depth of the ooze; BIT SHIFT 2 finds other relationships; more NOISE LVL adds instability.",
     dict(vco_freq=5, vco_eg1_amt=5, vco_seq1_amt=9.5, fm_amt=0.5, mod_vco_freq=2.5, mod_vco_eg1_amt=5, mod_vco_seq2_amt=0.5, vco_level=9.5, noise_level=0.5, ring_level=0.5, noise_tone=0.5, mod_vco_level=2.5, fold=4.5, fold_eg1_amt=5, fold_seq1_amt=9.5, bias=5, order=0, cutoff=1.5, cutoff_eg1_amt=6.5, cutoff_seq2_amt=9.5, resonance=8, filter_mode=5.5, blend=7.5, volume=8, umix1_level=1, tempo=8, corrupt_1=9.5, seq1_cv_range=9.5, corrupt_2=0.5, seq2_cv_range=9.5, eg_trig_mix=0, eg1_decay=4, eg2_decay=6.5),
     {"in_vco_1voct": "out_umix", "in_mvco_1voct": "out_noise", "in_blend": "out_seq2_cv", "in_umix1": "out_mvco", "in_bit_flip2": "out_seq1_trig"},
     dict(bits1=[], bits2=[], qtz=QTZ["major"], seed=12, chain=True)),
]

# VOLUME per program, levelled to the bank's median (tools/render_presets.py, ±3 LU).
LEVEL: dict[str, float] = {"First Steps": 2.26, "Hedge Maze": 9.3, "Bristle Kit": 10.0, "Satellite Chatter": 10.0, "Slow Coil": 6.83, "Violet Eddy": 5.73, "Far Field": 5.34, "Tom Kit": 9.79, "Clockwork Finches": 8.62, "Kick Shadow": 6.86, "Light Feet": 4.43, "Tar Seep": 1.82}


# Playability (D-144, after the first listening, 2026-12-13). The sheets are jumping-off
# points [WM p.48]; read literally, most draw CV RANGE near full (the full 10 octaves
# [WM p.14]) and decays near 2 (~36 ms), so a melodic program plays 30 Hz thumps and
# 3 kHz chirps. For the melodic categories, a sequence that plays a VCO's pitch keeps
# CV RANGE at or under PITCH_RANGE (~2.5 octaves; the manual's tutorial uses 9 o'clock
# to 12 o'clock [WM p.14]) and the decays reach at least the floors below. Rows the sheet
# leaves empty start with a few bits (seeded), so the demo does not wait for CORRUPT.
# Percussion and effects programs keep the sheet's values.
MELODIC = ("sequence", "drone")
PITCH_RANGE = 4.0
EG1_FLOOR, EG2_FLOOR = 3.5, 4.5
START_BITS = 3


def playable(cat: str, params: dict, seq: dict) -> tuple[dict, dict]:
    params, seq = dict(params), dict(seq)
    if cat in MELODIC:
        for n, amt in ((1, "vco_seq1_amt"), (2, "mod_vco_seq2_amt")):
            key = f"seq{n}_cv_range"
            if params.get(amt, INIT[amt]) >= 5 and params.get(key, INIT[key]) > PITCH_RANGE:
                params[key] = PITCH_RANGE
        params["eg1_decay"] = max(params.get("eg1_decay", INIT["eg1_decay"]), EG1_FLOOR)
        params["eg2_decay"] = max(params.get("eg2_decay", INIT["eg2_decay"]), EG2_FLOOR)
    rng = random.Random(1000 + seq["seed"])
    lengths = seq.get("lengths", (8, 8))
    for k in (1, 2):
        if not seq[f"bits{k}"]:
            seq[f"bits{k}"] = sorted(rng.sample(range(1, lengths[k - 1] + 1), min(START_BITS, lengths[k - 1])))
    return params, seq


def main():
    (OUT / "factory").mkdir(parents=True, exist_ok=True)
    for f in (OUT / "factory").glob("*.json"):
        f.unlink()
    index = []
    for i, (name, cat, demo, notes, params, cables, seq) in enumerate(PROGRAMS, 1):
        unknown = set(params) - set(INIT)
        assert not unknown, (name, unknown)
        params, seq = playable(cat, params, seq)
        p = {**INIT, **params}
        if name in LEVEL:
            p["volume"] = LEVEL[name]
        data = {"sequencer": sequencer(**seq), "buffer": [0.0] * 39}
        d = {"format": "whisk-patch", "version": 3, "name": name, "params": p, "cables": cables, "data": data}
        slug = name.lower().replace(" ", "-").replace("'", "")
        file = f"factory/{i:02d}-{slug}.json"
        (OUT / file).write_text(M.dumps(M.from_dict(d)), encoding="utf-8", newline="\n")
        entry = {"file": file, "name": name, "category": cat, "demo": demo, "notes": notes}
        if name in LEVEL:
            entry["level_note"] = "VOLUME set to level the bank (ours)"
        index.append(entry)
    (OUT / "index.json").write_text(json.dumps({"bank": "Factory", "presets": index}, indent=2, ensure_ascii=False) + "\n",
                                     encoding="utf-8", newline="\n")
    print(len(index), "programs")


def suggest_levels(target_lufs: float | None = None):
    """Prints LEVEL values that bring every program to the bank's median (or `target_lufs`)
    from the last render report: VOLUME is a linear gain (controls.json), so a program
    `lu` above the target needs VOLUME × 10^(−lu/20). Near the output limit the result is
    only a first step: render again and repeat."""
    rep = json.loads((ROOT / "reports" / "presets-whisk.json").read_text(encoding="utf-8"))
    target = rep["median_lufs"] if target_lufs is None else target_lufs
    by = {name: {**INIT, **playable(cat, params, seq)[0]} for name, cat, _, _, params, _, seq in PROGRAMS}
    out = {}
    for r in rep["presets"]:
        vol = LEVEL.get(r["name"], by[r["name"]]["volume"])
        out[r["name"]] = round(min(10.0, vol * 10 ** ((target - r["lufs"]) / 20)), 2)
    print("LEVEL =", json.dumps(out, ensure_ascii=False))


if "--suggest-levels" in sys.argv:
    suggest_levels(float(sys.argv[sys.argv.index("--suggest-levels") + 1]) if len(sys.argv) > sys.argv.index("--suggest-levels") + 1 else None)
else:
    main()
