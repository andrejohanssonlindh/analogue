"""Versioned patch format (P9.2), read and written from spec/controls.json.

A patch file is JSON (`<instrument id>-patch`, one `PatchModel` per instrument):
  { "format": "fivefold-patch", "version": 1, "name": "Init",
    "params": { "<id>": value, ... } }
An instrument with a patch bay (controls.json `jacks`) writes version 2, which adds
  "cables": { "<input jack id>": "<output jack id>", ... }
one entry per patched input, in jack order (D-070); the output "none" is a dummy plug, a
plug with no cable that breaks the input's normal and reads 0 V (S4.3). Version 1 files of such an instrument
load with no cables; Fivefold has no jacks and stays at version 1.
An instrument with data blocks (controls.json `data`: sequencer memory, engine state;
J5) writes version 3, which adds
  "data": { "<block id>": [number, ...], ... }
each block exactly its declared `length` long, every value finite and inside the block's
min..max, rounded to 4 decimals. Version 1 and 2 files load with every block at its default
(reported in `missing` as "data:<id>"); so does a version 3 file that leaves a block out.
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
VERSION = 1
VERSION_CABLES = 2
VERSION_DATA = 3
DECIMALS = 4


# A dummy plug's "output" in a patch's cables (S4.3).
DUMMY_PLUG = "none"

class PatchError(ValueError):
    pass


@dataclass
class Patch:
    name: str
    params: dict
    missing: list = field(default_factory=list)
    cables: dict = field(default_factory=dict)
    data: dict = field(default_factory=dict)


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


class PatchModel:
    """The patch format of one instrument: `<id>-patch`, its programmable controls."""

    def __init__(self, instrument_id: str, controls: list[dict], jacks: list[dict] | None = None,
                 data: list[dict] | None = None):
        self.format = f"{instrument_id}-patch"
        jacks = jacks or []
        # Jacks that take no cable (`"cable": false`, J8) are not part of patches.
        self.jacks_in = [j["id"] for j in jacks if j["direction"] == "in" and j.get("cable", True)]
        self.jacks_out = [j["id"] for j in jacks if j["direction"] == "out" and j.get("cable", True)]
        # Memory blocks (S5.2) are the instrument's own memory, not part of patches.
        self.blocks = [b for b in (data or []) if not b.get("memory")]
        self.version = VERSION_DATA if self.blocks else VERSION_CABLES if self.jacks_in else VERSION
        self.controls = controls
        self.patch_controls = [c for c in controls if c["scope"] == "patch"]
        self.by_id = {c["id"]: c for c in self.patch_controls}

    @classmethod
    def load(cls, instrument_id: str, controls_json: Path) -> "PatchModel":
        data = json.loads(Path(controls_json).read_text(encoding="utf-8"))
        return cls(instrument_id, data["controls"], data.get("jacks"), data.get("data"))

    def default_data(self) -> dict:
        return {b["id"]: [round(float(b["default"]), DECIMALS) + 0.0] * b["length"] for b in self.blocks}

    def init_patch(self) -> Patch:
        return Patch("Init", {c["id"]: default(c) for c in self.patch_controls}, data=self.default_data())

    def from_dict(self, d: dict) -> Patch:
        if not isinstance(d, dict):
            raise PatchError("patch must be a JSON object")
        if d.get("format") != self.format:
            raise PatchError(f"format must be {self.format!r}, got {d.get('format')!r}")
        v = d.get("version")
        if not isinstance(v, int) or isinstance(v, bool) or not 1 <= v <= self.version:
            raise PatchError(f"unsupported version {v!r} (this build reads 1..{self.version})")
        keys = ({"format", "version", "name", "params"} | ({"cables"} if v >= VERSION_CABLES else set())
                | ({"data"} if v >= VERSION_DATA else set()))
        extra = set(d) - keys
        if extra:
            raise PatchError(f"unknown keys {sorted(extra)}")
        cables = self._cables(d.get("cables", {}))
        name = d.get("name", "")
        if not isinstance(name, str):
            raise PatchError("name must be a string")
        params = d.get("params", {})
        if not isinstance(params, dict):
            raise PatchError("params must be an object")
        unknown = sorted(set(params) - set(self.by_id))
        if unknown:
            raise PatchError(f"unknown control ids {unknown}")
        out, missing = {}, []
        for c in self.patch_controls:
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
        data, missing_data = self._data(d.get("data", {}))
        return Patch(name, out, missing + missing_data, cables, data)

    def _data(self, data) -> tuple[dict, list]:
        if not isinstance(data, dict):
            raise PatchError("data must be an object")
        known = {b["id"] for b in self.blocks}
        unknown = sorted(set(data) - known)
        if unknown:
            raise PatchError(f"unknown data blocks {unknown}")
        out, missing = self.default_data(), []
        for b in self.blocks:
            bid = b["id"]
            if bid not in data:
                missing.append(f"data:{bid}")
                continue
            xs = data[bid]
            if not isinstance(xs, list) or len(xs) != b["length"]:
                n = len(xs) if isinstance(xs, list) else "not a list"
                raise PatchError(f"data {bid}: length must be {b['length']}, got {n}")
            vals = []
            for k, x in enumerate(xs):
                if isinstance(x, bool) or not isinstance(x, (int, float)) or not math.isfinite(x):
                    raise PatchError(f"data {bid}[{k}]: value must be a number, got {x!r}")
                if not b["min"] <= x <= b["max"]:
                    raise PatchError(f"data {bid}[{k}]: {x} outside {b['min']}..{b['max']}")
                vals.append(round(float(x), DECIMALS) + 0.0)
            out[bid] = vals
        return out, missing

    def _cables(self, cables) -> dict:
        if not isinstance(cables, dict):
            raise PatchError("cables must be an object")
        for i, o in cables.items():
            if i not in self.jacks_in:
                raise PatchError(f"cables: unknown input jack {i!r}")
            if o != DUMMY_PLUG and o not in self.jacks_out:
                raise PatchError(f"cables: {i}: unknown output jack {o!r}")
        return {i: cables[i] for i in self.jacks_in if i in cables}

    def to_dict(self, p: Patch) -> dict:
        params = {}
        for c in self.patch_controls:
            x = p.params.get(c["id"], default(c))
            params[c["id"]] = bool(x) if is_switch(c) else snap(c, x)
        d = {"format": self.format, "version": self.version, "name": p.name, "params": params}
        if self.jacks_in:
            d["cables"] = self._cables(p.cables)
        if self.blocks:
            d["data"] = self._data(p.data)[0]
        return d

    def loads(self, text: str) -> Patch:
        return self.from_dict(json.loads(text))

    def dumps(self, p: Patch) -> str:
        """The patch as JSON, two-space indented; each data block on one line (a block
        can hold thousands of values)."""
        d = self.to_dict(p)
        blocks = d.get("data", {})
        d["data"] = {k: f"@@data:{k}@@" for k in blocks} if blocks else d.get("data")
        if d["data"] is None:
            del d["data"]
        s = json.dumps(d, indent=2, ensure_ascii=False)
        for k, xs in blocks.items():
            s = s.replace(f'"@@data:{k}@@"', json.dumps(xs, separators=(", ", ": ")))
        return s + "\n"

    def load_file(self, path: Path) -> Patch:
        return self.loads(Path(path).read_text(encoding="utf-8"))


# Fivefold's model, and the module-level API the tools and tests have always used.
FIVEFOLD = PatchModel.load("fivefold", ROOT / "spec" / "controls.json")
FORMAT = FIVEFOLD.format
CONTROLS = FIVEFOLD.controls
PATCH_CONTROLS = FIVEFOLD.patch_controls
BY_ID = FIVEFOLD.by_id
init_patch = FIVEFOLD.init_patch
from_dict = FIVEFOLD.from_dict
to_dict = FIVEFOLD.to_dict
loads = FIVEFOLD.loads
dumps = FIVEFOLD.dumps
load = FIVEFOLD.load_file
