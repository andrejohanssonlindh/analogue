"""P5.10: render the filter audition clips for web/audition/filter.html.

Runs crates/dsp/examples/filter_audition (raw f32, 48 kHz mono), then writes to
web/public/audition/filter/: one 16-bit WAV and one spectrogram PNG per clip, and
manifest.json (titles, what to listen for, normalisation). Seeded: reruns are identical.

Usage: .venv/Scripts/python tools/filter_audition.py
"""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402
import numpy as np  # noqa: E402
import soundfile as sf  # noqa: E402
from scipy import signal  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "web" / "public" / "audition" / "filter"
FS = 48_000
PEAK_DBFS = -3.0

# (id, group, title, listen-for). Clips in a group share one gain, so their levels
# compare; groups with None are normalised clip by clip.
CLIPS = [
    ("sweep_res0", "sweep", "Cutoff sweep, RESONANCE 0",
     "Saw 110 Hz, cutoff swept 0.5 → 9.5 V (about 20 Hz → 10 kHz) over 6 s. Smooth 24 dB/oct opening, no zipper or steps."),
    ("sweep_res5", "sweep", "Cutoff sweep, RESONANCE 5",
     "Same sweep. A clear resonant peak follows the cutoff; the bass thins as resonance rises (passband loss)."),
    ("sweep_res7_5", "sweep", "Cutoff sweep, RESONANCE 7.5",
     "Just below self-oscillation. Strong whistling peak; check for harshness or ringing that sounds digital."),
    ("sweep_res7_5_2x", "sweep", "Cutoff sweep, RESONANCE 7.5, 2× oversampling",
     "The same at 2× (the overload fallback, D-028). Compare the top of the sweep with the 4× clip."),
    ("selfosc_glide", "selfosc", "Self-oscillation, glide",
     "No input, RESONANCE 10. Holds 440 Hz (5.75 V, the calibration point), glides up two octaves, down three, back. Near-sine with slight even harmonics."),
    ("selfosc_keyboard", "selfosc", "Self-oscillation played from the keyboard",
     "CUTOFF 2.000 V, KBD on, RESONANCE 10, keys A3 C#4 E4 A4 E4 C#4 A3 E3. The pitch should follow in tuned semitone steps (key A3 sounds at 440 Hz with this CUTOFF)."),
    ("drive_0_25", None, "Drive ×0.25",
     "Saw 110 Hz at a quarter of nominal level, cutoff 800 Hz, RESONANCE 5. Nearly linear."),
    ("drive_1", None, "Drive ×1 (nominal)",
     "Nominal level (oscillator peak 1 voice unit, the level the mixer will deliver at full OSC A): close to linear."),
    ("drive_4", None, "Drive ×4",
     "Four times nominal: the sections start to saturate; listen for a slightly lower resonant peak and added even harmonics. Each drive clip is normalised separately."),
    ("bass_line", "bass", "Resonant bass line",
     "120 BPM eighths, saw, CUTOFF code 30, KBD on, RESONANCE 7, fast filter envelope at 5 octaves. Gate envelope only (the ADSR is Phase 6)."),
    ("cutoff_fm", "fm", "Audio-rate cutoff FM",
     "Saw 110 Hz into the filter at 1 kHz, RESONANCE 5; poly-mod from a 330 Hz sine, amount 0 → 5 over 4 s. Growls and sidebands; no aliasing hiss."),
    ("unison_slop0", "unison", "Five voices, identical filters",
     "Five voices on A2, slightly detuned, cutoff 600 Hz, RESONANCE 7.8, all filters nominal (slop 0)."),
    ("unison_slop1", "unison", "Five voices, per-voice tolerances",
     "The same with each voice's filter offset, CV scale and resonance scale drawn from its tolerance profile (slop 1, D-026). Resonance differs voice to voice."),
]


def spectrogram(y: np.ndarray, path: Path) -> None:
    f, t, s = signal.spectrogram(y, FS, nperseg=2048, noverlap=1536, window="hann")
    db = 10 * np.log10(s + 1e-12)
    db -= db.max()
    fig, ax = plt.subplots(figsize=(6.4, 2.4), dpi=100)
    ax.pcolormesh(t, f, db, vmin=-90, vmax=0, cmap="magma", shading="auto", rasterized=True)
    ax.set_yscale("symlog", linthresh=200)
    ax.set_ylim(20, 20_000)
    ax.set_xlabel("s")
    ax.set_ylabel("Hz")
    fig.tight_layout()
    fig.savefig(path)
    plt.close(fig)


def main() -> int:
    with tempfile.TemporaryDirectory() as tmp:
        subprocess.run(
            ["cargo", "run", "-q", "--release", "-p", "dsp", "--example", "filter_audition", "--", tmp],
            cwd=ROOT, check=True,
        )
        raw = {cid: np.fromfile(Path(tmp) / f"{cid}.f32", "<f4").astype(np.float64) for cid, *_ in CLIPS}
    OUT.mkdir(parents=True, exist_ok=True)
    target = 10 ** (PEAK_DBFS / 20)
    peaks: dict[str, float] = {}
    for cid, group, *_ in CLIPS:
        key = group or cid
        peaks[key] = max(peaks.get(key, 0.0), float(np.abs(raw[cid]).max()))
    clips = []
    for cid, group, title, listen in CLIPS:
        y = raw[cid]
        assert np.isfinite(y).all(), cid
        gain = target / peaks[group or cid]
        sf.write(OUT / f"{cid}.wav", y * gain, FS, subtype="PCM_16")
        spectrogram(y, OUT / f"{cid}.png")
        clips.append({
            "id": cid, "group": group, "title": title, "listen": listen,
            "audio": f"{cid}.wav", "image": f"{cid}.png",
            "seconds": round(len(y) / FS, 4),
            "gain_db": round(20 * np.log10(gain), 2),
            "raw_peak": round(float(np.abs(y).max()), 4),
        })
    manifest = {
        "task": "P5.10",
        "renderer": "crates/dsp/examples/filter_audition.rs via tools/filter_audition.py",
        "sample_rate": FS,
        "normalisation": f"peak {PEAK_DBFS} dBFS per group (clips in a group share one gain)",
        "clips": clips,
    }
    (OUT / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(f"{len(clips)} clips -> {OUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
