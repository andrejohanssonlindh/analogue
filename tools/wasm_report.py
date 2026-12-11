"""Inspect a built .wasm module: size, exports, target features (SIMD). Writes a JSON report.

Usage: python tools/wasm_report.py <module.wasm> [--report reports/wasm-size.json]
                                    [--require-export NAME ...] [--no-imports]
Exit 1 if the module is not valid, lacks simd128 in its target_features section,
lacks a required export, or (with --no-imports) imports anything from the host.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

MAGIC = b"\0asm"


def read_leb(data: bytes, pos: int) -> tuple[int, int]:
    """Unsigned LEB128 at data[pos]; returns (value, next position)."""
    value = shift = 0
    while True:
        if pos >= len(data):
            raise ValueError("truncated LEB128")
        b = data[pos]
        pos += 1
        value |= (b & 0x7F) << shift
        if not b & 0x80:
            return value, pos
        shift += 7
        if shift > 35:
            raise ValueError("LEB128 too long")


def read_name(data: bytes, pos: int) -> tuple[str, int]:
    n, pos = read_leb(data, pos)
    if pos + n > len(data):
        raise ValueError("truncated name")
    return data[pos : pos + n].decode("utf-8"), pos + n


def inspect(wasm: bytes) -> dict:
    if len(wasm) < 8 or wasm[:4] != MAGIC:
        raise ValueError("not a WebAssembly module")
    if int.from_bytes(wasm[4:8], "little") != 1:
        raise ValueError("unsupported WebAssembly version")
    pos = 8
    exports: list[str] = []
    imports: list[str] = []
    features: list[str] = []
    section_sizes: dict[str, int] = {}
    while pos < len(wasm):
        sid = wasm[pos]
        size, body = read_leb(wasm, pos + 1)
        end = body + size
        if end > len(wasm):
            raise ValueError(f"section {sid} runs past end of module")
        if sid == 0:
            cname, p = read_name(wasm, body)
            section_sizes[f"custom:{cname}"] = size
            if cname == "target_features":
                count, p = read_leb(wasm, p)
                for _ in range(count):
                    prefix = chr(wasm[p])
                    feat, p = read_name(wasm, p + 1)
                    if prefix in "+=":
                        features.append(feat)
        else:
            section_sizes[str(sid)] = size
            if sid == 2:
                count, p = read_leb(wasm, body)
                for _ in range(count):
                    mod, p = read_name(wasm, p)
                    field, p = read_name(wasm, p)
                    kind = wasm[p]
                    p += 1
                    if kind == 0:  # function: type index
                        _t, p = read_leb(wasm, p)
                    elif kind == 1:  # table: reftype + limits
                        p += 1
                        flags, p = read_leb(wasm, p)
                        _mn, p = read_leb(wasm, p)
                        if flags & 1:
                            _mx, p = read_leb(wasm, p)
                    elif kind == 2:  # memory: limits
                        flags, p = read_leb(wasm, p)
                        _mn, p = read_leb(wasm, p)
                        if flags & 1:
                            _mx, p = read_leb(wasm, p)
                    elif kind == 3:  # global: valtype + mutability
                        p += 2
                    else:
                        raise ValueError(f"unknown import kind {kind}")
                    imports.append(f"{mod}.{field}")
            if sid == 7:
                count, p = read_leb(wasm, body)
                for _ in range(count):
                    ename, p = read_name(wasm, p)
                    _kind = wasm[p]
                    _index, p = read_leb(wasm, p + 1)
                    exports.append(ename)
        pos = end
    return {
        "bytes": len(wasm),
        "exports": sorted(exports),
        "imports": sorted(imports),
        "target_features": sorted(features),
        "sections": section_sizes,
    }


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("module", type=Path)
    ap.add_argument("--report", type=Path, default=Path("reports/wasm-size.json"))
    ap.add_argument("--require-export", action="append", default=[], metavar="NAME")
    ap.add_argument("--no-imports", action="store_true",
                    help="fail if the module imports anything from the host (P10.1)")
    args = ap.parse_args(argv)

    try:
        info = inspect(args.module.read_bytes())
    except (OSError, ValueError) as e:
        print(f"wasm_report: {args.module}: {e}", file=sys.stderr)
        return 1
    info["module"] = args.module.name
    info["simd128"] = "simd128" in info["target_features"]

    problems = []
    if not info["simd128"]:
        problems.append("simd128 not in target_features (build without +simd128?)")
    problems += [f"missing export {n}" for n in args.require_export if n not in info["exports"]]
    if args.no_imports and info["imports"]:
        problems.append(f"imports from the host: {info['imports']}")

    args.report.parent.mkdir(parents=True, exist_ok=True)
    args.report.write_text(json.dumps(info, indent=2, sort_keys=True) + "\n", encoding="utf-8", newline="\n")
    print(f"{args.module.name}: {info['bytes']} bytes, simd128={info['simd128']}, exports={info['exports']}")
    for p in problems:
        print(f"wasm_report: {p}", file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
