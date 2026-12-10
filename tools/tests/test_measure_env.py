"""P2.4: envelope meter recovers RC segment time constants, attack time and sustain
level within 1% on synthetic analog-style ADSR curves."""

import math
import sys
from pathlib import Path

import numpy as np
import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import measure_env as me  # noqa: E402

SR = 48_000
REL = 0.01  # 1% time error


def rc_adsr(tau_a, target, tau_d, sustain, tau_r, gate_on, gate_off, total, v0=0.0, peak=1.0, sr=SR):
    """Continuous-time ADSR sampled at sr: attack charges from v0 toward `target` and
    switches to decay on reaching `peak`; decay falls toward `sustain`; release falls
    toward 0 from wherever the envelope is at gate-off."""
    t = np.arange(int(total * sr)) / sr
    t_a = tau_a * math.log((target - v0) / (target - peak))  # attack duration
    v = np.full_like(t, v0)

    def level(tt):
        if tt < gate_on:
            return v0
        u = tt - gate_on
        if u < t_a:
            return target + (v0 - target) * math.exp(-u / tau_a)
        return sustain + (peak - sustain) * math.exp(-(u - t_a) / tau_d)

    v_off = level(gate_off)
    for i, tt in enumerate(t):
        if tt < gate_off:
            v[i] = level(tt)
        else:
            v[i] = v_off * math.exp(-(tt - gate_off) / tau_r)
    return v, t_a, v_off


CASES = [
    # tau_a,   target, tau_d, sustain, tau_r, gate_on, gate_off, total
    (0.0002, 1.3, 0.010, 0.5, 0.005, 0.01, 0.2, 0.4),
    (0.002, 1.3, 0.050, 0.7, 0.030, 0.05, 0.6, 1.0),
    (0.050, 1.3, 0.300, 0.3, 0.200, 0.05, 2.5, 4.5),
    (0.500, 1.5, 1.000, 0.6, 1.500, 0.10, 8.0, 20.0),
    (2.000, 1.2, 3.000, 0.2, 5.000, 0.10, 30.0, 70.0),
]


@pytest.fixture(scope="module", params=CASES, ids=lambda c: f"ta{c[0]}_td{c[2]}_tr{c[4]}")
def case(request):
    p = request.param
    tau_a, target, tau_d, sustain, tau_r, on, off, total = p
    v, t_a, v_off = vectorised_adsr(*p)
    r = me.measure_segments(v, SR, gate_on_s=on, gate_off_s=off)
    return dict(zip(("tau_a", "target", "tau_d", "sustain", "tau_r", "on", "off", "total"), p)), t_a, r


def vectorised_adsr(tau_a, target, tau_d, sustain, tau_r, on, off, total, v0=0.0, peak=1.0):
    t = np.arange(int(total * SR)) / SR
    t_a = tau_a * math.log((target - v0) / (target - peak))
    u = t - on
    att = target + (v0 - target) * np.exp(-np.clip(u, 0, None) / tau_a)
    dec = sustain + (peak - sustain) * np.exp(-np.clip(u - t_a, 0, None) / tau_d)
    v = np.where(u < 0, v0, np.where(u < t_a, att, dec))
    u_off = off - on
    v_off = (target + (v0 - target) * math.exp(-u_off / tau_a)) if u_off < t_a else (
        sustain + (peak - sustain) * math.exp(-(u_off - t_a) / tau_d))
    v = np.where(t < off, v, v_off * np.exp(-np.clip(t - off, 0, None) / tau_r))
    return v, t_a, v_off


def test_vectorised_generator_matches_reference_loop():
    p = CASES[1]
    a, _, _ = rc_adsr(*p)
    b, _, _ = vectorised_adsr(*p)
    assert np.max(np.abs(a - b)) < 1e-12


def test_attack_time_and_tau(case):
    p, t_a, r = case
    assert r["attack"]["time_s"] == pytest.approx(t_a, rel=REL)
    assert r["attack"]["tau_s"] == pytest.approx(p["tau_a"], rel=REL)
    assert r["attack"]["target"] == pytest.approx(p["target"], rel=REL)
    assert r["attack"]["peak"] == pytest.approx(1.0, abs=1e-3)


def test_decay_tau_and_sustain(case):
    p, _, r = case
    assert r["decay"]["tau_s"] == pytest.approx(p["tau_d"], rel=REL)
    assert r["decay"]["sustain"] == pytest.approx(p["sustain"], abs=1e-3)


def test_release_tau(case):
    p, _, r = case
    assert r["release"]["tau_s"] == pytest.approx(p["tau_r"], rel=REL)
    assert r["release"]["t60_s"] == pytest.approx(p["tau_r"] * 3 * math.log(10), rel=REL)


