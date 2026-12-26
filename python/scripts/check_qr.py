# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0
"""Check the QR symbols against encoders and decoders that this project did not write.

No gate runs this: it needs programs and packages that the crate does not. Run
it after a change to the QR code, from the repository root:

    cargo build --example qr_card
    python python/scripts/check_qr.py --card target/debug/examples/qr_card

It needs `rsvg-convert`, `zbarimg`, `qrencode` and ImageMagick's `magick` on the
path, and the packages of `python/requirements-check.txt`.

Three parts must hold, and the script fails if one does not:

1. Encoders. The Rust symbol and the Python reference equal the symbol of the
   `qrcodegen` package with the same version, level, segment and mask policy,
   for the vector digests and a seeded sample. The codewords equal those of
   `qrencode`, whose mask policy differs.
2. Decoders. The card of every vector digest, drawn by the Rust example and
   turned into an image at four pixels for each module, is read by ZBar and by
   ZXing, and each returns the exact payload bytes. So is every SVG vector with
   captions, including one whose caption stacks marks far above its line.
3. The example's `check` command accepts what ZBar read.

Two more parts are measured and printed, and never fail the script: smaller
scales, and a fixed set of damaged or low-contrast images.
"""

from __future__ import annotations

import argparse
import json
import random
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

import zxingcpp
from PIL import Image
from qrcodegen import QrCode, QrSegment

from gen_qr_vectors import DIGEST_CASES
from reference_visual_hashing import (
    _QR_MASKS,
    _qr_format_bits,
    _qr_format_positions,
    _qr_function_modules,
    qr_modules,
    qr_payload,
)

SAMPLE = 300
VECTORS = Path(__file__).resolve().parents[2] / "vectors"
SCALE = 4
TOOLS = ("rsvg-convert", "zbarimg", "qrencode", "magick")

# The symbol starts 16 pixels in at four pixels for each module.
_ORIGIN = SCALE * 4


def _box(first: int, modules: int) -> str:
    """A square of `modules` modules whose corner is module `first` on both axes."""
    low = _ORIGIN + SCALE * first
    high = low + SCALE * modules - 1
    return f"rectangle {low},{low} {high},{high}"


# (name, ImageMagick operations on the card at four pixels for each module).
CONDITIONS: list[tuple[str, list[str]]] = [
    ("unchanged", []),
    ("grey on grey, levels 35% and 65%", ["+level", "35%,65%"]),
    ("grey on grey, levels 45% and 55%", ["+level", "45%,55%"]),
    ("colours inverted", ["-negate"]),
    ("Gaussian blur, sigma 1.5 pixels", ["-blur", "0x1.5"]),
    ("Gaussian blur, sigma 2.5 pixels", ["-blur", "0x2.5"]),
    ("JPEG at quality 5", ["-quality", "5"]),
    ("rotated 30 degrees on white", ["-background", "white", "-rotate", "30"]),
    ("white square at the centre, 6 by 6 modules", ["-fill", "white", "-draw", _box(13, 6)]),
    ("black square at the centre, 6 by 6 modules", ["-fill", "black", "-draw", _box(13, 6)]),
    ("black square at the centre, 9 by 9 modules", ["-fill", "black", "-draw", _box(12, 9)]),
    ("black square near the centre, 12 by 12 modules", ["-fill", "black", "-draw", _box(10, 12)]),
    (
        "black stroke 2 modules wide, from module (0, 8) to module (25, 32)",
        ["-stroke", "black", "-strokewidth", str(2 * SCALE), "-draw", "line 48,16 147,116"],
    ),
    (
        "black stroke 2 modules wide, corner to corner of the symbol",
        ["-stroke", "black", "-strokewidth", str(2 * SCALE), "-draw", "line 16,16 147,147"],
    ),
    ("quiet zone cut off", ["-crop", "132x132+16+16", "+repage"]),
]


def _run(command: list[str], data: bytes | None = None) -> bytes:
    return subprocess.run(command, input=data, capture_output=True, check=True).stdout


def _zbar(image: Path) -> bytes | None:
    done = subprocess.run(
        ["zbarimg", "--quiet", "--raw", "--oneshot", "-Sbinary", str(image)],
        capture_output=True,
        check=False,
    )
    return done.stdout if done.returncode == 0 else None


