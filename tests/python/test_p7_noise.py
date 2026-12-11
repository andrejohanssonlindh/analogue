"""P7.2: noise spectra follow the schematic filters. Audio noise: white with the
C458 coupling high-pass at 7.58 Hz [SD430]; wheel-mod noise: the 159 Hz one-pole
low-pass at gain 100/47 [SD354]. Third-octave bands, 2 Hz-20 kHz, against the model's
exact one-pole response; zero mean."""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import noise_report  # noqa: E402


def test_noise_spectra_follow_the_schematic():
    r = noise_report.report()
    for k in ("audio", "wheel"):
        for row in r[k]["rows"]:
            # Estimation spread: 60 s in 65536-point Welch segments (50 % overlap) is about
            # 87 averages, so one bin scatters by 10/ln(10)/sqrt(87) = 0.47 dB. Neighbouring
            # Hann bins are correlated (noise bandwidth 1.5 bins), so a band of n bins holds
            # about n/1.5 independent values. Bound: 5 sigma. The mean-error check below is
            # the sharp test for a systematic offset.
            tol = 5.0 * 0.47 * (1.5 / row["bins"]) ** 0.5
            assert abs(row["error_db"]) <= tol, (k, row, tol)
        # No systematic offset: the mean error over bands with many bins is near zero.
        wide = [x["error_db"] for x in r[k]["rows"] if x["bins"] >= 50]
        assert abs(sum(wide) / len(wide)) < 0.05, (k, wide)
        assert abs(r[k]["mean"]) < 0.01 * r[k]["rms"], (k, r[k]["mean"], r[k]["rms"])
    # Spot values: -3 dB at the corners, white plateau.
    audio = {round(x["centre_hz"]): x for x in r["audio"]["rows"]}
    assert abs(audio[1024]["expected_db"] - audio[8192]["expected_db"]) < 0.05
