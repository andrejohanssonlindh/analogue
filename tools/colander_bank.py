#!/usr/bin/env python3
"""C5.2: write presets/colander/factory/*.json and presets/colander/index.json.

Twelve programs of our own: chords from sub ratios, polyrhythm riffs, a filter-ping kick,
drones, PWM pads and just-intonation chords. The sequencer steps are knobs, so a program
is its knob and switch positions and its cables; the PLAY switch is not stored.
Usage: py -3 tools/colander_bank.py, then tools/render_presets.py --instrument colander."""
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import patch_model  # noqa: E402

CONTROLS = ROOT / "spec" / "colander" / "controls.json"
M = patch_model.PatchModel.load("colander", CONTROLS)
OUT = ROOT / "presets" / "colander"
INIT = json.loads((ROOT / "spec" / "colander" / "init_patch.json").read_text(encoding="utf-8"))["params"]

# QUANTIZE positions; SEQ OCT positions (the STEP knobs' span).
Q_OFF, Q_12ET, Q_8ET, Q_12JI, Q_8JI = range(5)
OCT5, OCT2, OCT1 = range(3)
SPAN = {OCT5: 5, OCT2: 2, OCT1: 1}
EG_OFF, EG_ON, EG_HELD = range(3)


def div(n: int) -> int:
    """A SUB FREQ or RHYTHM knob at divisor /n (the knob's 16 positions run /16 .. /1)."""
    assert 1 <= n <= 16
    return 16 - n


def freq(semis: float) -> float:
    """A VCO FREQ knob at `semis` above C4 (C4..C8 over 0..10)."""
    return round(semis / 4.8, 4)


def tempo(hz: float) -> float:
    """The TEMPO knob at a base clock of `hz` (0.333..50 Hz, exponential)."""
    return round(10 * math.log(hz / 0.333) / math.log(50 / 0.333), 4)


def steps(semis, span=OCT1):
    """Four STEP knob positions for pitch offsets in semitones (centre 5 = none)."""
    return [round(5 + s / 12 / SPAN[span] * 5, 4) for s in semis]


def divs(ks):
    """Step offsets that move an assigned sub's divisor by `ks` knob positions (1.6 per
    volt, crates/colander osc::SUB_STEPS_PER_V; positive = a smaller divisor), in the
    semitones `steps` takes (1 V per octave)."""
    return [7.5 * k for k in ks]


def seqs(s1, s2, span=OCT1):
    d = {}
    for i, v in enumerate(steps(s1, span), 1):
        d[f"seq1_step{i}"] = v
    for i, v in enumerate(steps(s2, span), 1):
        d[f"seq2_step{i}"] = v
    d["seq_oct"] = span
    return d


def rhythms(r1=1, r2=1, r3=1, r4=1, seq1=(), seq2=()):
    """RHYTHM divisors and which of the four drive each sequencer."""
    d = {f"rhythm{k}": div(n) for k, n in enumerate((r1, r2, r3, r4), 1)}
    for k in range(1, 5):
        d[f"rhythm{k}_seq1"] = k in seq1
        d[f"rhythm{k}_seq2"] = k in seq2
    return d


def assign(s1=(), s2=()):
    """What each sequencer moves: "osc", "sub1", "sub2" of its own VCO."""
    d = {}
    for n, s in ((1, s1), (2, s2)):
        for t in ("osc", "sub1", "sub2"):
            d[f"seq{n}_assign_{t}"] = t in s
    return d


