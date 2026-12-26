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


def _ssh_printable(label: str) -> None:
    if any(not 0x20 <= ord(ch) <= 0x7E for ch in label):
        raise ValueError("a label holds only printable ASCII")


def _ssh_border(text: str) -> str:
    text = text[:16]
    left = (17 - len(text)) // 2
    return "+" + "-" * left + text + "-" * (17 - left - len(text)) + "+"


def ssh_randomart(digest: bytes, key_type: str, key_bits: int, hash_label: str) -> str:
    """The randomart of `ssh-keygen -lv`: the same walk in the OpenSSH frame.

    The upper border holds the type and the size, or the type alone where both
    in their brackets are longer than 17 characters. Each border text is cut to
    16 characters.
    """
    _ssh_printable(key_type)
    _ssh_printable(hash_label)
    title = f"[{key_type} {key_bits}]"
    if len(title) > 17:
        title = f"[{key_type}]"
    width, height = 17, 9
    start_x, start_y = width // 2, height // 2
    grid = [[0] * width for _ in range(height)]
    x, y = start_x, start_y
    for byte in digest:
        for shift in range(0, 8, 2):
            move = (byte >> shift) & 0x3
            x = max(0, x - 1) if move & 1 == 0 else min(width - 1, x + 1)
            y = max(0, y - 1) if move & 2 == 0 else min(height - 1, y + 1)
            grid[y][x] += 1
    lines = [_ssh_border(title)]
    for row_idx, row in enumerate(grid):
        cells = []
        for col_idx, count in enumerate(row):
            if (col_idx, row_idx) == (x, y):
                cells.append("E")  # the end mark wins on the start square
            elif (col_idx, row_idx) == (start_x, start_y):
                cells.append("S")
            else:
                cells.append(_RANDOMART_VALUES[min(count, len(_RANDOMART_VALUES) - 1)])
        lines.append("|" + "".join(cells) + "|")
    lines.append(_ssh_border(f"[{hash_label}]"))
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


# --- QR code of a digest ------------------------------------------------------
#
# QR Code Model 2 with every parameter fixed: version 4 (33 by 33 modules),
# error-correction level Q, one byte-mode segment. Coordinates are (row, column)
# from the top left.

_QR_MAGIC: Final[bytes] = b"B3ID"
_QR_PAYLOAD_VERSION: Final[int] = 1
_QR_SIZE: Final[int] = 33
_QR_QUIET: Final[int] = 4
_QR_BLOCK_DATA: Final[int] = 24
_QR_BLOCK_PARITY: Final[int] = 26


def qr_payload(digest: bytes) -> bytes:
    """The 37 payload bytes of a 32-byte digest."""
    if len(digest) != 32:
        raise ValueError("an identity symbol carries exactly 32 digest bytes")
    return _QR_MAGIC + bytes([_QR_PAYLOAD_VERSION]) + digest


def qr_parse_payload(payload: bytes) -> bytes | str:
    """The digest of a payload, or the name of the reason it is refused."""
    if len(payload) < 5:
        return "wrong-length"
    if payload[:4] != _QR_MAGIC:
        return "wrong-magic"
    if payload[4] != _QR_PAYLOAD_VERSION:
        return "unsupported-version"
    if len(payload) != 37:
        return "wrong-length"
    return payload[5:]


def _gf_tables() -> tuple[list[int], list[int]]:
    """Powers of 2 and logarithms to base 2 in the field of 256 elements."""
    powers = []
    value = 1
    for _ in range(255):
        powers.append(value)
        value <<= 1
        if value & 0x100:
            value ^= 0x11D
    logarithms = [0] * 256
    for exponent, power in enumerate(powers):
        logarithms[power] = exponent
    return powers, logarithms


_GF_POWERS, _GF_LOGARITHMS = _gf_tables()


def _gf_multiply(a: int, b: int) -> int:
    if a == 0 or b == 0:
        return 0
    return _GF_POWERS[(_GF_LOGARITHMS[a] + _GF_LOGARITHMS[b]) % 255]