def test_retrigger_from_nonzero_level():
    # Attack starting at 0.3 (e.g. a new note during release) toward target 1.3.
    p = (0.01, 1.3, 0.1, 0.5, 0.1, 0.02, 1.0, 1.6)
    v, t_a, _ = vectorised_adsr(*p, v0=0.3)
    r = me.measure_segments(v, SR, gate_on_s=0.02, gate_off_s=1.0)
    assert r["attack"]["start_level"] == pytest.approx(0.3, abs=1e-6)
    assert r["attack"]["time_s"] == pytest.approx(t_a, rel=REL)
    assert r["attack"]["tau_s"] == pytest.approx(0.01, rel=REL)


NOISE_SEEDS = range(20)


def _noisy_errors(p, level_db, seed):
    """Relative errors of attack time and the three time constants for case p with
    white noise at level_db (re full scale 1.0)."""
    tau_a, target, tau_d, sustain, tau_r, on, off, total = p
    v, t_a, _ = vectorised_adsr(*p)
    v = v + 10 ** (level_db / 20) * np.random.default_rng(seed).standard_normal(len(v))
    r = me.measure_segments(v, SR, gate_on_s=on, gate_off_s=off)
    return {
        "attack_time": r["attack"]["time_s"] / t_a - 1,
        "tau_a": r["attack"]["tau_s"] / tau_a - 1,
        "tau_d": r["decay"]["tau_s"] / tau_d - 1,
        "tau_r": r["release"]["tau_s"] / tau_r - 1,
    }


@pytest.mark.parametrize("level_db", [-100, -90, -80, -70])
@pytest.mark.parametrize("ci", range(len(CASES)))
def test_noise_does_not_break_fits(ci, level_db):
    # Verifier P2 finding 1: the meter must never raise on a valid noisy ADSR, and
    # every time stays within 1% for each of 20 noise seeds.
    worst = {}
    for seed in NOISE_SEEDS:
        for key, err in _noisy_errors(CASES[ci], level_db, seed).items():
            worst[key] = max(worst.get(key, 0.0), abs(err))
    assert all(e < REL for e in worst.values()), worst


def test_gate_off_during_attack_has_no_decay():
    # Note released before the peak: no decay segment, release from the attack level.
    p = (0.05, 1.3, 0.3, 0.5, 0.2, 0.01, 0.03, 1.5)
    v, _, v_off = vectorised_adsr(*p)
    r = me.measure_segments(v, SR, gate_on_s=0.01, gate_off_s=0.03)
    assert r["decay"] is None
    assert r["release"]["start_level"] == pytest.approx(v_off, rel=1e-3)
    assert r["release"]["tau_s"] == pytest.approx(0.2, rel=REL)


def test_gate_times_must_be_inside_signal():
    with pytest.raises(ValueError):
        me.measure_segments(np.zeros(SR), SR, gate_on_s=0.5, gate_off_s=2.0)


def linear_adsr(t_att, t_dec, sustain, t_rel, on, off, total):
    """ADSR made of straight lines (a digital-style envelope, not RC)."""
    t = np.arange(int(total * SR)) / SR
    u = t - on
    v = np.where(u < t_att, u / t_att, np.maximum(1 - (1 - sustain) * (u - t_att) / t_dec, sustain))
    v = np.where(u < 0, 0.0, v)
    v_off = float(np.interp(off, t, v))
    return np.where(t < off, v, np.maximum(v_off * (1 - (t - off) / t_rel), 0.0))


def test_rc_curves_have_shape_residual_at_noise_floor():
    # Verifier P2 finding 2 (PLAN §5 P2 "curve shapes"): RC segments fit to the noise.
    p = CASES[1]
    v, _, _ = vectorised_adsr(*p)
    clean = me.measure_segments(v, SR, gate_on_s=p[5], gate_off_s=p[6])
    noisy = me.measure_segments(
        v + 1e-4 * np.random.default_rng(1).standard_normal(len(v)), SR, gate_on_s=p[5], gate_off_s=p[6]
    )
    for seg in ("attack", "decay", "release"):
        assert clean[seg]["shape_residual"] < 1e-6, (seg, clean[seg])
        # Residual RMS equals the added noise RMS (1e-4) to within 20%.
        assert noisy[seg]["residual_rms"] == pytest.approx(1e-4, rel=0.2), (seg, noisy[seg])
    assert noisy["noise_rms"] == pytest.approx(1e-4, rel=0.2)


def test_linear_segments_give_large_shape_residual():
    v = linear_adsr(t_att=0.01, t_dec=0.1, sustain=0.5, t_rel=0.2, on=0.05, off=0.6, total=1.2)
    r = me.measure_segments(v, SR, gate_on_s=0.05, gate_off_s=0.6)
    for seg in ("decay", "release"):
        assert r[seg]["shape_residual"] > 1e-2, (seg, r[seg])
    # A straight attack is the RC curve's limit (target and tau -> infinity), so it
    # fits; its shape shows as a target far above the peak (the RC CASES use 1.2-1.5).
    assert r["attack"]["target"] > 100 * r["attack"]["peak"], r["attack"]