PROGRAMS = [
    # (name, category, demo, notes, params, cables)
    ("Undertone Organ", "drone", "drone",
     "Sub ratios as a chord: VCO 1 with its subs at /3 and /5 and VCO 2 an octave down with /2 and /4, "
     "the envelopes held open. The undertones sit under the VCO as a minor chord.",
     dict(vco1_wave=0, vco1_freq=freq(12), vco1_sub1_freq=div(3), vco1_sub2_freq=div(5),
          vco2_wave=0, vco2_freq=freq(0), vco2_sub1_freq=div(2), vco2_sub2_freq=div(4),
          vco1_level=6, vco2_level=4, vco1_sub1_level=6, vco1_sub2_level=6, vco2_sub1_level=5, vco2_sub2_level=4,
          cutoff=6.2, resonance=1.5, vcf_eg_amount=5, eg=EG_HELD, quantize=Q_OFF), {}),
    ("Pentagon Riff", "sequence", "play",
     "Polyrhythm: sequencer 1 on rhythms /2 and /3 against sequencer 2 on /5, a minor pentatonic riff "
     "in 12-ET over a saw through a plucked filter.",
     dict(vco1_wave=2, vco1_freq=freq(0), vco2_wave=2, vco2_freq=freq(0), vco1_sub1_freq=div(2), vco1_sub2_freq=div(4),
          vco2_sub1_freq=div(2), vco2_sub2_freq=div(3),
          vco1_level=6, vco2_level=4, vco1_sub1_level=5, vco1_sub2_level=0, vco2_sub1_level=3, vco2_sub2_level=0,
          cutoff=4.2, resonance=4, vcf_eg_amount=7.5, vcf_attack=0, vcf_decay=3.6, vca_attack=0, vca_decay=4.2,
          tempo=tempo(8), eg=EG_ON, quantize=Q_12ET,
          **seqs([0, 3, 7, 10], [0, -5, 5, 3]), **rhythms(2, 3, 5, 16, seq1=(1, 2), seq2=(3,)),
          **assign(s1=("osc",), s2=("osc",))), {}),
    ("Ping Kick", "percussion", "play",
     "A filter-ping kick: the ladder near self-oscillation at a low cutoff, a fast EG sweep down "
     "onto it, and a /16 sub for the click. Rhythm /2 of the tempo.",
     dict(vco1_wave=0, vco1_freq=freq(0), vco1_sub1_freq=div(16), vco1_sub2_freq=div(16),
          vco2_freq=freq(0), vco1_level=0, vco2_level=0, vco1_sub1_level=9, vco1_sub2_level=0,
          vco2_sub1_level=0, vco2_sub2_level=0,
          cutoff=1.6, resonance=8.8, vcf_eg_amount=8.6, vcf_attack=0, vcf_decay=3.2, vca_attack=0, vca_decay=4.6,
          tempo=tempo(4), eg=EG_ON, quantize=Q_OFF,
          **seqs([0, 0, 0, 0], [0, 0, 0, 0]), **rhythms(2, 16, 16, 16, seq1=(1,)), **assign()), {}),
    ("Slow Beating Drone", "drone", "drone",
     "Two saws a few cents apart, each with a sub an octave and a twelfth down, beating slowly under a "
     "resonant low-pass. The envelopes are held open.",
     dict(vco1_wave=2, vco1_freq=freq(0), vco2_wave=2, vco2_freq=freq(0.08), vco1_sub1_freq=div(2),
          vco1_sub2_freq=div(3), vco2_sub1_freq=div(2), vco2_sub2_freq=div(4),
          vco1_level=5, vco2_level=5, vco1_sub1_level=5, vco1_sub2_level=3, vco2_sub1_level=4, vco2_sub2_level=3,
          cutoff=4.6, resonance=4.5, vcf_eg_amount=5, eg=EG_HELD, quantize=Q_OFF), {}),
    ("PWM Pad", "pad", "play",
     "Both VCOs on PWM (the sub saw sweeps the pulse width), slow attack and decay, stepped through a "
     "minor seventh chord by rhythm /4 and /6.",
     dict(vco1_wave=1, vco1_freq=freq(0), vco2_wave=1, vco2_freq=freq(7), vco1_sub1_freq=div(2), vco1_sub2_freq=div(4),
          vco2_sub1_freq=div(3), vco2_sub2_freq=div(2),
          vco1_level=6, vco2_level=5, vco1_sub1_level=2, vco1_sub2_level=3, vco2_sub1_level=0, vco2_sub2_level=2,
          cutoff=5.2, resonance=1.5, vcf_eg_amount=6.5, vcf_attack=6, vcf_decay=7, vca_attack=6.2, vca_decay=7.4,
          tempo=tempo(6), eg=EG_ON, quantize=Q_12ET,
          **seqs([0, 3, 7, 10], [0, 3, -2, 5]), **rhythms(4, 6, 16, 16, seq1=(1,), seq2=(2,)),
          **assign(s1=("osc",), s2=("osc",))), {}),
    ("Just Fifths", "chord", "play",
     "Just intonation: 12-JI quantize, VCO 2 a pure fifth over VCO 1, the subs at /2 and /3 so every "
     "voice lands on the harmonic grid. The sequencers move both oscillators by fifths and fourths.",
     dict(vco1_wave=2, vco1_freq=freq(0), vco2_wave=2, vco2_freq=freq(7), vco1_sub1_freq=div(2), vco1_sub2_freq=div(3),
          vco2_sub1_freq=div(2), vco2_sub2_freq=div(3),
          vco1_level=5, vco2_level=4, vco1_sub1_level=5, vco1_sub2_level=3, vco2_sub1_level=3, vco2_sub2_level=2,
          cutoff=5.4, resonance=2, vcf_eg_amount=6, vcf_attack=1.5, vcf_decay=5.5, vca_attack=1, vca_decay=6.2,
          tempo=tempo(4), eg=EG_ON, quantize=Q_12JI,
          **seqs([0, 7, 5, 12], [0, 5, 7, 0]), **rhythms(2, 3, 16, 16, seq1=(1,), seq2=(2,)),
          **assign(s1=("osc",), s2=("osc",))), {}),
    ("Eight-Step Walk", "sequence", "play",
     "8-ET quantize: an equal division of the octave in eight, walking up in sequencer 1 and down in "
     "sequencer 2 on rhythms /3 and /4. Square waves through a short filter envelope.",
     dict(vco1_wave=0, vco1_freq=freq(5), vco2_wave=0, vco2_freq=freq(5), vco1_sub1_freq=div(2), vco1_sub2_freq=div(4),
          vco2_sub1_freq=div(3), vco2_sub2_freq=div(6),
          vco1_level=5, vco2_level=5, vco1_sub1_level=3, vco1_sub2_level=0, vco2_sub1_level=2, vco2_sub2_level=0,
          cutoff=4.4, resonance=3, vcf_eg_amount=7, vcf_attack=0, vcf_decay=4, vca_attack=0, vca_decay=4.6,
          tempo=tempo(9), eg=EG_ON, quantize=Q_8ET,
          **seqs([0, 3, 6, 9], [9, 6, 3, 0]), **rhythms(3, 4, 16, 16, seq1=(1,), seq2=(2,)),
          **assign(s1=("osc",), s2=("osc",))), {}),
    ("Sub Bass Steps", "bass", "play",
     "A bass line from the subs: the sequencers move Sub 1 of each VCO between divisors, so the steps "
     "are undertones of fixed oscillators. VCO 1 itself is muted.",
     dict(vco1_wave=0, vco1_freq=freq(0), vco2_wave=2, vco2_freq=freq(0), vco1_sub1_freq=div(4), vco1_sub2_freq=div(8),
          vco2_sub1_freq=div(6), vco2_sub2_freq=div(8),
          vco1_level=0, vco2_level=0, vco1_sub1_level=7, vco1_sub2_level=4, vco2_sub1_level=4, vco2_sub2_level=0,
          cutoff=3.6, resonance=3.5, vcf_eg_amount=7, vcf_attack=0, vcf_decay=3.8, vca_attack=0, vca_decay=4.4,
          tempo=tempo(7), eg=EG_ON, quantize=Q_OFF,
          # /4, /5, /3, /6 under VCO 1 and /6, /8, /5, /6 under VCO 2 (the ±2 octave span).
          **seqs(divs([0, -1, 1, -2]), divs([0, -2, 1, 0]), span=OCT2), **rhythms(2, 3, 16, 16, seq1=(1,), seq2=(2,)),
          **assign(s1=("sub1",), s2=("sub1",))), {}),
    ("Glass Undertones", "bells", "play",
     "Bell-like: saws with the subs at /5 and /7, a bright filter and short decays, 12-JI quantize; "
     "rhythms /3 and /4 against each other.",
     dict(vco1_wave=2, vco1_freq=freq(19), vco2_wave=2, vco2_freq=freq(24), vco1_sub1_freq=div(5), vco1_sub2_freq=div(7),
          vco2_sub1_freq=div(5), vco2_sub2_freq=div(7),
          vco1_level=5, vco2_level=4, vco1_sub1_level=4, vco1_sub2_level=4, vco2_sub1_level=3, vco2_sub2_level=3,
          cutoff=6.4, resonance=3, vcf_eg_amount=6, vcf_attack=0, vcf_decay=4.2, vca_attack=0, vca_decay=5,
          tempo=tempo(9), eg=EG_ON, quantize=Q_12JI,
          **seqs([0, 7, 4, 12], [0, 5, 9, 2]), **rhythms(3, 4, 16, 16, seq1=(1,), seq2=(2,)),
          **assign(s1=("osc",), s2=("osc",))), {}),
    ("Hocket", "sequence", "play",
     "Two voices trading notes: sequencer 1 plays VCO 1 on rhythm /2, sequencer 2 plays VCO 2 on /3, "
     "with the subs following each sequencer's steps too.",
     dict(vco1_wave=0, vco1_freq=freq(0), vco2_wave=2, vco2_freq=freq(12), vco1_sub1_freq=div(2), vco1_sub2_freq=div(3),
          vco2_sub1_freq=div(2), vco2_sub2_freq=div(4),
          vco1_level=5, vco2_level=4, vco1_sub1_level=4, vco1_sub2_level=2, vco2_sub1_level=2, vco2_sub2_level=2,
          cutoff=4.8, resonance=4, vcf_eg_amount=6.5, vcf_attack=0, vcf_decay=3.4, vca_attack=0, vca_decay=4,
          tempo=tempo(8), eg=EG_ON, quantize=Q_12ET,
          **seqs([0, 7, 3, 5], [0, -2, 3, 7]), **rhythms(2, 3, 16, 16, seq1=(1,), seq2=(2,)),
          **assign(s1=("osc", "sub1"), s2=("osc", "sub1"))), {}),
    ("Resonant Chirp", "sequence", "play",
     "A resonant low-pass swept by a fast filter envelope on every step: chirps at the cutoff, with "
     "rhythms /1, /3 and /4 combined on sequencer 1.",
     dict(vco1_wave=2, vco1_freq=freq(0), vco2_wave=2, vco2_freq=freq(12), vco1_sub1_freq=div(2), vco1_sub2_freq=div(3),
          vco2_sub1_freq=div(2), vco2_sub2_freq=div(2),
          vco1_level=8, vco2_level=5, vco1_sub1_level=6, vco1_sub2_level=0, vco2_sub1_level=0, vco2_sub2_level=0,
          cutoff=3.6, resonance=6.5, vcf_eg_amount=8.5, vcf_attack=0, vcf_decay=3, vca_attack=0, vca_decay=3.8,
          tempo=tempo(3), eg=EG_ON, quantize=Q_12ET,
          **seqs([0, 12, 7, 3], [0, 0, 0, 0]), **rhythms(1, 3, 4, 16, seq1=(1, 2, 3)),
          **assign(s1=("osc",))), {}),
    ("Ratio Swell", "drone", "hold",
     "Played from the keys: one note sets both VCOs; the subs at /2, /3, /4 and /5 build a chord from "
     "the undertone series that swells in through slow attacks.",
     dict(vco1_wave=1, vco1_freq=freq(0), vco2_wave=2, vco2_freq=freq(0), vco1_sub1_freq=div(2), vco1_sub2_freq=div(3),
          vco2_sub1_freq=div(4), vco2_sub2_freq=div(5),
          vco1_level=5, vco2_level=3, vco1_sub1_level=5, vco1_sub2_level=4, vco2_sub1_level=4, vco2_sub2_level=3,
          cutoff=5.2, resonance=2.5, vcf_eg_amount=5.5, vcf_attack=6.5, vcf_decay=8, vca_attack=6, vca_decay=8,
          eg=EG_OFF, quantize=Q_OFF), {}),
]

