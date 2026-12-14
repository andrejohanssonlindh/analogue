"""P10.1/P10.2, K0.2: build each instrument's WASM module and copy it to
web/public/wasm/<id>.wasm, where the web app and its tests load it. The copies are build
products (gitignored); the GitHub Pages workflow runs this script too.

Usage: py -3 tools/build_wasm.py [--instrument ID]   (default: every instrument in
tools/instruments.py, and the kit's test modules: KIT_TEST_MODULES)
"""

from __future__ import annotations

import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(Path(__file__).resolve().parent))
import instruments  # noqa: E402


# Engines that are not instruments, for the web tests (DK0.1): crate -> module name.
KIT_TEST_MODULES = {"probe-wasm": "probe.wasm"}
WASM_DIR = ROOT / "target" / "wasm32-unknown-unknown" / "wasm-release"


def build_crate(crate: str, artifact: Path, out: Path, features: list[str] | None = None) -> None:
    # A pedal is one feature of pedals-wasm (DK3.1): built alone, then copied.
    extra = ["--no-default-features", "--features", ",".join(features)] if features else []
    subprocess.run(["cargo", "build", "-p", crate, "--target", "wasm32-unknown-unknown",
                    "--profile", "wasm-release", *extra], cwd=ROOT, check=True)
    out.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(artifact, out)
    print(f"{artifact.name} ({artifact.stat().st_size} bytes) -> {out.relative_to(ROOT)}")


def build(inst: instruments.Instrument) -> None:
    pedal = inst.id in instruments.PEDALS
    build_crate(inst.wasm_crate, inst.wasm_artifact, inst.wasm_out, [inst.id] if pedal else None)


def main(argv: list[str]) -> int:
    if "--instrument" in argv:
        insts = [instruments.get(argv[argv.index("--instrument") + 1])]
    else:
        insts = [*instruments.ENGINES.values(), *instruments.PEDALS.values()]
    for inst in insts:
        build(inst)
    if "--instrument" not in argv:
        for crate, name in KIT_TEST_MODULES.items():
            build_crate(crate, WASM_DIR / (crate.replace("-", "_") + ".wasm"),
                        ROOT / "web" / "public" / "wasm" / name)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
