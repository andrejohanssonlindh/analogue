"""K0.1: gen_patch.py works per instrument. A three-control test instrument in a temporary
folder gets all three generated files; Fivefold's stay current."""

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import gen_patch  # noqa: E402
import instruments  # noqa: E402

SPEC = {
    "sections": [{"id": "main", "label": "Main"}],
    "controls": [
        {"id": "pitch", "label": "Pitch", "section": "main", "kind": "knob", "scope": "patch",
         "programmable": True, "panel": {"min": 0, "max": 10, "default": 5},
         "resolution": {"stored_levels": 121},
         "value": {"unit": "Hz", "curve": "exp", "at_min": 20, "at_max": 2000}},
        {"id": "hp_mode", "label": "HP", "section": "main", "kind": "switch", "scope": "patch",
         "programmable": True, "default_on": False},
        {"id": "run_stop", "label": "Run/Stop", "section": "main", "kind": "button", "scope": "action"},
    ],
}


def test_a_second_instrument_gets_all_three_files(tmp_path):
    (tmp_path / "spec" / "toy").mkdir(parents=True)
    (tmp_path / "spec" / "toy" / "controls.json").write_text(json.dumps(SPEC), encoding="utf-8")
    inst = instruments.layout("toy", "Toy", root=tmp_path)
    assert gen_patch.run([inst], check=True) == 1  # nothing written yet
    assert gen_patch.run([inst], check=False) == 0
    assert gen_patch.run([inst], check=True) == 0

    rust = inst.params_rs.read_text(encoding="utf-8")
    assert "pub use kit::params::{ControlInfo, Kind, quantise};" in rust
    assert "pub pitch: f32," in rust and "pub hp_mode: bool," in rust
    assert '"run_stop" => SetResult::RunStop,' in rust
    assert "PATCH_CONTROLS: [ControlInfo; 2]" in rust

    init = json.loads(inst.init_patch.read_text(encoding="utf-8"))
    assert init == {"format": "toy-patch", "version": 1, "name": "Init",
                    "params": {"pitch": 5.0, "hp_mode": False}}

    ts = inst.controls_ts.read_text(encoding="utf-8")
    assert 'import type { ControlDef, SectionDef } from "../../kit/instrument";' in ts
    assert '"id": "run_stop"' in ts


def test_fivefold_outputs_are_current():
    assert gen_patch.main(["gen_patch.py", "--instrument", "fivefold", "--check"]) == 0
