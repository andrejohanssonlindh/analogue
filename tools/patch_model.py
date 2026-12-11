"""Versioned patch format (P9.2), read and written from spec/controls.json.

A patch file is JSON:
  { "format": "fivefold-patch", "version": 1, "name": "Init",
    "params": { "<id>": value, ... } }
`params` holds every programmable control (scope "patch") in controls.json order: knobs
as dial values snapped to their stored codes (D-007) and rounded to 4 decimals, switches as
true/false. Global and performance controls are not stored [S3 2-2].

Loading:
- `format` must match and `version` must be 1..VERSION (older versions are migrated; none
  exist yet).
- A missing id takes its default (reported in `missing`), an unknown id is an error, and a
  value outside the panel range is an error.
- Knob values snap to their stored code, so load(dump(p)) == p for any loaded patch.

The Rust side (crates/engine/src/params.rs, render CLI) is generated from the same file
and keeps the same rules.
"""

from __future__ import annotations

import json
import math
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FORMAT = "fivefold-patch"
VERSION = 1
DECIMALS = 4

CONTROLS = json.loads((ROOT / "spec" / "controls.json").read_text(encoding="utf-8"))["controls"]
PATCH_CONTROLS = [c for c in CONTROLS if c["scope"] == "patch"]
BY_ID = {c["id"]: c for c in PATCH_CONTROLS}


class PatchError(ValueError):
    pass


@dataclass
class Patch:
    name: str
    params: dict
    missing: list = field(default_factory=list)


def is_switch(c: dict) -> bool:
    return c["kind"] in ("switch", "pedal")


def default(c: dict):
    return bool(c.get("default_on")) if is_switch(c) else float(c["panel"]["default"])


def snap(c: dict, v: float) -> float:
    """Dial value snapped to the stored code, rounded for the file."""
    p = c["panel"]
    levels = (c.get("resolution") or {}).get("stored_levels")
    v = float(v)
    if levels:
        k = math.floor((v - p["min"]) / (p["max"] - p["min"]) * (levels - 1) + 0.5)
        v = p["min"] + k * (p["max"] - p["min"]) / (levels - 1)
    return round(v, DECIMALS) + 0.0


def init_patch() -> Patch:
    return Patch("Init", {c["id"]: default(c) for c in PATCH_CONTROLS})


def from_dict(d: dict) -> Patch:
    if not isinstance(d, dict):
        raise PatchError("patch must be a JSON object")
    if d.get("format") != FORMAT:
        raise PatchError(f"format must be {FORMAT!r}, got {d.get('format')!r}")
    v = d.get("version")
    if not isinstance(v, int) or isinstance(v, bool) or not 1 <= v <= VERSION:
        raise PatchError(f"unsupported version {v!r} (this build reads 1..{VERSION})")
    extra = set(d) - {"format", "version", "name", "params"}
    if extra:
        raise PatchError(f"unknown keys {sorted(extra)}")
    name = d.get("name", "")
    if not isinstance(name, str):
        raise PatchError("name must be a string")
    params = d.get("params", {})
    if not isinstance(params, dict):
        raise PatchError("params must be an object")
    unknown = sorted(set(params) - set(BY_ID))
    if unknown:
        raise PatchError(f"unknown control ids {unknown}")
    out, missing = {}, []
    for c in PATCH_CONTROLS:
        cid = c["id"]
        if cid not in params:
            out[cid] = default(c)
            missing.append(cid)
            continue
        x = params[cid]
        if is_switch(c):
            if not isinstance(x, bool):
                raise PatchError(f"{cid}: switch value must be true/false, got {x!r}")
            out[cid] = x
        else:
            if isinstance(x, bool) or not isinstance(x, (int, float)) or not math.isfinite(x):
                raise PatchError(f"{cid}: knob value must be a number, got {x!r}")
            if not c["panel"]["min"] <= x <= c["panel"]["max"]:
                raise PatchError(f"{cid}: {x} outside {c['panel']['min']}..{c['panel']['max']}")
            out[cid] = snap(c, x)
    return Patch(name, out, missing)


def to_dict(p: Patch) -> dict:
    params = {}
    for c in PATCH_CONTROLS:
        x = p.params.get(c["id"], default(c))
        params[c["id"]] = bool(x) if is_switch(c) else snap(c, x)
    return {"format": FORMAT, "version": VERSION, "name": p.name, "params": params}


def loads(text: str) -> Patch:
    return from_dict(json.loads(text))


def dumps(p: Patch) -> str:
    return json.dumps(to_dict(p), indent=2, ensure_ascii=False) + "\n"


def load(path: Path) -> Patch:
    return loads(Path(path).read_text(encoding="utf-8"))
