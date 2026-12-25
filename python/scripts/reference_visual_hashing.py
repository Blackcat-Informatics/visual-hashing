# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0
"""Small Python reference implementation used only to regenerate vectors."""

from __future__ import annotations

from typing import Final

from blake3 import blake3

_EMOJI_DIGITS: Final[tuple[tuple[str, str], ...]] = (
    ("🐵", "monkey"),
    ("🐶", "dog"),
    ("🐺", "wolf"),
    ("🦊", "fox"),
    ("🐱", "cat"),
    ("🦁", "lion"),
    ("🐯", "tiger"),
    ("🐴", "horse"),
    ("🦄", "unicorn"),
    ("🦓", "zebra"),
    ("🦌", "deer"),
    ("🐮", "cow"),
    ("🐷", "pig"),
    ("🐗", "boar"),
    ("🐭", "mouse"),
    ("🐹", "hamster"),
    ("🐰", "rabbit"),
    ("🐻", "bear"),
    ("🐼", "panda"),
    ("🐨", "koala"),
    ("🐸", "frog"),
    ("🐲", "dragon"),
    ("🐔", "chicken"),
    ("🐧", "penguin"),
    ("🦆", "duck"),
    ("🦅", "eagle"),
    ("🦉", "owl"),
    ("🦇", "bat"),
    ("🐢", "turtle"),
    ("🐍", "snake"),
    ("🦎", "lizard"),
    ("🐊", "crocodile"),
    ("🐳", "whale"),
    ("🐬", "dolphin"),
    ("🐟", "fish"),
    ("🐠", "tropical-fish"),
    ("🐡", "blowfish"),
    ("🦈", "shark"),
    ("🐙", "octopus"),
    ("🦑", "squid"),
    ("🦀", "crab"),
    ("🦞", "lobster"),
    ("🦐", "shrimp"),
    ("🦋", "butterfly"),
    ("🐌", "snail"),
    ("🐞", "lady-beetle"),
    ("🐝", "bee"),
    ("🐜", "ant"),
    ("🦂", "scorpion"),
    ("🍎", "apple"),
    ("🍐", "pear"),
    ("🍊", "orange"),
    ("🍋", "lemon"),
    ("🍌", "banana"),
    ("🍉", "watermelon"),
    ("🍇", "grapes"),
    ("🍓", "strawberry"),
    ("🍒", "cherries"),
    ("🍍", "pineapple"),
    ("🥝", "kiwi"),
    ("🍑", "peach"),
    ("🥥", "coconut"),
    ("🥕", "carrot"),
    ("🌽", "corn"),
)
_RANDOMART_VALUES: Final[str] = " .o+=*BOX@%&#/^"


