"""Phase 4 report (P4.11): alias plots per PLAN section 5 P4.

Reads the measured reports (reports/osc-alias-<method>.json, osc-sync.json,
osc-polymod.json, osc-tuning.json, osc-range.json, osc-drift.json) and renders the saw at
each f0 with the naive and the chosen (minBLEP) oscillator for spectrum plots. Writes:
  reports/phase4/alias_vs_f0.png      alias dB vs f0, every waveform and method
  reports/phase4/saw_spectra.png      saw spectra at f0 = 110 ... 7040 Hz, naive vs minBLEP
  reports/phase4/sync_alias.png       hard-sync alias vs ratio 1:1.5 ... 1:7.9
  reports/phase4/polymod_alias.png    poly-mod FM alias vs depth 0/25/50/100 %
  reports/phase4.md                   summary with the numbers and the plots

Usage: .venv/Scripts/python tools/phase4_report.py
"""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402
import numpy as np  # noqa: E402
import soundfile as sf  # noqa: E402
from scipy.signal.windows import kaiser  # noqa: E402

sys.path.insert(0, str(Path(__file__).resolve().parent))
import measure_alias  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "reports" / "phase4"
F0S = [110.0, 440.0, 1760.0, 3520.0, 7040.0]
WAVES = {"saw": "Saw", "pulse50": "Pulse 50 %", "pulse10": "Pulse 10 %", "tri": "Triangle"}
METHODS = {"naive": "naive", "polyblep4": "4th-order polyBLEP", "minblep": "minBLEP (chosen)",
           "os2": "2x OS polyBLEP"}
# Categorical slots in fixed order (dataviz reference palette).
SERIES = ["#257de0", "#f47230", "#00b894", "#f2a600", "#ee7fac", "#008a17"]
TEXT2 = "#666666"
GRID = "#e6e6e6"


def _load(name: str) -> dict:
    return json.loads((ROOT / "reports" / name).read_text(encoding="utf-8"))


def _style(ax, title: str) -> None:
    ax.set_title(title, fontsize=9, loc="left")
    ax.grid(True, color=GRID, linewidth=0.6)
    ax.tick_params(labelsize=7, colors=TEXT2)
    for s in ("top", "right"):
        ax.spines[s].set_visible(False)
    for s in ("left", "bottom"):
        ax.spines[s].set_color("#bbbbbb")


def alias_vs_f0(thr: dict) -> dict:
    data = {m: _load(f"osc-alias-{m}.json") for m in METHODS}
    fig, axes = plt.subplots(1, 4, figsize=(11, 3.0), sharey=True)
    bands = thr["osc"]["alias"]
    steps = [(80, 1000, bands["saw_pulse_f0_le_1k_db"]["max"]),
             (1000, 4000, bands["saw_pulse_f0_le_4k_db"]["max"]),
             (4000, 8500, bands["saw_pulse_f0_le_8k_db"]["max"])]
    for ax, (wave, label) in zip(axes, WAVES.items()):
        for i, (m, mlabel) in enumerate(METHODS.items()):
            y = [data[m]["alias_db"][wave][f"{f:g}"] for f in F0S]
            ax.plot(F0S, y, marker="o", markersize=4, linewidth=2, color=SERIES[i], label=mlabel)
        if wave != "tri":
            for lo, hi, v in steps:
                ax.plot([lo, hi], [v, v], color="#191919", linewidth=1, linestyle="--")
        ax.set_xscale("log")
        ax.set_xticks(F0S, [f"{f:g}" for f in F0S])
        ax.minorticks_off()
        ax.set_xlabel("f0, Hz", fontsize=8, color=TEXT2)
        _style(ax, label)
    axes[0].set_ylabel("alias re fundamental, dB", fontsize=8, color=TEXT2)
    axes[0].legend(fontsize=7, frameon=False, loc="upper left")
    fig.suptitle("Alias power in 20 Hz-16 kHz by band-limiting method (dashed: saw/pulse "
                 "thresholds)", fontsize=10, x=0.01, ha="left")
    fig.tight_layout()
    fig.savefig(OUT / "alias_vs_f0.png", dpi=110)
    plt.close(fig)
    return data


