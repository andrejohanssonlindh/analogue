"""P0.2: the analysis environment has the libraries it needs and they work."""

import numpy as np
import scipy.signal
import soundfile as sf
import tomli


def test_soundfile_roundtrip_float32(tmp_path):
    sr = 48_000
    t = np.arange(sr // 10) / sr
    x = (0.5 * np.sin(2 * np.pi * 440.0 * t)).astype(np.float32)
    path = tmp_path / "sine.wav"
    sf.write(path, x, sr, subtype="FLOAT")
    y, sr_read = sf.read(path, dtype="float32")
    assert sr_read == sr
    assert np.array_equal(x, y)


def test_scipy_signal_available():
    b, a = scipy.signal.butter(2, 0.25)
    assert len(b) == 3 and len(a) == 3


def test_tomli_parses():
    assert tomli.loads("x = 1.5")["x"] == 1.5