# VOLUME per program, levelled to the bank's median (tools/render_presets.py, +-3 LU).
LEVEL: dict[str, float] = {"Undertone Organ": 0.97, "Pentagon Riff": 4.19, "Slow Beating Drone": 1.44, "PWM Pad": 1.69, "Just Fifths": 2.85, "Eight-Step Walk": 3.44, "Sub Bass Steps": 5.05, "Glass Undertones": 3.32, "Hocket": 3.58, "Ratio Swell": 1.76, "Ping Kick": 7.7, "Resonant Chirp": 5.11}
DEFAULT_VOLUME = 10.0


def main():
    (OUT / "factory").mkdir(parents=True, exist_ok=True)
    for f in (OUT / "factory").glob("*.json"):
        f.unlink()
    index = []
    for i, (name, cat, demo, notes, params, cables) in enumerate(PROGRAMS, 1):
        # The bank was written with every rhythm button off by default (D-201 lit RHYTHM 1 →
        # SEQ 1 in Init): a program that does not set it keeps it off.
        p = {**INIT, "rhythm1_seq1": False, **params}
        p["volume"] = LEVEL.get(name, DEFAULT_VOLUME)
        unknown = set(params) - set(INIT)
        assert not unknown, (name, unknown)
        d = {"format": "colander-patch", "version": 2, "name": name, "params": p, "cables": cables}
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


main()
