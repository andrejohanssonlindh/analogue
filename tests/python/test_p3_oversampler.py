"""P3.2: the oversampler's measured responses meet the PLAN §6 thresholds
(stopband >= 100 dB, passband ripple <= 0.01 dB to 18 kHz at 48 kHz), for 2x and 4x,
up and down. Responses are taken from the Rust implementation's impulse responses
(crates/dsp/examples/oversampler_ir.rs), not from the design. Writes
reports/metrics/oversampler.json (checked by tools/check.py against
tests/thresholds.toml) and reports/oversampler.json (details and latency)."""

import json
import subprocess
import sys
import tomllib
from pathlib import Path

import numpy as np
import pytest
from scipy.signal import freqz

ROOT = Path(__file__).resolve().parents[2]
BASE_SR = 48_000
PASS_HZ = 18_000
# Bands whose content would image into / alias onto 0-18 kHz (output rate of each stage
# cascade): 2x at 96 kHz; 4x at 192 kHz (images of 0-18 kHz around 48, 96 and 144 kHz).
STOP_BANDS = {2: [(30_000, 48_000)], 4: [(30_000, 66_000), (78_000, 96_000)]}


@pytest.fixture(scope="module")
def irs():
    out = subprocess.run(
        ["cargo", "run", "-q", "--release", "-p", "dsp", "--example", "oversampler_ir"],
        cwd=ROOT, check=True, capture_output=True, text=True,
    ).stdout
    return json.loads(out)


def up_filter(irs, r):
    return np.asarray(irs[f"up_x{r}"], dtype=np.float64) / r  # remove interpolation gain


def down_filter(irs, r):
    """Reassemble the decimation filter h[k] from the phase responses:
    an impulse at high-rate index s gives y[n] = h[r n - s]."""
    taps = {}
    for p in range(r):
        s = irs["offset"] * r + p
        for n, v in enumerate(irs[f"down_x{r}_phase{p}"]):
            taps[r * n - s] = v
    ks = sorted(taps)
    return np.array([taps[k] for k in range(ks[0], ks[-1] + 1)], dtype=np.float64)


def response(h, fs):
    f = np.linspace(0, fs / 2, 1 << 16)
    _, H = freqz(h, worN=f, fs=fs)
    return f, np.abs(H) / abs(np.sum(h))


def evaluate(h, r):
    f, H = response(h, BASE_SR * r)
    pb = 20 * np.log10(H[f <= PASS_HZ])
    att = min(-20 * np.log10(H[(f >= a) & (f <= b)].max()) for a, b in STOP_BANDS[r])
    return {"stopband_db": float(att), "passband_ripple_db": float(pb.max() - pb.min()), "dc_gain": float(np.sum(h))}


def test_generated_coefficients_are_current():
    r = subprocess.run([sys.executable, str(ROOT / "tools" / "design_halfband.py"), "--check"])
    assert r.returncode == 0


def test_oversampler_meets_thresholds(irs):
    results = {}
    for r in (2, 4):
        results[f"up_x{r}"] = evaluate(up_filter(irs, r), r)
        results[f"down_x{r}"] = evaluate(down_filter(irs, r), r)
        results[f"latency_x{r}_base_samples"] = irs[f"latency_x{r}"]
    for name, res in results.items():
        if isinstance(res, dict):
            assert res["dc_gain"] == pytest.approx(1.0, abs=1e-5), (name, res)

    stop = min(v["stopband_db"] for v in results.values() if isinstance(v, dict))
    ripple = max(v["passband_ripple_db"] for v in results.values() if isinstance(v, dict))
    th = tomllib.loads((ROOT / "tests" / "thresholds.toml").read_text(encoding="utf-8"))["oversampler"]
    assert stop >= th["stopband_db"]["min"], results
    assert ripple <= th["passband_ripple_db"]["max"], results

    (ROOT / "reports" / "metrics").mkdir(parents=True, exist_ok=True)
    (ROOT / "reports" / "metrics" / "oversampler.json").write_text(
        json.dumps({"oversampler.stopband_db": round(stop, 3), "oversampler.passband_ripple_db": round(ripple, 6)}, indent=2)
        + "\n",
        encoding="utf-8", newline="\n",
    )
    (ROOT / "reports" / "oversampler.json").write_text(
        json.dumps({k: ({kk: round(vv, 6) for kk, vv in v.items()} if isinstance(v, dict) else v)
                    for k, v in results.items()}, indent=2) + "\n",
        encoding="utf-8", newline="\n",
    )


def test_reassembled_down_filter_matches_up_filter(irs):
    # Up and down use the same halfband cascade; their measured filters must agree.
    for r in (2, 4):
        u, d = up_filter(irs, r), down_filter(irs, r)
        u = np.trim_zeros(u, "b")
        d = np.trim_zeros(np.trim_zeros(d, "f"), "b")
        u = np.trim_zeros(u, "f")
        assert len(u) == len(d)
        assert np.max(np.abs(u - d)) < 1e-6
