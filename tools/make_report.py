#!/usr/bin/env python3
"""P14.3: write REPORT.md, the project's final report (PLAN §5 Phase 14).

Sections: summary, what was built, metrics against every threshold (from
tests/thresholds.toml and reports/metrics/*.json, the same loaders check.py uses) with
plots, every DECISIONS.md entry summarised, open items (BLOCKERS.md and open tasks), and
known differences from the hardware (the SPEC's UNVERIFIED register plus product
choices). Plots go to reports/report/. check.py runs it before the tests, so the report
is current at every commit; a test fails when REPORT.md is stale.
Usage: tools/make_report.py [--check]
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import check  # noqa: E402  (load_thresholds, load_metrics: the threshold step's own loaders)

PLOTS = ROOT / "reports" / "report"

# Palette: dataviz reference instance, categorical slots 1-2 and text inks (light surface).
BLUE, ORANGE = "#257de0", "#f47230"
INK, MUTED, GRID = "#191919", "#666666", "#e3e3e3"

BUILT = """\
A browser emulation of a five-voice analog polysynth of the late 1970s, modelled on
the rev 3 circuit (product name Fivefold; the panel layout follows the original, the
styling is our own).

- **DSP** (`crates/dsp`, no_std): band-limited oscillators (minimum-phase BLEP/BLAMP),
  hard sync and audio-rate poly-mod FM; a nonlinear 4-pole ladder (Newton-Raphson
  solver, per-section saturation and asymmetry, internal noise) at 4x oversampling
  with polyphase halfband resamplers; envelopes with the measured time law; OTA mixer
  and final VCA models; LFO, wheel-mod, poly-mod, glide, noise; per-voice tolerances
  and slow drift, scaled by one "analog imperfection" (slop) setting.
- **Engine** (`crates/engine`): 5 voices (1-10 as a setting), voice assignment,
  unison, knob smoothing or rev3 stepped knobs, global settings, Retune; the voices'
  ladders and resamplers run four voices per SIMD vector.
- **Tools**: a render CLI (`crates/render`), a versioned patch format generated from
  `spec/controls.json` (the single source of truth for every control), fuzzing,
  long-run stability, measurement scripts and reports for every threshold.
- **Web** (`web/`): the engine as a {wasm_kb} kB WASM module (SIMD) in an AudioWorklet
  (shared-memory event ring, message-port fallback), CPU meter and automatic 4x to 2x
  quality fallback, Web MIDI, computer and on-screen keyboards; a panel generated from
  `controls.json` with full knob interaction, programs (search, save, import/export),
  a settings sheet, a swipe-page mobile layout with 44 px touch targets and WCAG 2.1
  AA accessibility; GitHub Pages deployment with a service-worker isolation shim.
- **Presets**: {presets} original programs with renders and loudness measurements, and a
  listening page with every render plus live play (`web/audition/index.html`).
"""

PRODUCT_CHOICES = """\
Product choices that differ from the instrument on purpose (DECISIONS in brackets):

- Knobs are smooth by default; the rev3's stored resolution is the "Stepped" knob
  mode [D-041, D-007].
- Voice count 1-10 (5 is the instrument), tuning reference A4 415-466 Hz, MIDI channel
  and optional velocity (level only; the instrument has none) are settings [D-041].
- Programs are a named, searchable list with JSON import/export instead of banks,
  groups and the Record button; the settings sheet and a Retune button replace button
  combinations [P11.3, P11.4].
- Filter oversampling drops from 4x to 2x automatically when the device cannot keep
  up [D-028, P13.4].
- The polyphonic sequencer interface, cassette interface and program dump are not
  emulated (out of scope, PLAN §2).
