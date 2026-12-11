"""P5.10: the committed filter audition renders match the render tool's clip list:
every clip has its WAV and spectrogram, at the stated length, 48 kHz mono 16-bit,
peak at most the normalisation target and not silent."""

import json
import sys
from pathlib import Path

import numpy as np
import soundfile as sf

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import filter_audition  # noqa: E402


def test_renders_match_clip_list():
    out = filter_audition.OUT
    m = json.loads((out / "manifest.json").read_text(encoding="utf-8"))
    assert [c["id"] for c in m["clips"]] == [c[0] for c in filter_audition.CLIPS]
    target = 10 ** (filter_audition.PEAK_DBFS / 20)
    for c in m["clips"]:
        assert (out / c["image"]).stat().st_size > 1000, c["id"]
        info = sf.info(out / c["audio"])
        assert (info.samplerate, info.channels, info.subtype) == (48_000, 1, "PCM_16"), c["id"]
        assert abs(info.frames / 48_000 - c["seconds"]) < 1e-3, c["id"]
        y, _ = sf.read(out / c["audio"])
        peak = float(np.abs(y).max())
        assert 0.01 < peak <= target + 1e-3, (c["id"], peak)
