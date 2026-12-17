"""P0.3: tests for the logic inside tools/check.py (not the full run, which would recurse)."""

import json
import os
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import check  # noqa: E402

PY = sys.executable


def test_run_steps_all_pass():
    steps = [check.Step("ok", [PY, "-c", "pass"])]
    results = check.run_steps(steps, cwd=Path.cwd(), echo=False)
    assert [r.ok for r in results] == [True]
    assert check.exit_code(results) == 0


def test_run_steps_failure_gives_nonzero_and_keeps_going():
    steps = [
        check.Step("bad", [PY, "-c", "raise SystemExit(3)"]),
        check.Step("good", [PY, "-c", "pass"]),
    ]
    results = check.run_steps(steps, cwd=Path.cwd(), echo=False)
    assert [r.ok for r in results] == [False, True]
    assert check.exit_code(results) == 1


def test_missing_executable_is_a_failure_not_a_crash():
    steps = [check.Step("missing", ["definitely-not-a-real-binary-xyz"])]
    results = check.run_steps(steps, cwd=Path.cwd(), echo=False)
    assert not results[0].ok
    assert "not found" in results[0].detail


def test_flatten_thresholds():
    doc = {
        "osc": {"alias": {"f0_le_1k_db": {"max": -90.0, "unit": "dB"}}},
        "parity": {"max_abs_diff": {"max": 1e-5}},
    }
    flat = check.flatten_thresholds(doc)
    assert flat == {
        "osc.alias.f0_le_1k_db": {"max": -90.0, "unit": "dB"},
        "parity.max_abs_diff": {"max": 1e-5},
    }


def test_threshold_entry_needs_min_or_max():
    with pytest.raises(ValueError):
        check.flatten_thresholds({"a": {"b": {"unit": "dB"}}})


def test_compare_metrics_pass_fail_and_unknown():
    thresholds = {
        "a.low": {"max": -90.0},
        "a.high": {"min": 40.0},
        "a.band": {"min": -1.0, "max": 1.0},
        "a.unmeasured": {"max": 0.0},
    }
    metrics = {"a.low": -95.0, "a.high": 30.0, "a.band": 0.2, "z.unknown": 1.0}
    failures, unmeasured = check.compare_metrics(thresholds, metrics)
    assert sorted(f.split(":")[0] for f in failures) == ["a.high", "z.unknown"]
    assert unmeasured == ["a.unmeasured"]


def test_compare_metrics_rejects_nan():
    failures, _ = check.compare_metrics({"a": {"max": 1.0}}, {"a": float("nan")})
    assert failures and failures[0].startswith("a:")


def test_load_metrics_merges_files(tmp_path):
    (tmp_path / "one.json").write_text(json.dumps({"a": 1.0}))
    (tmp_path / "two.json").write_text(json.dumps({"b": 2.0}))
    assert check.load_metrics(tmp_path) == {"a": 1.0, "b": 2.0}


def test_load_metrics_duplicate_key_is_error(tmp_path):
    (tmp_path / "one.json").write_text(json.dumps({"a": 1.0}))
    (tmp_path / "two.json").write_text(json.dumps({"a": 2.0}))
    with pytest.raises(ValueError):
        check.load_metrics(tmp_path)


def test_load_metrics_missing_dir_is_empty(tmp_path):
    assert check.load_metrics(tmp_path / "nope") == {}


@pytest.mark.skipif(os.name != "nt", reason="Windows executable resolution")
def test_resolve_exe_prefers_runnable_windows_file():
    # npm ships an extensionless shell script next to npm.cmd; only the latter runs.
    exe = check.resolve_exe("npm")
    assert exe is not None
    assert Path(exe).suffix.lower() in {".exe", ".cmd", ".bat", ".com"}


def test_resolve_exe_missing_returns_none():
    assert check.resolve_exe("definitely-not-a-real-binary-xyz") is None


def test_tree_hash_leaves_out_the_files_the_check_writes(tmp_path, monkeypatch):
    # DK13.7: a run made before a commit names that commit's tree, though the check itself
    # rewrote REPORT.md and reports/ (never committed with it); any other change shows.
    import subprocess

    def git(*a):
        return subprocess.run(["git", *a], cwd=tmp_path, capture_output=True, text=True, check=True).stdout.strip()

    git("init", "-q")
    git("config", "user.email", "t@example.invalid")
    git("config", "user.name", "t")
    (tmp_path / "REPORT.md").write_text("old\n")
    (tmp_path / "reports").mkdir()
    (tmp_path / "reports" / "x.json").write_text("{}\n")
    (tmp_path / "a.txt").write_text("a\n")
    git("add", "-A")
    git("commit", "-q", "-m", "c")
    monkeypatch.setattr(check, "ROOT", tmp_path)
    head = git("rev-parse", "HEAD^{tree}")[:12]
    (tmp_path / "REPORT.md").write_text("new\n")
    (tmp_path / "reports" / "x.json").write_text('{"n": 1}\n')
    (tmp_path / "reports" / "y.json").write_text("{}\n")
    assert check.tree_hash() == head
    (tmp_path / "a.txt").write_text("b\n")
    assert check.tree_hash() != head
