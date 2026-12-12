#!/usr/bin/env python3
"""P14.1, K5.2: build the listening pages' files. Renders every factory preset of every
instrument with a bank with its demo phrase (tools/render_presets.py), then writes the
instrument's audition folder (gitignored; Fivefold's web/public/audition/presets/):
one 16-bit WAV per preset (TPDF-dithered from the float render) and manifest.json with
each preset's name, category, notes, loudness, file and demo events (for live play).
Usage: tools/build_audition.py [--skip-render]
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path

import numpy as np
import soundfile as sf

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import render_presets  # noqa: E402  (DEMOS, the demo phrases)



def to_pcm16(x: np.ndarray, seed: int) -> np.ndarray:
    """Float in [-1, 1] to 16-bit PCM with TPDF dither (seeded: reproducible files)."""
    rng = np.random.default_rng(seed)
    lsb = 1.0 / 32768.0
    d = (rng.random(x.shape) - rng.random(x.shape)) * lsb
    return np.clip(np.round((x + d) * 32768.0), -32768, 32767).astype(np.int16)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--skip-render", action="store_true", help="use the existing reports/presets/*.wav")
    a = ap.parse_args()
    if not a.skip_render:
        subprocess.run([sys.executable, str(ROOT / "tools" / "render_presets.py")], cwd=ROOT, check=True,
                       stdout=subprocess.DEVNULL)
    for inst in render_presets.with_bank():
        build(inst)
    return 0


def build(inst) -> None:
    index = render_presets.bank(inst)
    report = json.loads(inst.preset_report.read_text(encoding="utf-8"))
    loud = {r["file"]: r for r in report["presets"]}
    out = inst.audition
    out.mkdir(parents=True, exist_ok=True)
    items = []
    for i, e in enumerate(index):
        stem = Path(e["file"]).stem
        x, rate = sf.read(inst.preset_renders / f"{stem}.wav", dtype="float64")
        if not np.all(np.isfinite(x)):
            raise SystemExit(f"{e['name']}: non-finite samples in the render")
        sf.write(out / f"{stem}.wav", to_pcm16(x, seed=1000 + i), rate, subtype="PCM_16")
        r = loud[e["file"]]
        items.append({
            "name": e["name"],
            "category": e["category"],
            "notes": e.get("notes", ""),
            "level_note": e.get("level_note", ""),
            "file": f"{stem}.wav",
            "patch": e["file"],
            "seconds": round(len(x) / rate, 2),
            "lufs": r["lufs"],
            "lu_from_median": r["lu_from_median"],
            # Demo events as the render CLI reads them: t (s), note_on/note_off/set.
            "demo": render_presets.DEMOS[e["demo"]]()["events"],
        })
    manifest = {"sample_rate": report["sample_rate"], "seed": report["seed"],
                "median_lufs": report["median_lufs"], "presets": items}
    (out / "manifest.json").write_text(json.dumps(manifest, indent=1) + "\n", encoding="utf-8", newline="\n")
    print(f"{inst.name}: {len(items)} presets -> {out.relative_to(ROOT)}")


if __name__ == "__main__":
    sys.exit(main())
