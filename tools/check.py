"""The one command that must pass before a task is marked done.

Usage:  py -3 tools/check.py [--only NAME ...] [--list]

Runs, in order, and keeps going after a failure so the summary is complete:
  fmt        cargo fmt --all --check
  clippy     cargo clippy --workspace --all-targets -- -D warnings
  cargo-test cargo test --workspace
  wasm-build tools/build_wasm.py: cargo build -p wasm (wasm32, wasm-release), copied to
             web/public/wasm/fivefold.wasm
  wasm-report tools/wasm_report.py: simd128 enabled, exports present; writes
             reports/wasm-size.json
  pytest     .venv python -m pytest tools/tests and tests/python, one process per test
             file in parallel; files that read other tests' outputs (LATE) and timing
             tests (TIMED) run afterwards, alone
  thresholds tests/thresholds.toml parses; every metric in reports/metrics/*.json
             has a threshold and meets it
  web-test   npm --prefix web run test (only once web/package.json exists)
  web-cpu    npm --prefix web run test:cpu: the WASM real-time factor, alone (D-055)

Threshold file format (tests/thresholds.toml): nested tables whose leaves are
inline tables with `min` and/or `max` (and optional `unit`, `note`), e.g.
    [osc.alias]
    f0_le_1k_db = { max = -90.0, unit = "dB" }
Metric files (reports/metrics/*.json) are flat objects of dotted key -> number:
    { "osc.alias.f0_le_1k_db": -93.4 }

Exit code 0 only if every step passed. A summary is written to
reports/check-summary.txt (gitignored).
"""

from __future__ import annotations

import argparse
import json
import math
import os
import shutil
import subprocess
import sys
import tempfile
import time
from dataclasses import dataclass, field
from pathlib import Path

try:
    import tomllib
except ModuleNotFoundError:  # Python < 3.11
    import tomli as tomllib  # type: ignore[no-redef]

ROOT = Path(__file__).resolve().parents[1]
THRESHOLDS = ROOT / "tests" / "thresholds.toml"
METRICS_DIR = ROOT / "reports" / "metrics"
SUMMARY = ROOT / "reports" / "check-summary.txt"
sys.path.insert(0, str(ROOT / "tools"))
import instruments  # noqa: E402
# The instrument ABI every engine module exports (crates/kit/src/instrument_wasm.rs, ABI 11).
INST_EXPORTS = [
    "inst_abi_version", "inst_init", "inst_settle", "inst_param_count", "inst_patch_count",
    "inst_param_id_ptr", "inst_param_id_len", "inst_set", "inst_get", "inst_patch_in_ptr",
    "inst_load_patch", "inst_note_on", "inst_note_off", "inst_midi_message", "inst_data_count",
    "inst_data_len", "inst_data_ptr", "inst_set_data", "inst_get_data", "inst_jack_out",
    "inst_set_jack_external", "inst_clear_jack_external", "inst_setting_count",
    "inst_settings_in_ptr", "inst_apply_settings", "inst_setting", "inst_out_ptr", "inst_process",
    "inst_audio_in_channels", "inst_audio_out_channels", "inst_audio_in_ptr", "inst_transport",
    "inst_sample_count", "inst_sample_room", "inst_sample_loaded", "inst_sample_frames",
    "inst_sample_rate", "inst_sample_ptr",
]


@dataclass
class Step:
    name: str
    cmd: list[str] | None = None  # external command, or
    func: object = None  # a callable returning (ok, detail)
    cwd: Path | None = None


@dataclass
class Result:
    name: str
    ok: bool
    seconds: float
    detail: str = ""
    output: str = field(default="", repr=False)


def resolve_exe(name: str) -> str | None:
    """Find an executable. On Windows, prefer files Windows can launch (.exe/.cmd/...)
    over extensionless shell scripts such as the `npm` script next to `npm.cmd`."""
    if Path(name).is_file():
        return name
    if os.name == "nt" and not Path(name).suffix:
        for ext in (".exe", ".cmd", ".bat", ".com"):
            found = shutil.which(name + ext)
            if found:
                return found
        return None
    return shutil.which(name)