- Output hiss is a placeholder level, not a measured one [D-033].
"""


def md_table(header: list[str], rows: list[list[str]]) -> str:
    out = ["| " + " | ".join(header) + " |", "|" + "|".join("---" for _ in header) + "|"]
    out += ["| " + " | ".join(r) + " |" for r in rows]
    return "\n".join(out)


def fmt(x: float) -> str:
    if isinstance(x, bool):
        return str(x)
    if x == 0:
        return "0"
    a = abs(x)
    if a >= 1000 or a < 0.001:
        return f"{x:.3g}"
    return f"{x:.4g}"


def metrics_section() -> tuple[str, int, int]:
    thresholds = check.load_thresholds() or {}
    metrics = check.load_metrics()
    rows, passed, unmeasured = [], 0, 0
    for key in sorted(thresholds):
        t = thresholds[key]
        limit = " and ".join(f"{'≥' if k == 'min' else '≤'} {fmt(t[k])}" for k in ("min", "max") if k in t)
        if key in metrics:
            v = metrics[key]
            ok = ("min" not in t or v >= t["min"]) and ("max" not in t or v <= t["max"])
            passed += ok
            status, value = ("pass" if ok else "FAIL"), fmt(v)
        else:
            unmeasured += 1
            status, value = "not measured", "–"
        note = str(t.get("note", "")).replace("|", "/")
        rows.append([f"`{key}`", limit, value, str(t.get("unit", "")), status, note])
    table = md_table(["Metric", "Threshold", "Measured", "Unit", "Status", "What it measures"], rows)
    return table, passed, unmeasured


def decisions() -> list[tuple[str, str]]:
    """(id, title) per DECISIONS.md entry; each title states the decision and its task."""
    text = (ROOT / "DECISIONS.md").read_text(encoding="utf-8")
    return re.findall(r"^## (D-\d{3}) (.+)$", text, re.M)


def open_items() -> str:
    blockers = (ROOT / "BLOCKERS.md").read_text(encoding="utf-8")
    lines = []
    for m in re.finditer(r"^## (.+)$", blockers, re.M):
        head = m.group(1)
        if head.startswith("<task"):
            continue
        state = "resolved" if "RESOLVED" in head else ("note" if "NOTE" in head else "open")
        lines.append(f"- BLOCKERS: {head} ({state})")
    tasks = (ROOT / "TASKS.md").read_text(encoding="utf-8")
    for m in re.finditer(r"^- \[( |!)\] (\S+) (.+)$", tasks, re.M):
        mark, tid, rest = m.groups()
        what = re.split(r" \(deps:| —", rest)[0]
        kind = "blocked" if mark == "!" else ("waiting for the user" if "[HUMAN]" in rest else "open")
        lines.append(f"- {tid} {what} ({kind})")
    return "\n".join(lines) if lines else "- none"


def unverified_register() -> str:
    spec = (ROOT / "spec" / "SPEC.md").read_text(encoding="utf-8")
    m = re.search(r"## 7\. UNVERIFIED register\n\n(\|.+?)(?:\n\n|\Z)", spec, re.S)
    return m.group(1).strip() if m else "(register not found)"


def plot_cpu() -> str:
    import matplotlib

    matplotlib.use("Agg")
    import matplotlib.pyplot as plt

    # D-050 before/after (back-to-back runs, dev PC); current values from reports/metrics.
    cats = ["Native, High (4×)", "Native, Standard (2×)", "WASM, High (4×)", "WASM, Standard (2×)"]
    before = [7.20, 10.00, 3.94, 5.56]
    after = [7.79, 10.46, 4.18, 5.78]
    fig, ax = plt.subplots(figsize=(7.2, 3.4), dpi=150)
    y = range(len(cats))
    h = 0.36
    ax.barh([i + h / 2 for i in y], before, height=h - 0.04, color=ORANGE, label="before P13.3")
    ax.barh([i - h / 2 for i in y], after, height=h - 0.04, color=BLUE, label="after P13.3 (D-050)")
    for i, v in enumerate(after):
        ax.text(v + 0.15, i - h / 2, f"{v:.2f}×", va="center", fontsize=8, color=INK)
    for i, lim in [(0, 5.0), (2, 3.0)]:  # the High-quality thresholds (D-043)
        ax.plot([lim, lim], [i - 0.45, i + 0.45], color=INK, lw=1.2, ls="--")
        ax.text(lim + 0.12, i - 0.62, f"threshold ≥ {lim:g}×", fontsize=7.5, color=MUTED, ha="left", va="center")
    ax.set_yticks(list(y), cats, fontsize=8.5, color=INK)
    ax.invert_yaxis()
    ax.set_xlabel("real-time factor (5 voices, full modulation, one core)", fontsize=8.5, color=MUTED)
    ax.set_title("Engine speed by build and quality", fontsize=10, color=INK, loc="left")
    ax.grid(axis="x", color=GRID, lw=0.6)
    ax.set_axisbelow(True)
    for s in ("top", "right", "left"):
        ax.spines[s].set_visible(False)
    ax.legend(fontsize=8, frameon=False, loc="lower right")
    fig.tight_layout()
    out = PLOTS / "cpu.png"
    fig.savefig(out, metadata={"Software": None})
    plt.close(fig)
    return out.relative_to(ROOT).as_posix()


def plot_loudness() -> str:
    import matplotlib

    matplotlib.use("Agg")
    import matplotlib.pyplot as plt

    rep = json.loads((ROOT / "reports" / "presets.json").read_text(encoding="utf-8"))
    noted = {e["file"] for e in json.loads((ROOT / "presets" / "index.json").read_text(encoding="utf-8"))["presets"]
             if e.get("level_note")}
    rows = sorted(rep["presets"], key=lambda r: r["lu_from_median"])
    fig, ax = plt.subplots(figsize=(7.2, 6.4), dpi=150)
    ax.axvspan(-3, 3, color=GRID, alpha=0.5, lw=0)
    ax.text(-2.9, len(rows) - 0.3, "±3 LU test bound", fontsize=7.5, color=MUTED, va="center")
    ax.set_ylim(-0.6, len(rows) + 0.1)
    colors = [ORANGE if r["file"] in noted else BLUE for r in rows]
    ax.barh(range(len(rows)), [r["lu_from_median"] for r in rows], height=0.7, color=colors)
    for i, r in enumerate(rows):
        if r["file"] in noted:
            ax.text(-0.2, i, "level note", fontsize=7, color=INK, ha="right", va="center")
    ax.axvline(0, color=INK, lw=0.8)
    ax.set_yticks(range(len(rows)), [r["name"] for r in rows], fontsize=7.5, color=INK)
    ax.set_xlabel(f"LU from the set's median ({rep['median_lufs']:.1f} LUFS, BS.1770 integrated)",
                  fontsize=8.5, color=MUTED)
    ax.set_title("Factory program loudness against the median", fontsize=10, color=INK, loc="left")
    ax.grid(axis="x", color=GRID, lw=0.6)
    ax.set_axisbelow(True)
    for s in ("top", "right", "left"):
        ax.spines[s].set_visible(False)
    fig.tight_layout()
    out = PLOTS / "loudness.png"
    fig.savefig(out, metadata={"Software": None})
    plt.close(fig)
    return out.relative_to(ROOT).as_posix()


def build(plots: bool) -> str:
    table, passed, unmeasured = metrics_section()
    total = passed + unmeasured
    cpu_png = "reports/report/cpu.png"
    loud_png = "reports/report/loudness.png"
    if plots:
        PLOTS.mkdir(parents=True, exist_ok=True)
        cpu_png, loud_png = plot_cpu(), plot_loudness()
    dec = decisions()
    wasm_kb = round(json.loads((ROOT / "reports" / "wasm-size.json").read_text(encoding="utf-8"))["bytes"] / 1000)
    n_presets = len(json.loads((ROOT / "presets" / "index.json").read_text(encoding="utf-8"))["presets"])
    dec_table = md_table(["Entry", "Decision (task, date)"], [[d, t.replace("|", "/")] for d, t in dec])
    return f"""# Fivefold — final report

