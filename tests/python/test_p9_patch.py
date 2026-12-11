"""P9.2: patch model generated from controls.json; versioned JSON; init patch; round trip
in Python, in Rust (crates/render/src/patch.rs tests) and across the two (render CLI
--dump-patch)."""

import json
import random
import subprocess
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import gen_patch  # noqa: E402
import patch_model as pm  # noqa: E402


def random_patch(rng: random.Random) -> pm.Patch:
    params = {}
    for c in pm.PATCH_CONTROLS:
        if pm.is_switch(c):
            params[c["id"]] = rng.random() < 0.5
        else:
            params[c["id"]] = rng.uniform(c["panel"]["min"], c["panel"]["max"])
    return pm.Patch(f"r{rng.randrange(1000)}", params)


def test_generated_files_are_up_to_date():
    assert gen_patch.main(["gen_patch.py", "--check"]) == 0, "run: py -3 tools/gen_patch.py"


def test_init_patch_is_controls_json_defaults():
    p = pm.load(ROOT / "spec" / "init_patch.json")
    assert p.name == "Init" and p.missing == []
    for c in pm.PATCH_CONTROLS:
        assert p.params[c["id"]] == pm.default(c), c["id"]
    # Only programmable controls are stored [S3 2-2].
    stored = {c["id"] for c in pm.CONTROLS if c.get("programmable")}
    assert set(p.params) == stored


def test_round_trip_python():
    rng = random.Random(4)
    for _ in range(300):
        a = pm.loads(pm.dumps(random_patch(rng)))
        b = pm.loads(pm.dumps(a))
        assert (a.name, a.params) == (b.name, b.params)
        assert pm.dumps(a) == pm.dumps(b)


@pytest.mark.parametrize("mutate, msg", [
    (lambda d: d.update(format="x"), "format"),
    (lambda d: d.update(version=pm.VERSION + 1), "version"),
    (lambda d: d.update(version=True), "version"),
    (lambda d: d["params"].update(cutof=1), "unknown control"),
    (lambda d: d["params"].update(volume=5), "unknown control"),
    (lambda d: d["params"].update(filter_cutoff=10.5), "outside"),
    (lambda d: d["params"].update(unison=1), "true/false"),
    (lambda d: d["params"].update(glide="5"), "number"),
    (lambda d: d.update(extra=1), "unknown keys"),
])
def test_rejects_bad_files(mutate, msg):
    d = pm.to_dict(pm.init_patch())
    mutate(d)
    with pytest.raises(pm.PatchError, match=msg):
        pm.from_dict(d)


def test_missing_ids_take_defaults():
    d = pm.to_dict(pm.init_patch())
    del d["params"]["glide"]
    p = pm.from_dict(d)
    assert p.missing == ["glide"] and p.params["glide"] == 0.0


@pytest.fixture(scope="module")
def render_bin():
    subprocess.run(["cargo", "build", "-q", "-p", "render"], cwd=ROOT, check=True)
    exe = ROOT / "target" / "debug" / ("render.exe" if sys.platform == "win32" else "render")
    assert exe.is_file()
    return exe


def test_round_trip_through_rust(render_bin, tmp_path):
    rng = random.Random(11)
    events = tmp_path / "e.json"
    events.write_text(json.dumps({"duration_s": 0.001}), encoding="utf-8")
    for i in range(20):
        p = pm.loads(pm.dumps(random_patch(rng)))
        src, dump = tmp_path / f"p{i}.json", tmp_path / f"d{i}.json"
        src.write_text(pm.dumps(p), encoding="utf-8")
        subprocess.run([str(render_bin), "--patch", str(src), "--events", str(events),
                        "--out", str(tmp_path / "o.wav"), "--settle-s", "0",
                        "--dump-patch", str(dump)], check=True, capture_output=True)
        assert json.loads(dump.read_text(encoding="utf-8")) == pm.to_dict(p)
