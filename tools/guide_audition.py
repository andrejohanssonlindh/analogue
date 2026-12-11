"""P5.13a: the listening guide, web/audition/guide.html.

Short pairs of simple digital tones: a clean sound next to the same sound with one
defect, exaggerated so it is easy to hear. Two pairs show wobbles that are natural for
an analog synth (oscillator beating and resonance ringing), so they are not mistaken
for defects. Pure numpy synthesis, seeded and reproducible; no engine involved.

Writes web/public/audition/guide/: one 16-bit WAV and one spectrogram PNG per clip, and
manifest.json. Both clips of a pair share one gain, so their levels compare.

Usage: .venv/Scripts/python tools/guide_audition.py
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

import numpy as np
import soundfile as sf

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
from filter_audition import spectrogram  # noqa: E402

OUT = ROOT / "web" / "public" / "audition" / "guide"
FS = 48_000
PEAK_DBFS = -3.0
ALIAS_HELD_HZ = 3100.0

# id, title, natural, labels (first, second), what to listen for.
PAIRS = [
    {"id": "aliasing", "natural": False, "labels": ("Clean", "Aliasing"),
     "title": "Aliasing",
     "listen": "A sawtooth sweeping up from 200 Hz to 6 kHz. In the clean clip only the "
               "pitch rises. In the defect clip, extra whistling tones move down or "
               "sideways while the note goes up, and the top gets a grainy, metallic "
               "haze. In the spectrogram: lines that slope the wrong way."},
    {"id": "zipper", "natural": False, "labels": ("Clean", "Zipper steps"),
     "title": "Zipper noise (stepped control changes)",
     "listen": "A tone fading in over 3 s. In the clean clip the level rises smoothly. "
               "In the defect clip the level jumps in coarse steps 20 times a second, as "
               "an unsmoothed knob would: a rapid ticking or grainy buzz ('zipper') "
               "riding on the tone. A knob turned on the synth must never do this."},
    {"id": "click", "natural": False, "labels": ("Clean", "Clicks"),
     "title": "Clicks at note start and end",
     "listen": "Four short sine notes. Clean: soft starts and ends. Defect: each note "
               "starts and stops abruptly, with a sharp tick or pop."},
    {"id": "dc_thump", "natural": False, "labels": ("Clean", "DC thumps"),
     "title": "DC thumps",
     "listen": "Saw notes. In the defect clip, a DC offset switches on and off with each "
               "note: a dull thud or 'woof' at the start and end of every note, felt more "
               "than heard, at a much lower pitch than the note."},
    {"id": "clipping", "natural": False, "labels": ("Soft saturation", "Hard clipping"),
     "title": "Hard digital clipping",
     "listen": "A loud sine. Soft saturation (clean) thickens it slightly and stays round. "
               "Hard clipping cuts the tops off flat: a buzzy, raspy, fizzy sound with "
               "harsh high overtones."},
    {"id": "stepped_glide", "natural": False, "labels": ("Smooth glide", "Stepped glide"),
     "title": "Stepped glide (coarse control rate)",
     "listen": "A sine gliding up an octave. Clean: one continuous slide. Defect: the pitch "
               "moves in audible little stairs, about 8 per second."},
    {"id": "beating", "natural": True, "labels": ("In tune", "Slightly detuned"),
     "title": "Beating (natural)",
     "listen": "Two sawtooth oscillators. In tune: a steady tone. Detuned by under 1 Hz: a "
               "slow, gentle swelling and phasing. This wobble is how analog oscillators "
               "sound together. It is wanted, not a defect."},
    {"id": "ringing", "natural": True, "labels": ("Cutoff high", "Cutoff near the note"),
     "title": "Resonance ringing (natural)",
     "listen": "A 110 Hz saw through a resonant low-pass filter. With the cutoff far above "
               "the note, the tone is steady. When the cutoff sweeps slowly through the "
               "low range near the note, the resonance rings at its own pitch after every "
               "cycle and beats against the note: a throbbing, wobbly low end. This is "
               "what a resonant analog filter does at low cutoff. It is the wobble heard in "
               "the filter audition's RESONANCE 7.5 sweeps, at 4x and at 2x alike."},
]

SECONDS = 3.0


def _t(seconds: float = SECONDS) -> np.ndarray:
    return np.arange(int(seconds * FS)) / FS


def _phase(freq: np.ndarray) -> np.ndarray:
    """Phase in cycles for a per-sample frequency."""
    return np.cumsum(freq) / FS


def blsaw(freq: np.ndarray) -> np.ndarray:
    """Band-limited saw (additive, harmonics below 20 kHz at every sample)."""
    ph = 2 * np.pi * _phase(freq)
    y = np.zeros_like(ph)
    for h in range(1, int(20_000 / freq.min()) + 1):
        y += np.where(h * freq < 20_000, np.sin(h * ph) / h, 0.0)
    return -(2 / np.pi) * y


def naive_saw(freq: np.ndarray) -> np.ndarray:
    p = _phase(freq)
    return 2 * (p - np.floor(p)) - 1


def svf_lowpass(x: np.ndarray, fc: np.ndarray, q: float) -> np.ndarray:
    """Two-pole TPT state-variable low-pass, cutoff per sample."""
    g = np.tan(np.pi * np.minimum(fc, 0.45 * FS) / FS)
    k = 1 / q
    s1 = s2 = 0.0
    y = np.empty_like(x)
    for n in range(len(x)):
        gn = g[n]
        hp = (x[n] - (k + gn) * s1 - s2) / (1 + k * gn + gn * gn)
        bp = gn * hp + s1
        lp = gn * bp + s2
        s1 = 2 * bp - s1
        s2 = 2 * lp - s2
        y[n] = lp
    return y


def one_pole_hp(x: np.ndarray, fc: float) -> np.ndarray:
    a = np.exp(-2 * np.pi * fc / FS)
    y = np.empty_like(x)
    prev_x = prev_y = 0.0
    for n in range(len(x)):
        prev_y = a * (prev_y + x[n] - prev_x)
        prev_x = x[n]
        y[n] = prev_y
    return y


def gates(n_notes: int, on: float, period: float, seconds: float = SECONDS) -> np.ndarray:
    t = _t(seconds)
    g = np.zeros_like(t)
    for i in range(n_notes):
        g[(t >= 0.2 + i * period) & (t < 0.2 + i * period + on)] = 1.0
    return g


def ramp_gate(g: np.ndarray, ms: float) -> np.ndarray:
    """Smooth a 0/1 gate with raised-cosine edges of `ms` milliseconds."""
    w = max(1, int(ms * 1e-3 * FS))
    kern = np.hanning(2 * w + 1)
    return np.convolve(g, kern / kern.sum(), mode="same")


def aliasing_pair(held: bool = False) -> tuple[np.ndarray, np.ndarray]:
    t = _t()
    f = np.full_like(t, ALIAS_HELD_HZ) if held else 200.0 * 30.0 ** (t / SECONDS)
    return 0.5 * blsaw(f), 0.5 * naive_saw(f)


def zipper_pair() -> tuple[np.ndarray, np.ndarray]:
    t = _t()
    tone = 0.8 * np.sin(2 * np.pi * 330.0 * t)
    level = (t / SECONDS) ** 2
    hold = int(FS / 20)  # 20 updates per second, 16 levels
    stepped = np.round(level[(np.arange(len(level)) // hold) * hold] * 16) / 16
    return tone * level, tone * stepped


def click_pair() -> tuple[np.ndarray, np.ndarray]:
    t = _t()
    tone = 0.6 * np.cos(2 * np.pi * 440.0 * t)
    g = gates(4, 0.35, 0.65)
    return tone * ramp_gate(g, 8.0), tone * g


def dc_thump_pair() -> tuple[np.ndarray, np.ndarray]:
    t = _t()
    g = ramp_gate(gates(4, 0.35, 0.65), 5.0)
    note = 0.4 * blsaw(np.full_like(t, 220.0)) * g
    # The offset passes a 20 Hz coupling high-pass, which turns each step into a thump.
    return one_pole_hp(note, 20.0), one_pole_hp(note + 0.6 * g, 20.0)


def clipping_pair() -> tuple[np.ndarray, np.ndarray]:
    t = _t()
    x = np.sin(2 * np.pi * 220.0 * t) * ramp_gate(gates(1, 2.6, 3.0), 20.0)
    soft = np.tanh(1.5 * x) / np.tanh(1.5)
    hard = np.clip(4.0 * x, -1.0, 1.0)
    return 0.7 * soft, 0.7 * hard


def stepped_glide_pair() -> tuple[np.ndarray, np.ndarray]:
    t = _t()
    glide = np.clip((t - 0.5) / 1.5, 0.0, 1.0)
    f = 220.0 * 2.0 ** glide
    hold = int(0.12 * FS)  # about 8 control steps per second
    f_step = f[(np.arange(len(f)) // hold) * hold]
    return (0.6 * np.sin(2 * np.pi * _phase(f)),
            0.6 * np.sin(2 * np.pi * _phase(f_step)))


def beating_pair() -> tuple[np.ndarray, np.ndarray]:
    t = _t()
    a = blsaw(np.full_like(t, 110.0))
    b_same = blsaw(np.full_like(t, 110.0))
    b_detuned = blsaw(np.full_like(t, 110.7))
    return 0.3 * (a + b_same), 0.3 * (a + b_detuned)


def ringing_pair() -> tuple[np.ndarray, np.ndarray]:
    t = _t(4.0)
    x = 0.5 * blsaw(np.full_like(t, 110.0))
    high = svf_lowpass(x, np.full_like(t, 2000.0), 6.0)
    low = svf_lowpass(x, 50.0 * 5.0 ** (t / 4.0), 12.0)
    return high, low


MAKERS = {
    "aliasing": aliasing_pair, "zipper": zipper_pair, "click": click_pair,
    "dc_thump": dc_thump_pair, "clipping": clipping_pair,
    "stepped_glide": stepped_glide_pair, "beating": beating_pair, "ringing": ringing_pair,
}


def render() -> dict[str, tuple[np.ndarray, np.ndarray]]:
    """Every pair, both clips scaled by one gain to PEAK_DBFS."""
    target = 10 ** (PEAK_DBFS / 20)
    out = {}
    for p in PAIRS:
        a, b = MAKERS[p["id"]]()
        gain = target / max(np.abs(a).max(), np.abs(b).max())
        out[p["id"]] = (a * gain, b * gain)
    return out


def main() -> int:
    OUT.mkdir(parents=True, exist_ok=True)
    pairs = render()
    entries = []
    for p in PAIRS:
        clips = []
        for suffix, label, y in zip(("a", "b"), p["labels"], pairs[p["id"]]):
            cid = f"{p['id']}_{suffix}"
            sf.write(OUT / f"{cid}.wav", y, FS, subtype="PCM_16")
            spectrogram(y, OUT / f"{cid}.png")
            clips.append({"id": cid, "label": label, "audio": f"{cid}.wav",
                          "image": f"{cid}.png", "seconds": round(len(y) / FS, 3)})
        entries.append({"id": p["id"], "title": p["title"], "natural": p["natural"],
                        "listen": p["listen"], "clips": clips})
    manifest = {
        "task": "P5.13a",
        "renderer": "tools/guide_audition.py",
        "sample_rate": FS,
        "normalisation": f"peak {PEAK_DBFS} dBFS per pair (both clips share one gain)",
        "pairs": entries,
    }
    (OUT / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n",
                                       encoding="utf-8", newline="\n")
    print(f"{len(entries)} pairs -> {OUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