Generated by `tools/make_report.py` from the repository's own records; do not edit by
hand. Inputs: `tests/thresholds.toml`, `reports/metrics/`, `reports/presets.json`,
`DECISIONS.md`, `BLOCKERS.md`, `TASKS.md`, `spec/SPEC.md`.

## 1. Summary

- {passed} of {total} thresholds measured and passing; {unmeasured} not measurable here
  (the phone CPU check, task P14.4, needs the user's phone).
- {len(dec)} design decisions recorded with alternatives and evidence (section 4).
- Open items and the tasks that wait for the user are in section 5; known differences
  from the hardware in section 6.

## 2. What was built

{BUILT.format(wasm_kb=wasm_kb, presets=n_presets)}
## 3. Metrics against thresholds

Every threshold in `tests/thresholds.toml` with its measured value (`reports/metrics/`,
written by the tests). `py -3 tools/check.py` fails if any measured value is outside
its threshold. CPU figures are for one core of the development PC.

{table}

![Engine speed by build and quality]({cpu_png})

CPU: native and WASM real-time factors before and after the P13.3 resampler lanes
(D-050), with the thresholds re-based in D-043. The phone target (≤ 50 % of a
quantum at 2x) is task P14.4.

![Factory program loudness against the median]({loud_png})

Preset loudness (P12.2): integrated loudness of each program's demo render against
the set's median. The test bound is ±3 LU, except for programs whose index entry
carries a level note saying why (at most 3; here Closed Hat and Squelch, both
intentionally quiet).

Further plots from the measurement phases: `reports/phase4/` (oscillator alias,
sync and poly-mod alias), the filter reports in `reports/filter-*.json`, and the
listening material in `web/public/audition/`.

## 4. Decisions

One line per `DECISIONS.md` entry. Each entry holds the options considered, the
measured evidence and the reason for the choice.

{dec_table}

## 5. Open items

{open_items()}

## 6. Known differences from the hardware

Hardware values that no source states exactly are marked UNVERIFIED in
`spec/SPEC.md` and resolved by the decisions below with a rationale; their sound
may differ from a real instrument (and real instruments differ from each other):

{unverified_register()}

{PRODUCT_CHOICES}
## 7. Reproduce

- All checks: `py -3 tools/check.py` (Rust tests, WASM build, measurements, thresholds,
  web tests).
- Preset renders and the listening page: `.venv/Scripts/python tools/build_audition.py`,
  then `npm --prefix web run dev` and open `/audition/`.
- This report: `.venv/Scripts/python tools/make_report.py`.
"""


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--check", action="store_true", help="exit 1 if REPORT.md is stale (no plots)")
    a = ap.parse_args()
    out = ROOT / "REPORT.md"
    text = build(plots=not a.check)
    if a.check:
        cur = out.read_text(encoding="utf-8") if out.exists() else ""
        if cur != text:
            print("REPORT.md is stale: run tools/make_report.py")
            return 1
        return 0
    out.write_text(text, encoding="utf-8", newline="\n")
    print(f"wrote {out.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
