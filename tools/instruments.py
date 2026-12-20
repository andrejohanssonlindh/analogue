"""The instruments of this repo and where their files live (docs/kit/README.md).

Tools that work per instrument (gen_patch.py, build_wasm.py, fuzz.py, the render CLI's
--instrument) look instruments up here. A new instrument is one `layout(...)` line in
INSTRUMENTS; Fivefold predates the layout and keeps its original paths.
"""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


@dataclass(frozen=True)
class Instrument:
    id: str
    name: str
    controls: Path  # controls.json, the single source of truth for parameters
    params_rs: Path  # generated Rust control table
    init_patch: Path  # generated init patch (patch file format)
    controls_ts: Path  # generated web control table
    crate: str  # engine crate (implements kit::Instrument)
    wasm_crate: str  # cdylib crate with kit::export_wasm!
    wasm_out: Path  # where build_wasm.py copies the module for the web app
    # Factory bank, if any: a folder with index.json and the patch files it lists
    # (paths relative to the folder). render_presets.py renders it into `preset_renders`
    # (gitignored WAVs) and `preset_report`. build_audition.py copies the renders into
    # `audition` for the listening page.
    presets: Path | None = None
    preset_report: Path | None = None
    preset_renders: Path | None = None
    audition: Path | None = None
    # False while the engine crate is still being built (the control table and its
    # generated files exist; no WASM, renders or fuzzing yet). See ENGINES.
    engine: bool = True

    @property
    def patch_format(self) -> str:
        return f"{self.id}-patch"

    @property
    def wasm_artifact(self) -> Path:
        name = self.wasm_crate.replace("-", "_")
        return ROOT / "target" / "wasm32-unknown-unknown" / "wasm-release" / f"{name}.wasm"


def layout(id: str, name: str, root: Path = ROOT) -> Instrument:
    """Standard paths of an instrument added after the kit (PLAN K0.1)."""
    return Instrument(
        id=id,
        name=name,
        controls=root / "spec" / id / "controls.json",
        params_rs=root / "crates" / id / "src" / "params.rs",
        init_patch=root / "spec" / id / "init_patch.json",
        controls_ts=root / "web" / "src" / "instruments" / id / "controls.generated.ts",
        crate=id,
        wasm_crate=f"{id}-wasm",
        wasm_out=root / "web" / "public" / "wasm" / f"{id}.wasm",
        presets=root / "presets" / id,
        preset_report=root / "reports" / f"presets-{id}.json",
        preset_renders=root / "reports" / f"presets-{id}",
        audition=root / "web" / "public" / "audition" / id,
    )


FIVEFOLD = Instrument(
    id="fivefold",
    name="Fivefold",
    controls=ROOT / "spec" / "controls.json",
    params_rs=ROOT / "crates" / "engine" / "src" / "params.rs",
    init_patch=ROOT / "spec" / "init_patch.json",
    controls_ts=ROOT / "web" / "src" / "instruments" / "fivefold" / "controls.generated.ts",
    crate="engine",
    wasm_crate="wasm",
    wasm_out=ROOT / "web" / "public" / "wasm" / "fivefold.wasm",
    presets=ROOT / "presets",
    preset_report=ROOT / "reports" / "presets.json",
    preset_renders=ROOT / "reports" / "presets",
    audition=ROOT / "web" / "public" / "audition" / "presets",
)

INSTRUMENTS: dict[str, Instrument] = {
    i.id: i
    for i in (FIVEFOLD, layout("kettle", "Kettle"), layout("skillet", "Skillet"),
              layout("colander", "Colander"), layout("whisk", "Whisk"),
              layout("curdle", "Curdle"))
}
# The instruments that have an engine: WASM builds, renders, fuzzing, parity.
ENGINES: dict[str, Instrument] = {k: v for k, v in INSTRUMENTS.items() if v.engine}


def pedal(id: str, name: str, root: Path = ROOT) -> Instrument:
    """A desk pedal (DK3.1, docs/desk/PLAN.md): spec/pedals/<id>/controls.json, its module
    in crates/pedals, one WASM per pedal from pedals-wasm built with the feature `id`.
    Pedals have no factory bank, renders or fuzzing: their tests live in crates/pedals."""
    return Instrument(
        id=id,
        name=name,
        controls=root / "spec" / "pedals" / id / "controls.json",
        params_rs=root / "crates" / "pedals" / "src" / id / "params.rs",
        init_patch=root / "spec" / "pedals" / id / "init_patch.json",
        controls_ts=root / "web" / "src" / "pedals" / id / "controls.generated.ts",
        crate="pedals",
        wasm_crate="pedals-wasm",
        wasm_out=root / "web" / "public" / "wasm" / f"pedal-{id}.wasm",
    )


# The desk's pedals (DK3-DK5). "thru" is the test pedal (DK3.1); SIEVE and BITCRUSH DK3.2.
PEDALS: dict[str, Instrument] = {p.id: p for p in (pedal("thru", "Thru"), pedal("sieve", "Sieve"), pedal("bitcrush", "Bitcrush"), pedal("chorus", "Chorus"), pedal("reverb", "Reverb"), pedal("delay", "Delay"), pedal("fray", "Fray"), pedal("tape", "Tape"), pedal("reel", "Reel"), pedal("tangle", "Tangle"), pedal("spool", "Spool"), pedal("crumb", "Crumb"))}


@dataclass(frozen=True)
class Preview:
    """A panel-only instrument (no engine yet, D-075): its controls.json in the preview
    form and the generated web control table, shown on the desk. It joins INSTRUMENTS
    when its engine is built."""

    id: str
    name: str
    controls: Path
    controls_ts: Path


def preview(id: str, name: str, root: Path = ROOT) -> Preview:
    return Preview(id, name, root / "spec" / id / "controls.json",
                   root / "web" / "src" / "instruments" / id / "controls.generated.ts")


# W1.3: Whisk joined INSTRUMENTS (engine=False); none is panel-only now.
PREVIEWS: dict[str, Preview] = {p.id: p for p in ()}


def get(id: str) -> Instrument:
    try:
        return INSTRUMENTS[id]
    except KeyError:
        if id in PEDALS:
            return PEDALS[id]
        raise SystemExit(f"unknown instrument {id!r} (known: {', '.join(INSTRUMENTS)})") from None
