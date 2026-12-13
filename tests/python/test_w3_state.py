"""W3.8: Whisk programs carry the sequencer state (patch format v3 data blocks, D-134):
the render CLI loads a program's `sequencer` and `buffer` blocks, plays them, and writes
them back unchanged (--dump-patch)."""

import json
import subprocess
import sys
from pathlib import Path

import numpy as np
import pytest
import soundfile as sf

ROOT = Path(__file__).resolve().parents[2]
INIT = json.loads((ROOT / "spec" / "whisk" / "init_patch.json").read_text(encoding="utf-8"))


def program() -> dict:
    """A pattern on both rows, lengths 6 and 5, SEQ2's write head ahead, chained off, mode
    Minor 7th, two rotations of SEQ1; a buffer holding another pattern."""
    seq = [0.0] * 41
    for i in (0, 2, 3, 5):
        seq[i] = 1.0
    for i in (9, 12):
        seq[i] = 1.0
    seq[16:32] = [round(-4.5 + 0.6 * i, 3) for i in range(16)]
    seq[32], seq[33] = 2.0, 3.0  # 8 - LENGTH
    seq[35] = 1.0                # SEQ2 write offset
    seq[37] = 10.0               # mode 13 (Minor 7th) - 3
    seq[38] = 2.0                # SEQ1 rotations
    buf = [0.0] * 39
    buf[0] = 1.0
    buf[1 + 7] = 1.0
    buf[1 + 16 + 7] = 2.5
    buf[38] = -2.0               # mode 1
    p = json.loads(json.dumps(INIT))
    p["name"] = "W3.8 program"
    p["params"].update({"tempo": 9.0, "seq1_cv_range": 10.0, "vco_seq1_amt": 10.0, "eg_trig_mix": 3.0,
                        "eg2_decay": 4.0})
    p["data"] = {"sequencer": seq, "buffer": buf}
    return p


@pytest.fixture(scope="module")
def render_bin():
    subprocess.run(["cargo", "build", "-q", "-p", "render", "--release"], cwd=ROOT, check=True)
    exe = ROOT / "target" / "release" / ("render.exe" if sys.platform == "win32" else "render")
    assert exe.is_file()
    return exe


def run(render_bin, tmp_path: Path, p: dict, seed: int, tag: str) -> tuple[np.ndarray, dict]:
    src, ev = tmp_path / f"{tag}.json", tmp_path / f"{tag}.events.json"
    wav, dump = tmp_path / f"{tag}.wav", tmp_path / f"{tag}.dump.json"
    src.write_text(json.dumps(p), encoding="utf-8")
    ev.write_text(json.dumps({"duration_s": 2.0, "events": [{"t": 0.0, "type": "set", "id": "run", "value": 1.0}]}),
                  encoding="utf-8")
    subprocess.run([str(render_bin), "--instrument", "whisk", "--patch", str(src), "--events", str(ev),
                    "--out", str(wav), "--seed", str(seed), "--settle-s", "0", "--dump-patch", str(dump)],
                   cwd=ROOT, check=True, capture_output=True)
    x, _ = sf.read(wav, dtype="float32")
    return x, json.loads(dump.read_text(encoding="utf-8"))


def test_a_program_round_trips_its_data_blocks(render_bin, tmp_path):
    p = program()
    _, dump = run(render_bin, tmp_path, p, 1, "a")
    assert dump["version"] == 3
    for k in ("sequencer", "buffer"):
        assert np.allclose(dump["data"][k], p["data"][k], atol=1e-6), k


def test_a_program_plays_its_pattern_reproducibly(render_bin, tmp_path):
    p = program()
    a, _ = run(render_bin, tmp_path, p, 5, "a")
    b, _ = run(render_bin, tmp_path, p, 5, "b")
    assert np.sqrt(np.mean(a ** 2)) > 0.01, "the pattern sounds"
    assert np.array_equal(a, b)
    # The init patch's empty pattern stays silent while running.
    q = json.loads(json.dumps(INIT))
    q["params"].update(p["params"])
    c, _ = run(render_bin, tmp_path, q, 5, "c")
    assert np.abs(c).max() < 1e-3
