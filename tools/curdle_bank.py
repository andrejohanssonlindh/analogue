#!/usr/bin/env python3
"""CU1.6: write presets/curdle/factory/*.json and presets/curdle/index.json.

Twelve programs, each showing one thing the swarm does (docs/instruments/curdle/PLAN.md §1):
curdling over a note, clusters, bonds, melting, the edge, twist, inertia, a crowd of
clicks, the tide. Knob positions are ours; VOLUME levels the bank (LEVEL, from the last
render report).
Usage: py -3 tools/curdle_bank.py, then tools/render_presets.py --instrument curdle;
`py -3 tools/curdle_bank.py --suggest-levels [LUFS]` prints VOLUME values from that report."""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import patch_model  # noqa: E402

CONTROLS = ROOT / "spec" / "curdle" / "controls.json"
M = patch_model.PatchModel.load("curdle", CONTROLS)
OUT = ROOT / "presets" / "curdle"
INIT = json.loads((ROOT / "spec" / "curdle" / "init_patch.json").read_text(encoding="utf-8"))["params"]

# RANGE positions: 7 is the keyboard's octave, 1 is six octaves down.
# (name, category, demo, notes, params)
PROGRAMS = [
    ("First Curd", "swarm", "hold",
     "The init sound: a note starts as a cloud of 32 detuned pulses and falls into step within a second. "
     "Turn COUPLE below the middle third and it stays a cloud; above, it locks faster and brighter.",
     dict()),
    ("Slow Set", "swarm", "hold",
     "SET at four seconds: the coupling rises slowly, so a held note drifts as breath and hiss, flickers, "
     "and then condenses into a buzzing tone while its stereo image draws in to the middle.",
     dict(set=7.2, couple=8.0, spread=5.0, width=10.0, grain=7.0, heat=2.0, attack=4.0, release=6.0)),
    ("Whey Choir", "pad", "chord-hold",
     "CLUSTERS 2: each voice condenses into two opposite clumps, so its fundamental cancels and the chord "
     "rises an octave as it curdles. Round pulses, a slow attack. Try CLUSTERS 3 for the twelfth.",
     dict(clusters=1.0, couple=6.0, grain=3.0, spread=4.0, set=4.0, attack=5.5, release=6.5, cutoff=7.0, width=9.0)),
    ("Just Chord", "pad", "chord-hold",
     "BOND at full: the voices pull on each other at the nearest small ratios, so the equal-tempered chord "
     "slides into just intonation as it curdles and its beating stops. Play a third and listen to it settle.",
     dict(bond=10.0, couple=6.0, grain=4.5, spread=2.0, heat=0.5, attack=3.5, release=6.0, set=3.0)),
    ("Melt", "pluck", "bells",
     "START at full and COUPLE below the edge: each note is struck with every oscillator in step, a bright "
     "buzz that melts into a scattered shimmer, the upper harmonics first, as the spread and heat pull it apart.",
     dict(start=10.0, couple=0.8, heat=1.2, spread=1.0, grain=7.0, attack=0.0, decay=6.5, sustain=2.0, release=6.0)),
    ("Boiling Point", "swarm", "hold",
     "Right at the edge with some heat: a finite crowd cannot decide. The note flickers between breath and "
     "tone on its own, and the tide moves it across the edge and back.",
     dict(couple=3.3, heat=4.0, tide_rate=4.0, tide_depth=3.0, grain=6.5, width=10.0)),
    ("Frustrated", "pad", "chord",
     "TWIST near 80°: the coupling arrives late, so the swarm can never quite agree. Groups form, break and "
     "re-form: a restless, grainy chord that never settles.",
     dict(twist=9.2, couple=8.0, grain=6.0, spread=3.5, attack=2.5, release=6.0, cutoff=7.5)),
    ("Applause", "crowd", "crowd",
     "RANGE six octaves down: each oscillator is a click, a few times a second. A held note is a crowd "
     "clapping out of time that falls into time with itself, like an audience asking for an encore.",
     dict(range=1.0, couple=7.0, set=6.0, grain=6.0, cutoff=8.0, heat=1.0, spread=6.0, width=10.0, attack=0.0, release=4.0)),
    ("Cicada Field", "crowd", "crowd",
     "Four octaves down with CLUSTERS 3 and heat: clicks at the edge of a buzz, three groups that chase "
     "each other in turn. The tide wakes and settles the field.",
     dict(range=3.0, clusters=2.0, couple=6.0, heat=3.0, grain=9.0, cutoff=7.5, tide_rate=2.5, tide_depth=4.0, width=10.0)),
    ("Glide Bass", "bass", "bass",
     "INERTIA gives every oscillator a heavy frequency: the swarm's pitches glide into the lock after each "
     "note, a growl that settles. One octave down, the envelope opens the filter.",
     dict(range=6.0, inertia=6.0, couple=7.0, spread=6.0, grain=8.0, cutoff=4.5, env_amt=4.0, decay=4.0, sustain=4.0,
          release=2.5, attack=0.5, width=4.0)),
    ("Harmonic Ladder", "lead", "wheel-swell",
     "CLUSTERS 3 with COUPLE just under the edge: the MOD wheel adds coupling, so pushing it curdles the note "
     "up onto its third harmonic and letting go melts it back down.",
     dict(clusters=2.0, couple=1.5, grain=5.5, spread=3.0, heat=1.0, release=4.0)),
    ("Tide Pool", "pad", "chord-hold",
     "A slow tide (a few seconds a cycle) sweeps the coupling over the edge and back: the chord breathes "
     "between a wide cloud and a narrow, bonded tone.",
     dict(couple=3.5, tide_rate=1.5, tide_depth=4.0, bond=6.0, width=10.0, grain=5.0, attack=4.0, release=7.0, spread=3.5)),
]

