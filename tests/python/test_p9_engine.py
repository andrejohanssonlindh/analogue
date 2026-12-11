"""P9.1: the engine's control table covers spec/controls.json exactly, and the Patch defaults
match controls.json's (the single source of truth until the generated patch model, P9.2)."""

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PARAMS = (ROOT / "crates" / "engine" / "src" / "params.rs").read_text(encoding="utf-8")
CONTROLS = json.loads((ROOT / "spec" / "controls.json").read_text(encoding="utf-8"))["controls"]


def test_every_control_id_is_settable():
    handled = set(re.findall(r'^\s*"([a-z0-9_]+)" =>', PARAMS, re.M))
    ids = {c["id"] for c in CONTROLS}
    assert handled == ids, {"missing": ids - handled, "extra": handled - ids}


def _defaults(block_name: str) -> dict:
    m = re.search(rf"impl Default for {block_name} \{{.*?Self \{{(.*?)\}}", PARAMS, re.S)
    assert m, block_name
    out = {}
    for k, v in re.findall(r"(\w+): ([\w.\-]+)", m.group(1)):
        out[k] = v == "true" if v in ("true", "false") else float(v)
    return out


def test_defaults_match_controls_json():
    d = _defaults("Patch") | _defaults("Live")
    for c in CONTROLS:
        if c["kind"] == "button":
            continue
        want = c["panel"]["default"] if "panel" in c and "default" in c["panel"] else c.get("default_on")
        if c["kind"] in ("switch", "pedal"):
            want = bool(c.get("default_on", False))
        assert c["id"] in d, c["id"]
        assert d[c["id"]] == want, (c["id"], d[c["id"]], want)