def _spectrum(x: np.ndarray, sr: float, f0: float):
    """Harmonic levels (power within the guard window of each k*f0) and a peak-hold trace
    of every other bin, both in dB re the fundamental."""
    n = measure_alias.DEFAULT_N
    seg = x[-n:]
    p = np.abs(np.fft.rfft(seg * kaiser(n, measure_alias.KAISER_BETA))) ** 2
    df = sr / n
    g = measure_alias.guard_bins()
    near = np.zeros(len(p), dtype=bool)
    hf, hp = [], []
    k = 1
    while k * f0 < sr / 2:
        c = int(round(k * f0 / df))
        near[max(0, c - g): c + g + 1] = True
        hf.append(k * f0)
        hp.append(p[max(0, c - g): c + g + 1].sum())
        k += 1
    ref = hp[0]
    floor = ref * 1e-20
    hdb = 10 * np.log10(np.maximum(np.array(hp), floor) / ref)
    adb = 10 * np.log10(np.maximum(p, floor) / ref)
    adb[near] = np.nan
    adb[: int(measure_alias.BAND_HZ[0] / df) + 1] = np.nan  # DC: outside the band
    chunk = max(1, len(p) // 1500)
    m = len(p) // chunk * chunk
    f = (np.arange(m) * df).reshape(-1, chunk)[:, 0]
    blk = adb[:m].reshape(-1, chunk)
    ok = ~np.all(np.isnan(blk), axis=1)
    hold = np.full(len(f), np.nan)
    hold[ok] = np.nanmax(blk[ok], axis=1)
    return np.array(hf), hdb, f, hold


def saw_spectra() -> None:
    fig, axes = plt.subplots(len(F0S), 2, figsize=(11, 9.0), sharex=True, sharey=True)
    for col, method in enumerate(["naive", "minblep"]):
        with tempfile.TemporaryDirectory() as tmp:
            subprocess.run(["cargo", "run", "-q", "--release", "-p", "dsp", "--example",
                            "osc_alias", "--", method, tmp],
                           cwd=ROOT, check=True, capture_output=True, text=True)
            for row, f0 in enumerate(F0S):
                x, sr = sf.read(Path(tmp) / f"saw_{f0:g}.wav", dtype="float64")
                hf, hdb, f, alias = _spectrum(x, sr, f0)
                ax = axes[row, col]
                ax.plot(f / 1000, alias, color=SERIES[1], linewidth=0.8,
                        label="all other bins, peak-hold (alias)")
                ax.plot(hf / 1000, hdb, linestyle="none", marker="o",
                        markersize=2.5 if f0 < 400 else 4, color=SERIES[0],
                        label="harmonics k·f0")
                ax.axvspan(16, 24, color="#f2f2f2", zorder=0)
                ax.set_ylim(-180, 5)
                _style(ax, f"{METHODS[method]}, saw, f0 = {f0:g} Hz")
                if row == len(F0S) - 1:
                    ax.set_xlabel("frequency, kHz (shaded: outside the 16 kHz metric band)",
                                  fontsize=8, color=TEXT2)
                if col == 0:
                    ax.set_ylabel("dB re f0", fontsize=8, color=TEXT2)
    axes[0, 0].legend(fontsize=7, frameon=False, loc="lower left")
    fig.suptitle("Saw spectra at 48 kHz: naive vs chosen minBLEP oscillator (peak-hold, "
                 "Kaiser beta 20, 2^17 points)", fontsize=10, x=0.01, ha="left")
    fig.tight_layout()
    fig.savefig(OUT / "saw_spectra.png", dpi=100)
    plt.close(fig)


def sync_alias(limit: float) -> dict:
    d = _load("osc-sync.json")
    fig, axes = plt.subplots(1, 3, figsize=(11, 3.0), sharey=True)
    for ax, wave in zip(axes, ["saw", "pulse50", "tri"]):
        keys = d["alias_db"][wave]
        for i, f0 in enumerate(["110", "440", "1760"]):
            pts = sorted((float(k.split("x")[1]), v) for k, v in keys.items()
                         if k.split("x")[0] == f0)
            ax.plot([p[0] for p in pts], [p[1] for p in pts], marker="o", markersize=4,
                    linewidth=2, color=SERIES[i], label=f"master {f0} Hz")
        ax.axhline(limit, color="#191919", linewidth=1, linestyle="--")
        ax.set_xlabel("sync ratio (OSC A / OSC B)", fontsize=8, color=TEXT2)
        _style(ax, WAVES[wave])
    axes[0].set_ylabel("alias re master f0, dB", fontsize=8, color=TEXT2)
    axes[0].legend(fontsize=7, frameon=False, loc="upper right")
    fig.suptitle("Hard sync: alias power vs ratio (dashed: -60 dB threshold)", fontsize=10,
                 x=0.01, ha="left")
    fig.tight_layout()
    fig.savefig(OUT / "sync_alias.png", dpi=110)
    plt.close(fig)
    return d


def polymod_alias(limit: float) -> dict:
    d = _load("osc-polymod.json")
    depths = [0, 25, 50, 100]
    fig, axes = plt.subplots(1, 3, figsize=(11, 3.4), sharey=True)
    for ax, wave in zip(axes, ["saw", "pulse50", "tri"]):
        i = 0
        for mod in ["saw", "tri"]:
            for f0 in ["110", "440", "1760"]:
                y = [d["alias_db"][wave][f"{mod}:{f0}:{p}%"] for p in depths]
                ax.plot(depths, y, marker="o", markersize=4, linewidth=2, color=SERIES[i],
                        linestyle="-" if mod == "saw" else ":",
                        label=f"{mod} mod, OSC B {f0} Hz")
                i += 1
        ax.axhline(limit, color="#191919", linewidth=1, linestyle="--")
        ax.axvspan(50, 100, color="#f2f2f2", zorder=0)
        ax.set_xticks(depths)
        ax.set_xlabel("poly-mod OSC B amount, % (shaded: outside threshold scope)",
                      fontsize=8, color=TEXT2)
        _style(ax, f"carrier: {WAVES[wave]}")
    axes[0].set_ylabel("alias re harmonic power, dB", fontsize=8, color=TEXT2)
    h, lab = axes[0].get_legend_handles_labels()
    fig.legend(h, lab, fontsize=7, frameon=False, loc="lower center", ncol=6)
    fig.suptitle("Poly-mod FM (OSC B -> OSC A, exponential, carrier at 2x OSC B): alias vs "
                 "depth (dashed: -60 dB threshold)", fontsize=10, x=0.01, ha="left")
    fig.tight_layout(rect=(0, 0.08, 1, 1))
    fig.savefig(OUT / "polymod_alias.png", dpi=110)
    plt.close(fig)
    return d


def _table(rows: list[list[str]]) -> str:
    out = ["| " + " | ".join(rows[0]) + " |", "|" + "---|" * len(rows[0])]
    out += ["| " + " | ".join(r) + " |" for r in rows[1:]]
    return "\n".join(out)


def main() -> int:
    OUT.mkdir(parents=True, exist_ok=True)
    thr = tomllib.loads((ROOT / "tests" / "thresholds.toml").read_text(encoding="utf-8"))
    limit = thr["osc"]["sync_polymod"]["alias_db"]["max"]
    alias = alias_vs_f0(thr)
    saw_spectra()
    sync = sync_alias(limit)
    pm = polymod_alias(limit)
    metrics = {}
    for f in sorted((ROOT / "reports" / "metrics").glob("*.json")):
        metrics.update(json.loads(f.read_text(encoding="utf-8")))
    osc_keys = [k for k in sorted(metrics) if k.split(".")[0] in ("osc", "tuning", "drift")]

    def bound(key: str) -> str:
        node = thr
        for part in key.split("."):
            node = node[part]
        return " ".join(f"{k} {node[k]}" for k in ("min", "max") if k in node)

    rows = [["metric", "measured", "threshold"]]
    rows += [[k, f"{metrics[k]}", bound(k)] for k in osc_keys]
    cmp_rows = [["method", "latency", "<=1 kHz", "<=4 kHz", "<=8 kHz"]]
    for m, label in METHODS.items():
        t = alias[m]["thresholds"]
        cmp_rows.append([label, str(alias[m]["latency_samples"])] +
                        [f"{t[k]['worst_db']:.1f}" for k in
                         ("osc.alias.saw_pulse_f0_le_1k_db", "osc.alias.saw_pulse_f0_le_4k_db",
                          "osc.alias.saw_pulse_f0_le_8k_db")])
    drift = _load("osc-drift.json")
    rng = _load("osc-range.json")
    md = f"""# Phase 4 report: oscillators (CEM3340 model)

Generated by `tools/phase4_report.py` from the measured reports in `reports/`. All
renders at 48 kHz; alias = power in 20 Hz-16 kHz away from the harmonic lines, Kaiser
beta 20, 2^17-point FFT (`tools/measure_alias.py`).

## Threshold metrics

{_table(rows)}

## Band-limiting candidates (P4.3-P4.6, D-015)

Worst saw/pulse alias (dB re fundamental) per threshold band:

{_table(cmp_rows)}

![alias vs f0](phase4/alias_vs_f0.png)

![saw spectra](phase4/saw_spectra.png)

## Hard sync (P4.7, D-011)

Ratios 1:1.5, 1:2.5, 1:3.7, 1:5.3 and 1:7.9 at master 110 / 440 / 1760 Hz. Worst saw/pulse
alias {sync['worst_saw_pulse_db']} dB (threshold {limit} dB).

![sync alias](phase4/sync_alias.png)

## Poly-mod FM (P4.8, D-016)

Exponential FM of OSC A by OSC B (saw or triangle) at 0 / 25 / 50 / 100 % of the
amount-10 depth (1.993 octaves). Worst saw/pulse alias at <= 50 %: {pm['worst_saw_pulse_db']} dB
(threshold {limit} dB). At 100 % the saw-modulated saw reaches
{max(pm['alias_db']['saw'][f'saw:{f}:100%'] for f in ('110', '440', '1760')):.1f} dB (worst f0) and
the triangle-modulated triangle carrier with OSC B at 1760 Hz {pm['alias_db']['tri']['tri:1760:100%']} dB
(outside the threshold scope). Scope (D-016): saw/pulse carriers for OSC B up to 1760 Hz
(carrier up to 3520 Hz); every carrier including the triangle with carrier <= 2 kHz is at
most {max(v for w in pm['alias_db'] for k, v in pm['alias_db'][w].items() if int(k.split(':')[2][:-1]) <= 50 and 2 * float(k.split(':')[1]) <= 2000):.1f} dB at <= 50 %. The triangle carrier at 3520 Hz reaches
{pm['alias_db']['tri']['tri:1760:50%']} dB at 50 % (see D-016).

![poly-mod alias](phase4/polymod_alias.png)

## OSC B modes (P4.9, D-017)

| case | CV, V | measured Hz |
|---|---|---|
""" + "\n".join(f"| {k} | {v['cv']:.4f} | {v['measured_hz']:.6g} |" for k, v in rng.items()) + f"""

## Drift and start phase (P4.10, D-018)

RMS drift over 10 oscillators x 1 h: slop 0 {drift['slop_0']['rms_cents']} cents, slop 1
{drift['slop_1']['rms_cents']:.3f} cents (max {drift['slop_1']['max_abs_cents']:.2f}), slop 2
{drift['slop_2']['rms_cents']:.3f} cents. Rendered pitch follows the drift within
{drift['audio']['max_window_error_cents']:.4f} cents per 1 s window over 10 minutes.
"""
    (ROOT / "reports" / "phase4.md").write_text(md, encoding="utf-8", newline="\n")
    print("wrote reports/phase4.md and reports/phase4/*.png")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