def _qr_parity(data: bytes) -> bytes:
    """Reed-Solomon error-correction codewords of one block."""
    # The generator is the product of (x - 2^i) for i in 0..26.
    generator = [1]
    root = 1
    for _ in range(_QR_BLOCK_PARITY):
        longer = generator + [0]
        for i, coefficient in enumerate(generator):
            longer[i + 1] ^= _gf_multiply(coefficient, root)
        generator = longer
        root = _gf_multiply(root, 2)
    # Long division of the data, shifted up by 26 places, by the generator.
    work = list(data) + [0] * _QR_BLOCK_PARITY
    for i in range(len(data)):
        factor = work[i]
        for j, coefficient in enumerate(generator):
            work[i + j] ^= _gf_multiply(coefficient, factor)
    return bytes(work[len(data) :])


def _qr_codewords(payload: bytes) -> bytes:
    bits = "0100" + format(len(payload), "08b")
    bits += "".join(format(byte, "08b") for byte in payload)
    bits += "0000"
    data = bytearray(int(bits[i : i + 8], 2) for i in range(0, len(bits), 8))
    pad = 0xEC
    while len(data) < 2 * _QR_BLOCK_DATA:
        data.append(pad)
        pad ^= 0xEC ^ 0x11
    blocks = [bytes(data[:_QR_BLOCK_DATA]), bytes(data[_QR_BLOCK_DATA:])]
    parities = [_qr_parity(block) for block in blocks]
    out = bytearray()
    for i in range(_QR_BLOCK_DATA):
        out += bytes(block[i] for block in blocks)
    for i in range(_QR_BLOCK_PARITY):
        out += bytes(parity[i] for parity in parities)
    return bytes(out)


def _qr_function_modules() -> dict[tuple[int, int], bool]:
    """Every module that carries no data, with its colour. Format modules are light here."""
    size = _QR_SIZE
    cells: dict[tuple[int, int], bool] = {}
    for i in range(size):
        cells[(6, i)] = cells[(i, 6)] = i % 2 == 0
    for centre_row, centre_column in ((3, 3), (3, size - 4), (size - 4, 3)):
        for down in range(-4, 5):
            for across in range(-4, 5):
                row, column = centre_row + down, centre_column + across
                if 0 <= row < size and 0 <= column < size:
                    cells[(row, column)] = max(abs(down), abs(across)) not in (2, 4)
    for down in range(-2, 3):
        for across in range(-2, 3):
            cells[(size - 7 + down, size - 7 + across)] = max(abs(down), abs(across)) != 1
    for row, column in _qr_format_positions(0) + _qr_format_positions(1):
        cells[(row, column)] = False
    cells[(size - 8, 8)] = True
    return cells


def _qr_format_positions(copy: int) -> list[tuple[int, int]]:
    """The module of each of the 15 format bits, least significant first."""
    size = _QR_SIZE
    if copy == 0:
        return (
            [(i, 8) for i in range(6)]
            + [(7, 8), (8, 8), (8, 7)]
            + [(8, 14 - i) for i in range(9, 15)]
        )
    return [(8, size - 1 - i) for i in range(8)] + [(size - 15 + i, 8) for i in range(8, 15)]


def _qr_format_bits(mask: int) -> int:
    data = ((0b11 << 3) | mask) << 10  # level Q is written as 11
    # Long division by x^10 + x^8 + x^5 + x^4 + x^2 + x + 1; the remainder is the check.
    remainder = data
    for bit in range(14, 9, -1):
        if (remainder >> bit) & 1:
            remainder ^= 0b10100110111 << (bit - 10)
    return (data | remainder) ^ 0b101010000010010