# VOLUME per program, from `--suggest-levels` (filled in after the first render).
LEVEL: dict[str, float] = {"First Curd": 6.14, "Slow Set": 6.87, "Whey Choir": 4.82, "Just Chord": 3.3, "Melt": 6.2,
                           "Boiling Point": 6.89, "Frustrated": 5.31, "Applause": 8.97, "Cicada Field": 9.95, "Glide Bass": 9.2,
                           "Harmonic Ladder": 6.5, "Tide Pool": 3.78}


def main():
    (OUT / "factory").mkdir(parents=True, exist_ok=True)
    for f in (OUT / "factory").glob("*.json"):
        f.unlink()
    index = []
    for i, (name, cat, demo, notes, params) in enumerate(PROGRAMS, 1):
        unknown = set(params) - set(INIT)
        assert not unknown, (name, unknown)
        p = {**INIT, **params}
        if name in LEVEL:
            p["volume"] = LEVEL[name]
        d = {"format": "curdle-patch", "version": 1, "name": name, "params": p}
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
    from the last render report. VOLUME is an audio taper (−40 dB at 1, linear in dB
    above): a program `lu` above the target moves `lu` dB, 4.5 dB a knob unit."""
    rep = json.loads((ROOT / "reports" / "presets-curdle.json").read_text(encoding="utf-8"))
    target = rep["median_lufs"] if target_lufs is None else target_lufs
    by = {name: {**INIT, **params} for name, _, _, _, params in PROGRAMS}
    out = {}
    for r in rep["presets"]:
        vol = LEVEL.get(r["name"], by[r["name"]]["volume"])
        out[r["name"]] = round(min(10.0, max(1.0, vol + (target - r["lufs"]) / (40.0 / 9.0))), 2)
    print("LEVEL =", json.dumps(out, ensure_ascii=False))


if "--suggest-levels" in sys.argv:
    i = sys.argv.index("--suggest-levels")
    suggest_levels(float(sys.argv[i + 1]) if len(sys.argv) > i + 1 else None)
else:
    main()