def emoji_indices(data: bytes, length: int) -> list[int]:
    wanted = max(1, length)
    digest = blake3(data).digest(length=((wanted * 6) + 7) // 8)
    indices: list[int] = []
    acc = 0
    bits = 0
    for byte in digest:
        acc = (acc << 8) | byte
        bits += 8
        while bits >= 6 and len(indices) < wanted:
            bits -= 6
            indices.append((acc >> bits) & 0x3F)
    return indices[:wanted]


def emojihash(data: bytes, length: int = 11) -> str:
    return " ".join(_EMOJI_DIGITS[idx][0] for idx in emoji_indices(data, length))


def emojihash_labels(data: bytes, length: int = 11) -> str:
    return " ".join(_EMOJI_DIGITS[idx][1] for idx in emoji_indices(data, length))


def randomart(data: bytes, label: str = "") -> str:
    width, height = 17, 9
    start_x, start_y = width // 2, height // 2
    grid: list[list[int]] = [[0] * width for _ in range(height)]
    x, y = start_x, start_y

    for byte in data:
        for shift in range(0, 8, 2):
            move = (byte >> shift) & 0x3
            if move == 0:
                y = max(0, y - 1)
                x = max(0, x - 1)
            elif move == 1:
                y = max(0, y - 1)
                x = min(width - 1, x + 1)
            elif move == 2:
                y = min(height - 1, y + 1)
                x = max(0, x - 1)
            else:
                y = min(height - 1, y + 1)
                x = min(width - 1, x + 1)
            grid[y][x] += 1

    end_x, end_y = x, y
    grid[start_y][start_x] = 0
    grid[end_y][end_x] = len(_RANDOMART_VALUES) - 1

    header = f"+--[{label:14s}]+" if label else "+----------------+"
    lines = [header]
    for row_idx, row in enumerate(grid):
        line_chars = ["|"]
        for col_idx, count in enumerate(row):
            if row_idx == start_y and col_idx == start_x:
                line_chars.append("S")
            elif row_idx == end_y and col_idx == end_x:
                line_chars.append("E")
            else:
                line_chars.append(
                    _RANDOMART_VALUES[min(count, len(_RANDOMART_VALUES) - 1)]
                )
        line_chars.append("|")
        lines.append("".join(line_chars))
    lines.append("+----------------+")
    return "\n".join(lines)


_MOSAIC_DOMAIN: Final[bytes] = b"visual-hashing/mosaic/1\x00"
_MOSAIC_SIDE: Final[int] = 8
_MOSAIC_CELL: Final[int] = 8
_MOSAIC_ORIGIN: Final[int] = 16
# (width, height) of the black rectangle of each two-bit symbol; 0 draws nothing.
_MOSAIC_GLYPHS: Final[tuple[tuple[int, int] | None, ...]] = (
    None,
    (_MOSAIC_CELL, _MOSAIC_CELL),
    (_MOSAIC_CELL // 2, _MOSAIC_CELL),
    (_MOSAIC_CELL, _MOSAIC_CELL // 2),
)


def mosaic_symbols(digest: bytes) -> bytes:
    """The 16 packed symbol bytes of a 32-byte digest."""
    if len(digest) != 32:
        raise ValueError("a mosaic is derived from exactly 32 digest bytes")
    return blake3(_MOSAIC_DOMAIN + digest).digest(length=16)


def _xml_text(text: str) -> str:
    out = []
    for ch in text:
        code = ord(ch)
        if ch == "&":
            out.append("&amp;")
        elif ch == "<":
            out.append("&lt;")
        elif ch == ">":
            out.append("&gt;")
        elif ch == "\r":
            out.append("&#13;")
        elif ch in "\t\n":
            out.append(ch)
        elif (
            code < 0x20
            or 0x7F <= code <= 0x9F
            or 0xD800 <= code <= 0xDFFF  # a lone surrogate, which Rust text cannot hold
            or code in (0xFFFE, 0xFFFF)
        ):
            out.append("\ufffd")
        else:
            out.append(ch)
    return "".join(out)


def mosaic_svg(symbols: bytes, description: str | None = None) -> str:
    """The SVG text of 16 packed symbol bytes."""
    if len(symbols) != 16:
        raise ValueError("a mosaic holds exactly 16 symbol bytes")
    parts = [
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 96 96" role="img" '
        'shape-rendering="crispEdges"><title>Mosaic fingerprint</title>'
    ]
    if description is not None:
        parts.append(f"<desc>{_xml_text(description)}</desc>")
    parts.append('<rect width="96" height="96" fill="white"/><path fill="black" d="M6 6h30v6h-30z')
    for index in range(_MOSAIC_SIDE * _MOSAIC_SIDE):
        symbol = (symbols[index // 4] >> (6 - 2 * (index % 4))) & 0x3
        glyph = _MOSAIC_GLYPHS[symbol]
        if glyph is None:
            continue
        width, height = glyph
        x = _MOSAIC_ORIGIN + _MOSAIC_CELL * (index % _MOSAIC_SIDE)
        y = _MOSAIC_ORIGIN + _MOSAIC_CELL * (index // _MOSAIC_SIDE)
        parts.append(f"M{x} {y}h{width}v{height}h-{width}z")
    parts.append('"/></svg>')
    return "".join(parts)