def run_steps(steps: list[Step], cwd: Path, echo: bool = True) -> list[Result]:
    results = []
    for step in steps:
        if echo:
            print(f"== {step.name}", flush=True)
        t0 = time.perf_counter()
        if step.func is not None:
            try:
                ok, detail = step.func()
            except Exception as e:  # report, don't crash the whole check
                ok, detail = False, f"{type(e).__name__}: {e}"
            output = detail
        else:
            exe = resolve_exe(step.cmd[0])
            if exe is None:
                ok, detail, output = False, f"{step.cmd[0]}: not found", ""
            else:
                proc = subprocess.run(
                    [exe, *step.cmd[1:]],
                    cwd=step.cwd or cwd,
                    stdout=subprocess.PIPE,
                    stderr=subprocess.STDOUT,
                    text=True,
                    encoding="utf-8",
                    errors="replace",
                )
                ok = proc.returncode == 0
                output = proc.stdout
                detail = "" if ok else f"exit {proc.returncode}"
        dt = time.perf_counter() - t0
        if echo:
            if not ok and output:
                print(output.rstrip()[-4000:])
            print(f"   {'PASS' if ok else 'FAIL'} {step.name} ({dt:.1f}s) {detail}".rstrip(), flush=True)
        results.append(Result(step.name, ok, dt, detail, output))
    return results


def exit_code(results: list[Result]) -> int:
    return 0 if all(r.ok for r in results) else 1


# ---------------------------------------------------------------- thresholds


def flatten_thresholds(doc: dict, prefix: str = "") -> dict[str, dict]:
    """Turn nested TOML tables into {"a.b.c": {"min"/"max": ...}}."""
    flat: dict[str, dict] = {}
    for key, val in doc.items():
        path = f"{prefix}.{key}" if prefix else key
        if not isinstance(val, dict):
            raise ValueError(f"{path}: expected a table, got {type(val).__name__}")
        bounds = {k: val[k] for k in ("min", "max") if k in val}
        nested = {k: v for k, v in val.items() if isinstance(v, dict)}
        if bounds:
            for k, v in bounds.items():
                if not isinstance(v, (int, float)) or isinstance(v, bool):
                    raise ValueError(f"{path}.{k}: must be a number")
            flat[path] = {k: v for k, v in val.items() if not isinstance(v, dict)}
        elif nested:
            flat.update(flatten_thresholds(nested, path))
        else:
            raise ValueError(f"{path}: threshold needs 'min' and/or 'max'")
    return flat


def load_thresholds(path: Path = THRESHOLDS) -> dict[str, dict] | None:
    if not path.exists():
        return None
    with path.open("rb") as f:
        return flatten_thresholds(tomllib.load(f))


def load_metrics(directory: Path = METRICS_DIR) -> dict[str, float]:
    metrics: dict[str, float] = {}
    if not directory.is_dir():
        return metrics
    for p in sorted(directory.glob("*.json")):
        data = json.loads(p.read_text(encoding="utf-8"))
        for k, v in data.items():
            if k in metrics:
                raise ValueError(f"metric {k} appears in more than one file (second: {p.name})")
            metrics[k] = v
    return metrics


def compare_metrics(thresholds: dict[str, dict], metrics: dict[str, float]) -> tuple[list[str], list[str]]:
    failures = []
    for key, value in sorted(metrics.items()):
        t = thresholds.get(key)
        if t is None:
            failures.append(f"{key}: no threshold defined for this metric")
            continue
        if not isinstance(value, (int, float)) or isinstance(value, bool) or not math.isfinite(value):
            failures.append(f"{key}: value {value!r} is not a finite number")
            continue
        if "max" in t and value > t["max"]:
            failures.append(f"{key}: {value} > max {t['max']}")
        if "min" in t and value < t["min"]:
            failures.append(f"{key}: {value} < min {t['min']}")
    unmeasured = sorted(k for k in thresholds if k not in metrics)
    return failures, unmeasured


def threshold_step() -> tuple[bool, str]:
    thresholds = load_thresholds()
    metrics = load_metrics()
    if thresholds is None:
        if metrics:
            return False, f"{len(metrics)} metrics but tests/thresholds.toml is missing"
        return True, "tests/thresholds.toml not present yet (P0.7); no metrics"
    failures, unmeasured = compare_metrics(thresholds, metrics)
    if failures:
        return False, "; ".join(failures)
    return True, f"{len(thresholds)} thresholds, {len(metrics)} metrics checked, {len(unmeasured)} not yet measured"


# ---------------------------------------------------------------- steps


def venv_python() -> str:
    for rel in ("Scripts/python.exe", "bin/python"):
        p = ROOT / ".venv" / rel
        if p.is_file():
            return str(p)
    return "venv-python (run: py -3 -m venv .venv; .venv/Scripts/python -m pip install -r requirements.txt)"


# Run after the parallel files, one process, in this order: readers of other tests'
# report files, then the tests that measure speed (alone, so the machine is quiet).
LATE = ["test_p4_report.py", "test_p5_oversampling.py", "test_p9_cpu.py", "test_p10_bench_patch.py",
        "test_k2_wasm_rtf.py", "test_s2_wasm_rtf.py", "test_c2_wasm_rtf.py",
        "test_w2_wasm_rtf.py", "test_cu1_wasm_rtf.py"]