_QR_MASKS: Final = (
    lambda y, x: (x + y) % 2 == 0,
    lambda y, x: y % 2 == 0,
    lambda y, x: x % 3 == 0,
    lambda y, x: (x + y) % 3 == 0,
    lambda y, x: (x // 3 + y // 2) % 2 == 0,
    lambda y, x: x * y % 2 + x * y % 3 == 0,
    lambda y, x: (x * y % 2 + x * y % 3) % 2 == 0,
    lambda y, x: ((x + y) % 2 + x * y % 3) % 2 == 0,
)


def _qr_line_penalty(line: list[bool]) -> int:
    """Runs of one colour and finder-like patterns in one row or column."""
    runs: list[tuple[bool, int]] = []
    for module in line:
        if runs and runs[-1][0] == module:
            runs[-1] = (module, runs[-1][1] + 1)
        else:
            runs.append((module, 1))
    penalty = sum(3 + length - 5 for _, length in runs if length >= 5)
    # The border is light: give the line a light run at each end and widen both.
    if runs[0][0]:
        runs.insert(0, (False, 0))
    if runs[-1][0]:
        runs.append((False, 0))
    lengths = [length for _, length in runs]
    lengths[0] += _QR_SIZE
    lengths[-1] += _QR_SIZE
    for i in range(1, len(lengths) - 5, 2):
        unit = lengths[i]
        if lengths[i + 1 : i + 5] == [unit, 3 * unit, unit, unit]:
            before, after = lengths[i - 1], lengths[i + 5]
            penalty += 40 * (before >= 4 * unit and after >= unit)
            penalty += 40 * (after >= 4 * unit and before >= unit)
    return penalty


def _qr_penalty(grid: list[list[bool]]) -> int:
    size = _QR_SIZE
    penalty = sum(_qr_line_penalty(row) for row in grid)
    penalty += sum(_qr_line_penalty([grid[y][x] for y in range(size)]) for x in range(size))
    for y in range(size - 1):
        for x in range(size - 1):
            if grid[y][x] == grid[y][x + 1] == grid[y + 1][x] == grid[y + 1][x + 1]:
                penalty += 3
    dark = sum(sum(row) for row in grid)
    total = size * size
    steps = -(-abs(20 * dark - 10 * total) // total) - 1
    return penalty + 10 * max(steps, 0)


def qr_modules(digest: bytes) -> tuple[int, list[str]]:
    """The mask index and the 33 rows of the symbol, as text of `0` and `1`."""
    size = _QR_SIZE
    function = _qr_function_modules()
    codewords = _qr_codewords(qr_payload(digest))
    bits = [(byte >> (7 - i)) & 1 == 1 for byte in codewords for i in range(8)]

    data: dict[tuple[int, int], bool] = {}
    position = 0
    upward = True
    for right in [*range(size - 1, 6, -2), *range(5, 0, -2)]:
        rows = range(size - 1, -1, -1) if upward else range(size)
        for row in rows:
            for column in (right, right - 1):
                if (row, column) not in function:
                    data[(row, column)] = position < len(bits) and bits[position]
                    position += 1
        upward = not upward
    if position != len(bits) + 7:
        raise AssertionError("version 4 has 807 data modules")

    best: tuple[int, int, list[list[bool]]] | None = None
    for mask, inverts in enumerate(_QR_MASKS):
        grid = [[False] * size for _ in range(size)]
        for (row, column), dark in function.items():
            grid[row][column] = dark
        for (row, column), dark in data.items():
            grid[row][column] = dark != inverts(row, column)
        format_bits = _qr_format_bits(mask)
        for copy in (0, 1):
            for i, (row, column) in enumerate(_qr_format_positions(copy)):
                grid[row][column] = (format_bits >> i) & 1 == 1
        score = _qr_penalty(grid)
        if best is None or score < best[0]:
            best = (score, mask, grid)
    assert best is not None
    return best[1], ["".join("1" if module else "0" for module in row) for row in best[2]]


def qr_svg(rows: list[str], scale: int = 0, captions: tuple[str, ...] = ()) -> str:
    """The SVG text of a symbol: one user unit for each module."""
    extent = _QR_SIZE + 2 * _QR_QUIET
    height = extent + (3 * len(captions) + 1 if captions else 0)
    parts = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {extent} {height}"']
    if scale:
        parts.append(f' width="{extent * scale}" height="{height * scale}"')
    parts.append(
        ' role="img"><title>QR code of a BLAKE3 identity</title>'
        f'<rect width="{extent}" height="{height}" fill="white"/>'
    )
    # The captions come first; the ground of the symbol is painted over them.
    for i, line in enumerate(captions):
        parts.append(
            f'<text x="20.5" y="{extent + 2 + 3 * i}" font-family="monospace" font-size="2" '
            f'text-anchor="middle" fill="black">{_xml_text(line)}</text>'
        )
    if captions:
        parts.append(f'<rect width="{extent}" height="{extent}" fill="white"/>')
    parts.append('<path fill="black" shape-rendering="crispEdges" d="')
    for y, row in enumerate(rows):
        previous = None
        x = 0
        while x < len(row):
            if row[x] != "1":
                x += 1
                continue
            start = x
            while x < len(row) and row[x] == "1":
                x += 1
            length = x - start
            if previous is None:
                parts.append(f"M{start + _QR_QUIET} {y + _QR_QUIET}")
            else:
                parts.append(f"m{start - previous} 0")
            parts.append(f"h{length}v1h-{length}z")
            previous = start
    parts.append('"/></svg>')
    return "".join(parts)
