# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0
"""Write a side-by-side comparison sheet of mosaic fingerprints.

The sheet is for looking at, not for a gate. It shows pairs of unrelated
digests and pairs of digests that differ in one bit, at each display size, on
a light and on a dark page. Every digest is derived from a fixed seed, so two
runs write the same sheet. From the repository root:

    python python/scripts/mosaic_sheet.py /path/to/sheet.html
"""

from __future__ import annotations

import sys
from pathlib import Path

from blake3 import blake3

from reference_visual_hashing import emojihash, mosaic_svg, mosaic_symbols

_SIZES = (48, 64, 80, 120)
_PAIRS = 6


def _digest(seed: str) -> bytes:
    return blake3(seed.encode()).digest()


def _flip(data: bytes, bit: int) -> bytes:
    out = bytearray(data)
    out[bit // 8] ^= 0x80 >> (bit % 8)
    return bytes(out)


def _figure(digest: bytes, size: int) -> str:
    svg = mosaic_svg(mosaic_symbols(digest), digest.hex())
    return f'<span class="m" style="width:{size}px;height:{size}px">{svg}</span>'


def _pair(left: bytes, right: bytes, size: int) -> str:
    emoji = f"{emojihash(left, 6)}<br>{emojihash(right, 6)}"
    return (
        f'<div class="pair">{_figure(left, size)}{_figure(right, size)}'
        f'<div class="e">{emoji}</div></div>'
    )


def _rows(theme: str) -> str:
    out = [f'<section class="{theme}"><h2>{theme} page</h2>']
    for size in _SIZES:
        out.append(f"<h3>{size} px, unrelated digests</h3><div class='row'>")
        for i in range(_PAIRS):
            out.append(_pair(_digest(f"left {i}"), _digest(f"right {i}"), size))
        out.append(f"</div><h3>{size} px, digests that differ in one bit</h3><div class='row'>")
        for i in range(_PAIRS):
            base = _digest(f"near {i}")
            out.append(_pair(base, _flip(base, (i * 43) % 256), size))
        out.append("</div>")
    out.append("</section>")
    return "".join(out)


_STYLE = """
body{margin:0;font:14px sans-serif}
section{padding:16px}
.light{background:whitesmoke;color:black}
.dark{background:rgb(22,24,28);color:white}
.row{display:flex;flex-wrap:wrap;gap:24px}
.pair{display:flex;gap:6px;align-items:flex-start}
.m{display:inline-block}
.m svg{display:block;width:100%;height:100%}
.e{font-size:13px;line-height:1.5;margin-left:6px}
h2,h3{margin:12px 0 6px;font-weight:600}
"""


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: mosaic_sheet.py OUTPUT.html")
    html = (
        "<!doctype html><meta charset='utf-8'><title>Mosaic comparison sheet</title>"
        f"<style>{_STYLE}</style>{_rows('light')}{_rows('dark')}"
    )
    Path(sys.argv[1]).write_text(html, encoding="utf-8")


if __name__ == "__main__":
    main()