PYTEST_TIMES = ROOT / "target" / "check-pytest-times.json"


def pytest_groups(paths: list[str]) -> tuple[dict[str, list[str]], list[str]]:
    """One group per test file, plus the LATE files in LATE order."""
    groups: dict[str, list[str]] = {}
    late: dict[str, str] = {}
    for d in paths:
        for f in sorted((ROOT / d).glob("test_*.py")):
            rel = f.relative_to(ROOT).as_posix()
            if f.name in LATE:
                late[f.name] = rel
            else:
                groups[rel] = [rel]
    return groups, [late[n] for n in LATE if n in late]


def pytest_step(py: str, paths: list[str], shards: int | None = None) -> tuple[bool, str]:
    """Run the groups in parallel processes (longest first, by the last run's times),
    then the timing tests alone. Each process gets -p no:cacheprovider."""
    groups, timed = pytest_groups(paths)
    try:
        times = json.loads(PYTEST_TIMES.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        times = {}
    shards = shards or max(2, min(8, (os.cpu_count() or 4) // 2))
    order = sorted(groups, key=lambda k: -times.get(k, 10.0))
    base = [py, "-m", "pytest", "-q", "-p", "no:cacheprovider"]
    env = {**os.environ, "PYTHONIOENCODING": "utf-8"}
    pending, running, out, new_times, failed = list(order), {}, [], {}, []
    while pending or running:
        while pending and len(running) < shards:
            k = pending.pop(0)
            log = tempfile.TemporaryFile()  # a file, not a pipe: no buffer to fill
            proc = subprocess.Popen([*base, *groups[k]], cwd=ROOT, stdout=log,
                                    stderr=subprocess.STDOUT, env=env)
            running[k] = (proc, time.perf_counter(), log)
        for k, (proc, t0, log) in list(running.items()):
            if proc.poll() is None:
                continue
            log.seek(0)
            text = log.read().decode("utf-8", errors="replace")
            log.close()
            new_times[k] = round(time.perf_counter() - t0, 1)
            if proc.returncode not in (0, 5):  # 5: nothing collected
                failed.append(k)
                out.append(f"--- {k}\n{text.rstrip()[-3000:]}")
            del running[k]
        time.sleep(0.05)
    if timed:
        proc = subprocess.run([*base, *timed], cwd=ROOT, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, text=True, encoding="utf-8",
                              errors="replace", env=env)
        if proc.returncode != 0:
            failed.append("timed")
            out.append(f"--- timed\n{proc.stdout.rstrip()[-3000:]}")
    PYTEST_TIMES.parent.mkdir(parents=True, exist_ok=True)
    PYTEST_TIMES.write_text(json.dumps({**times, **new_times}, indent=1), encoding="utf-8")
    detail = f"{len(groups)} groups in {shards} shards + {len(timed)} timed files"
    if failed:
        print("\n".join(out))
        return False, f"failed: {', '.join(failed)}; {detail}"
    return True, detail


def all_steps() -> list[Step]:
    py = venv_python()
    pytest_paths = ["tools/tests"] + (["tests/python"] if (ROOT / "tests" / "python").is_dir() else [])
    steps = [
        Step("fmt", ["cargo", "fmt", "--all", "--check"]),
        Step("clippy", ["cargo", "clippy", "--workspace", "--all-targets", "--", "-D", "warnings"]),
        Step("cargo-test", ["cargo", "test", "--workspace"]),
        # Builds the module and copies it to web/public/wasm/ for the web tests (P10.2).
        Step("wasm-build", [sys.executable, "tools/build_wasm.py"]),
        # One size/feature report per instrument module (Fivefold's keeps its old name).
        *(
            Step(
                "wasm-report" if inst.id == "fivefold" else f"wasm-report-{inst.id}",
                [
                    py,
                    "tools/wasm_report.py",
                    str(inst.wasm_artifact.relative_to(ROOT)),
                    "--report",
                    "reports/wasm-size.json" if inst.id == "fivefold" else f"reports/wasm-size-{inst.id}.json",
                    "--no-imports",
                    *(x for name in INST_EXPORTS for x in ("--require-export", name)),
                    "--require-export",
                    "memory",
                ],
            )
            for inst in instruments.ENGINES.values()
        ),
        # Each pedal's module (DK3.1): all share pedals-wasm's artifact, so the report reads
        # the copy build_wasm made of each.
        *(
            Step(
                f"wasm-report-pedal-{p.id}",
                [
                    py,
                    "tools/wasm_report.py",
                    str(p.wasm_out.relative_to(ROOT)),
                    "--report",
                    f"reports/wasm-size-pedal-{p.id}.json",
                    "--no-imports",
                    *(x for name in INST_EXPORTS for x in ("--require-export", name)),
                    "--require-export",
                    "memory",
                ],
            )
            for p in instruments.PEDALS.values()
        ),
        # Preset renders for the listening page (P14.1), into web/public/audition/presets/.
        Step("audition-build", [py, "tools/build_audition.py"]),
        # REPORT.md and its plots from the records (P14.3); commit what it changes.
        Step("report", [py, "tools/make_report.py"]),
        Step("pytest", func=lambda: pytest_step(py, pytest_paths)),
        Step("thresholds", func=threshold_step),
    ]
    if (ROOT / "web" / "package.json").is_file():
        steps.append(Step("web-test", ["npm", "--prefix", "web", "run", "test"]))
        # After web-test, in its own invocation: a throughput measurement (D-055).
        steps.append(Step("web-cpu", ["npm", "--prefix", "web", "run", "test:cpu"]))
    return steps


def tree_hash() -> str:
    """The git tree of the working files as checked (tracked and untracked, not ignored),
    through a throwaway index: when the run's files are committed as they are, it equals
    that commit's `git rev-parse HEAD^{tree}`, so a verifier can reuse a run made before
    the commit (W3.10). The files the check itself writes (REPORT.md, reports/) count as
    HEAD has them: they are not committed with the run's work (DK13.7)."""
    with tempfile.TemporaryDirectory() as d:
        env = {**os.environ, "GIT_INDEX_FILE": str(Path(d) / "index")}
        own = ["REPORT.md", "reports"]
        for args in (["read-tree", "HEAD"], ["add", "-A"], ["rm", "-r", "-q", "--cached", "--ignore-unmatch", "--", *own], ["reset", "-q", "HEAD", "--", *own]):
            if subprocess.run(["git", *args], cwd=ROOT, env=env, capture_output=True).returncode:
                return "?"
        r = subprocess.run(["git", "write-tree"], cwd=ROOT, env=env, capture_output=True, text=True)
        return r.stdout.strip()[:12] if r.returncode == 0 else "?"


def write_summary(results: list[Result]) -> None:
    def git(*a: str) -> str:
        r = subprocess.run(["git", *a], cwd=ROOT, capture_output=True, text=True)
        return r.stdout.strip() if r.returncode == 0 else "?"
    # The commit and whether the tree was clean, so a verifier can reuse this run. Files
    # the check itself writes (REPORT.md, reports/) do not make the run dirty: a run on a
    # clean commit says "clean (reports regenerated)" when it changed them.
    changed = [ln.split(maxsplit=1)[1].strip('"') for ln in git("status", "--porcelain").splitlines() if ln.strip()]
    own = [p for p in changed if p == "REPORT.md" or p.startswith("reports/")]
    tree = "dirty" if len(own) < len(changed) else "clean (reports regenerated)" if own else "clean"
    lines = [f"check.py {time.strftime('%Y-%m-%d %H:%M:%S')}  exit {exit_code(results)}  "
             f"commit {git('rev-parse', '--short', 'HEAD')} {tree}  tree {tree_hash()}"]
    for r in results:
        lines.append(f"{'PASS' if r.ok else 'FAIL'}  {r.name:<11} {r.seconds:6.1f}s  {r.detail}".rstrip())
    SUMMARY.parent.mkdir(parents=True, exist_ok=True)
    SUMMARY.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print("\n" + "\n".join(lines))


def main(argv: list[str] | None = None) -> int:
    # A failing step's output may hold characters the console code page cannot print
    # (cp1252 when redirected); replace them rather than crash before the summary.
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(errors="replace")
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--only", nargs="+", metavar="NAME", help="run only these steps")
    ap.add_argument("--list", action="store_true", help="list steps and exit")
    args = ap.parse_args(argv)

    steps = all_steps()
    if args.list:
        print("\n".join(s.name for s in steps))
        return 0
    if args.only:
        unknown = set(args.only) - {s.name for s in steps}
        if unknown:
            ap.error(f"unknown step(s): {', '.join(sorted(unknown))}")
        steps = [s for s in steps if s.name in args.only]

    os.environ.setdefault("CARGO_TERM_COLOR", "never")
    results = run_steps(steps, cwd=ROOT)
    write_summary(results)
    return exit_code(results)


if __name__ == "__main__":
    sys.exit(main())
