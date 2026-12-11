"""P10.1/P10.2: build the engine's WASM module and copy it to web/public/wasm/fivefold.wasm,
where the web app and its tests load it. The copy is a build product (gitignored); the
GitHub Pages workflow runs this script too.

Usage: py -3 tools/build_wasm.py
"""

from __future__ import annotations

import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MODULE = ROOT / "target" / "wasm32-unknown-unknown" / "wasm-release" / "wasm.wasm"
DEST = ROOT / "web" / "public" / "wasm" / "fivefold.wasm"


def main() -> int:
    subprocess.run(["cargo", "build", "-p", "wasm", "--target", "wasm32-unknown-unknown",
                    "--profile", "wasm-release"], cwd=ROOT, check=True)
    DEST.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(MODULE, DEST)
    print(f"{MODULE.name} ({MODULE.stat().st_size} bytes) -> {DEST.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