def _zxing(image: Path) -> bytes | None:
    with Image.open(image) as picture:
        found = zxingcpp.read_barcodes(picture.convert("L"), formats=zxingcpp.BarcodeFormat.QRCode)
    return found[0].bytes if found else None


DECODERS = (("ZBar", _zbar), ("ZXing", _zxing))


def _nayuki(digest: bytes) -> tuple[int, list[str]]:
    code = QrCode.encode_segments(
        [QrSegment.make_bytes(qr_payload(digest))], QrCode.Ecc.QUARTILE, 4, 4, -1, False
    )
    rows = [
        "".join("1" if code.get_module(x, y) else "0" for x in range(33)) for y in range(33)
    ]
    return code.get_mask(), rows


def _rust(card: Path, digest: bytes) -> tuple[int, list[str]]:
    lines = _run([str(card), "modules", digest.hex()]).decode("ascii").split()
    return int(lines[0]), lines[1:]


def _unmasked(rows: list[str], mask: int, function: dict[tuple[int, int], bool]) -> list[bool]:
    return [
        (rows[r][c] == "1") != _QR_MASKS[mask](r, c)
        for r in range(33)
        for c in range(33)
        if (r, c) not in function
    ]


def _qrencode(digest: bytes) -> tuple[int, list[str]]:
    text = _run(
        ["qrencode", "-v", "4", "-l", "Q", "-8", "-m", "0", "-t", "ASCII", "-o", "-"],
        qr_payload(digest),
    ).decode("ascii")
    rows = ["".join("1" if line[i] == "#" else "0" for i in range(0, 66, 2)) for line in text.splitlines()]
    masks = [
        mask
        for mask in range(8)
        if all(
            (rows[r][c] == "1") == ((_qr_format_bits(mask) >> i) & 1 == 1)
            for i, (r, c) in enumerate(_qr_format_positions(0))
        )
    ]
    if len(rows) != 33 or len(masks) != 1:
        raise AssertionError("qrencode did not write a version 4 level Q symbol")
    return masks[0], rows


def check_encoders(card: Path) -> bool:
    generator = random.Random(23)
    digests = [digest for _, digest in DIGEST_CASES]
    digests += [generator.randbytes(32) for _ in range(SAMPLE)]
    function = _qr_function_modules()
    failures = 0
    equal = 0
    same_mask = 0
    masks = set()
    for digest in digests:
        expected = _nayuki(digest)
        masks.add(expected[0])
        reference, rust = qr_modules(digest), _rust(card, digest)
        equal += reference == expected and rust == expected
        if reference != expected:
            failures += 1
            print(f"FAIL reference differs from qrcodegen for {digest.hex()}")
        if rust != expected:
            failures += 1
            print(f"FAIL Rust differs from qrcodegen for {digest.hex()}")
        other_mask, other_rows = _qrencode(digest)
        if _unmasked(other_rows, other_mask, function) != _unmasked(expected[1], expected[0], function):
            failures += 1
            print(f"FAIL codewords differ from qrencode for {digest.hex()}")
        if other_mask == expected[0]:
            same_mask += 1
            if other_rows != expected[1]:
                failures += 1
                print(f"FAIL symbol differs from qrencode under one mask for {digest.hex()}")
    print(
        f"encoders: {len(digests)} digests, masks drawn {sorted(masks)}; "
        f"Rust and the reference equal qrcodegen in {equal} of {len(digests)}; "
        f"failures {failures}; qrencode chose the same mask for {same_mask}"
    )
    return failures == 0


