# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0
"""Regenerate the mosaic conformance vectors.

Two corpora pin the two halves of the scheme. `vectors/mosaic` pins digest to
symbols to SVG. `vectors/mosaic-symbols` pins symbols to SVG alone, for a
caller that derives the symbols itself, and covers the description text.
Reproducible from the repository root:

    python python/scripts/gen_mosaic_vectors.py
    git diff --exit-code vectors/mosaic vectors/mosaic-symbols
"""

from __future__ import annotations

import json
from pathlib import Path

from reference_visual_hashing import mosaic_svg, mosaic_symbols

ROOT = Path(__file__).resolve().parents[2] / "vectors"

_SEQ32 = bytes(range(32))


def _flip(data: bytes, bit: int) -> bytes:
    out = bytearray(data)
    out[bit // 8] ^= 0x80 >> (bit % 8)
    return bytes(out)


# (name, digest). The all-zero and all-one digests bound the input; the flips
# are single-bit changes of one digest, at its first, a middle and its last bit.
_DIGEST_CASES = [
    ("zeros32", bytes(32)),
    ("ones32", b"\xff" * 32),
    ("seq32", _SEQ32),
    ("seq32-flip-first-bit", _flip(_SEQ32, 0)),
    ("seq32-flip-middle-bit", _flip(_SEQ32, 128)),
    ("seq32-flip-last-bit", _flip(_SEQ32, 255)),
]

# (name, symbols, description). An empty description means none is attached.
_SYMBOL_CASES = [
    ("all-empty", bytes(16), ""),
    ("all-top-half", b"\xff" * 16, ""),
    ("all-solid", b"\x55" * 16, ""),
    ("all-left-half", b"\xaa" * 16, ""),
    ("each-glyph", b"\x1b" * 16, ""),
    ("described", b"\x1b" * 16, 'id <a&b> "q" \x08 \r\n\t \x85 \ufffe end'),
]


def _write(path: Path, case: dict[str, str]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        json.dumps(case, indent=2, sort_keys=True, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )


def main() -> None:
    for name, digest in _DIGEST_CASES:
        symbols = mosaic_symbols(digest)
        _write(
            ROOT / "mosaic" / f"{name}.json",
            {"data": digest.hex(), "symbols": symbols.hex(), "svg": mosaic_svg(symbols)},
        )
    for name, symbols, description in _SYMBOL_CASES:
        _write(
            ROOT / "mosaic-symbols" / f"{name}.json",
            {
                "description": description,
                "symbols": symbols.hex(),
                "svg": mosaic_svg(symbols, description or None),
            },
        )
    print(f"wrote {len(_DIGEST_CASES) + len(_SYMBOL_CASES)} mosaic vectors below {ROOT}")


if __name__ == "__main__":
    main()
