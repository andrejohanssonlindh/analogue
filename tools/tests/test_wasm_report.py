"""P0.6: tests for tools/wasm_report.py on hand-built WebAssembly modules."""

import json
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import wasm_report  # noqa: E402


def leb(n: int) -> bytes:
    out = bytearray()
    while True:
        b = n & 0x7F
        n >>= 7
        if n:
            out.append(b | 0x80)
        else:
            out.append(b)
            return bytes(out)


def name(s: str) -> bytes:
    return leb(len(s)) + s.encode()


def section(sid: int, payload: bytes) -> bytes:
    return bytes([sid]) + leb(len(payload)) + payload


def module(*sections: bytes) -> bytes:
    return b"\0asm" + (1).to_bytes(4, "little") + b"".join(sections)


def features_section(*feats: str) -> bytes:
    body = leb(len(feats)) + b"".join(b"+" + name(f) for f in feats)
    return section(0, name("target_features") + body)


def export_section(*names: str) -> bytes:
    body = leb(len(names)) + b"".join(name(n) + bytes([0]) + leb(i) for i, n in enumerate(names))
    return section(7, body)


def test_leb_multibyte_roundtrip():
    data = leb(624485)
    value, pos = wasm_report.read_leb(data, 0)
    assert (value, pos) == (624485, len(data))


def test_reads_features_and_exports():
    wasm = module(export_section("memory", "fivefold_abi_version"), features_section("simd128", "mutable-globals"))
    info = wasm_report.inspect(wasm)
    assert info["target_features"] == ["mutable-globals", "simd128"]
    assert info["exports"] == ["fivefold_abi_version", "memory"]
    assert info["bytes"] == len(wasm)


def test_rejects_non_wasm():
    with pytest.raises(ValueError):
        wasm_report.inspect(b"not wasm at all")


def test_truncated_section_is_an_error():
    wasm = module(export_section("x"))[:-1]
    with pytest.raises(ValueError):
        wasm_report.inspect(wasm)


def test_check_requires_simd_and_exports(tmp_path):
    good = tmp_path / "good.wasm"
    good.write_bytes(module(export_section("fivefold_abi_version"), features_section("simd128")))
    bad = tmp_path / "bad.wasm"
    bad.write_bytes(module(export_section("fivefold_abi_version")))

    report = tmp_path / "r.json"
    assert wasm_report.main([str(good), "--report", str(report), "--require-export", "fivefold_abi_version"]) == 0
    assert json.loads(report.read_text())["simd128"] is True
    assert wasm_report.main([str(bad), "--report", str(report), "--require-export", "fivefold_abi_version"]) == 1
    assert wasm_report.main([str(good), "--report", str(report), "--require-export", "missing_fn"]) == 1


def import_section(*pairs: tuple[str, str]) -> bytes:
    # Function imports with type index 0.
    body = leb(len(pairs)) + b"".join(name(m) + name(f) + bytes([0]) + leb(0) for m, f in pairs)
    return section(2, body)


def test_lists_imports_and_no_imports_flag(tmp_path):
    """P10.1: the audio module must not import anything from the host (no allocator,
    no logging, no I/O)."""
    wasm = module(import_section(("env", "malloc")), export_section("memory"),
                  features_section("simd128"))
    assert wasm_report.inspect(wasm)["imports"] == ["env.malloc"]
    path = tmp_path / "m.wasm"
    path.write_bytes(wasm)
    report = tmp_path / "r.json"
    assert wasm_report.main([str(path), "--report", str(report)]) == 0
    assert wasm_report.main([str(path), "--report", str(report), "--no-imports"]) == 1
    clean = module(export_section("memory"), features_section("simd128"))
    path.write_bytes(clean)
    assert wasm_report.main([str(path), "--report", str(report), "--no-imports"]) == 0
    assert json.loads(report.read_text())["imports"] == []
