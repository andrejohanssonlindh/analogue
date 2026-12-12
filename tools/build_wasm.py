"""P10.1/P10.2, K0.2: build each instrument's WASM module and copy it to
web/public/wasm/<id>.wasm, where the web app and its tests load it. The copies are build
products (gitignored); the GitHub Pages workflow runs this script too.

Usage: py -3 tools/build_wasm.py [--instrument ID]   (default: every instrument in
tools/instruments.py)
"""

from __future__ import annotations

import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(Path(__file__).resolve().parent))
import instruments  # noqa: E402


def build(inst: instruments.Instrument) -> None:
    subprocess.run(["cargo", "build", "-p", inst.wasm_crate, "--target", "wasm32-unknown-unknown",
                    "--profile", "wasm-release"], cwd=ROOT, check=True)
    module = inst.wasm_artifact
    inst.wasm_out.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(module, inst.wasm_out)
    print(f"{module.name} ({module.stat().st_size} bytes) -> {inst.wasm_out.relative_to(ROOT)}")


def main(argv: list[str]) -> int:
    if "--instrument" in argv:
        insts = [instruments.get(argv[argv.index("--instrument") + 1])]
    else:
        insts = list(instruments.INSTRUMENTS.values())
    for inst in insts:
        build(inst)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