def check_decoders(card: Path, work: Path) -> tuple[bool, list[tuple[bytes, Path]]]:
    good = True
    cards = []
    for name, digest in DIGEST_CASES:
        svg = work / f"{name}.svg"
        png = work / f"{name}.png"
        svg.write_bytes(_run([str(card), "svg", digest.hex()]))
        _run(["rsvg-convert", str(svg), "-o", str(png)])
        with Image.open(png) as picture:
            if picture.width != 41 * SCALE:
                raise AssertionError(f"{png} is {picture.width} pixels wide")
        cards.append((digest, svg))
        for decoder, read in DECODERS:
            if read(png) != qr_payload(digest):
                good = False
                print(f"FAIL {decoder} did not return the payload of {name}")
        scanned = _zbar(png) or b""
        for expected, status in ((digest, 0), (bytes(32) if any(digest) else b"\x01" * 32, 1)):
            done = subprocess.run(
                [str(card), "check", expected.hex()], input=scanned, capture_output=True, check=False
            )
            if done.returncode != status:
                good = False
                print(f"FAIL check of {name} exited with {done.returncode}, expected {status}")
    # The frozen SVG vectors, with their captions, at the same width.
    captioned = sorted((VECTORS / "qr-svg").glob("*.json"))
    for path in captioned:
        case = json.loads(path.read_text(encoding="utf-8"))
        svg = work / f"vector-{path.stem}.svg"
        png = work / f"vector-{path.stem}.png"
        svg.write_text(case["svg"], encoding="utf-8")
        _run(["rsvg-convert", "--width", str(41 * SCALE), str(svg), "-o", str(png)])
        for decoder, read in DECODERS:
            if read(png) != qr_payload(bytes.fromhex(case["digest"])):
                good = False
                print(f"FAIL {decoder} did not return the payload of the vector {path.stem}")
    print(f"decoders: {len(captioned)} captioned SVG vectors read by both: {good}")
    print(
        f"decoders: {len(cards)} cards at {SCALE} pixels for each module "
        f"({41 * SCALE} pixels wide); ZBar and ZXing each returned the exact payload: {good}"
    )
    return good, cards


def _tally(images: list[tuple[bytes, Path]]) -> str:
    cells = []
    for decoder, read in DECODERS:
        results = [read(image) for _, image in images]
        exact = sum(result == qr_payload(digest) for (digest, _), result in zip(images, results))
        wrong = sum(
            result is not None and result != qr_payload(digest)
            for (digest, _), result in zip(images, results)
        )
        cell = f"{decoder} {exact}/{len(images)}"
        if wrong:
            cell += f" ({wrong} WRONG BYTES)"
        cells.append(cell)
    return ", ".join(cells)


def measure(cards: list[tuple[bytes, Path]], work: Path) -> None:
    print("scales (pixels for each module, exact payloads read):")
    for scale in (1, 2, 3, 4):
        images = []
        for digest, svg in cards:
            png = work / f"{svg.stem}-scale{scale}.png"
            _run(["rsvg-convert", "--zoom", str(scale / SCALE), str(svg), "-o", str(png)])
            images.append((digest, png))
        print(f"  {scale}: {_tally(images)}")

    print(f"conditions at {SCALE} pixels for each module (exact payloads read):")
    for index, (name, operations) in enumerate(CONDITIONS):
        images = []
        suffix = "jpg" if "-quality" in operations else "png"
        for digest, svg in cards:
            source = work / f"{svg.stem}.png"
            image = work / f"{svg.stem}-condition{index}.{suffix}"
            _run(["magick", str(source), *operations, str(image)])
            images.append((digest, image))
        print(f"  {name}: {_tally(images)}")


def main() -> int:
    parser = argparse.ArgumentParser(description="Check the QR symbols against outside encoders and decoders")
    parser.add_argument("--card", type=Path, required=True, help="the built qr_card example")
    arguments = parser.parse_args()
    if not arguments.card.is_file():
        parser.error(f"{arguments.card} is not a file; build it with `cargo build --example qr_card`")
    # A bare name would be looked up on the path; run the file that was named.
    arguments.card = arguments.card.resolve()
    missing = [tool for tool in TOOLS if shutil.which(tool) is None]
    if missing:
        parser.error(f"these programs are not on the path: {', '.join(missing)}")

    with tempfile.TemporaryDirectory(prefix="check-qr-") as directory:
        work = Path(directory)
        encoders = check_encoders(arguments.card)
        decoders, cards = check_decoders(arguments.card, work)
        measure(cards, work)
    return 0 if encoders and decoders else 1


if __name__ == "__main__":
    sys.exit(main())
