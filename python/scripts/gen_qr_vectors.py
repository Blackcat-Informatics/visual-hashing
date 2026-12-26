# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0
"""Regenerate the QR conformance vectors.

Three corpora pin the scheme. `vectors/qr` pins digest to payload, mask, module
matrix and plain SVG. `vectors/qr-svg` pins the scale and the captions of the
SVG. `vectors/qr-payload` pins what the payload parser accepts and why it
refuses the rest. Reproducible from the repository root:

    python python/scripts/gen_qr_vectors.py
    git diff --exit-code vectors/qr vectors/qr-svg vectors/qr-payload
"""

from __future__ import annotations

import json
from pathlib import Path

from blake3 import blake3

from reference_visual_hashing import qr_modules, qr_parse_payload, qr_payload, qr_svg

ROOT = Path(__file__).resolve().parents[2] / "vectors"

_SEQ32 = bytes(range(32))
_ONES32 = b"\xff" * 32

# (name, digest). The all-zero and all-one digests bound the input, the mixed
# digest alternates zero bytes with high bytes, and the last is the BLAKE3
# digest of the empty input.
DIGEST_CASES = [
    ("zeros32", bytes(32)),
    ("ones32", _ONES32),
    ("seq32", _SEQ32),
    ("mixed32", bytes([0x00, 0xFF, 0x80, 0x7F]) * 8),
    ("blake3-empty", blake3(b"").digest()),
]


def _digest_with_mask(mask: int) -> bytes:
    """The first digest of a decimal counter whose symbol uses `mask`."""
    counter = 0
    while True:
        digest = blake3(str(counter).encode("ascii")).digest()
        if qr_modules(digest)[0] == mask:
            return digest
        counter += 1


# One ordinary digest for each of the eight masks, so that every mask pattern
# and every format-bit sequence is pinned.
DIGEST_CASES += [(f"mask-{mask}", _digest_with_mask(mask)) for mask in range(8)]

# (name, digest, scale, caption lines). A scale of 0 sets no size.
_SVG_CASES = [
    ("scaled", _SEQ32, 4, ()),
    ("captioned", _SEQ32, 0, ("Dataset: example", _SEQ32.hex()[:32], _SEQ32.hex()[32:])),
    # Marks stacked on a letter reach far above its line.
    ("stacked-marks", _SEQ32, 4, ("W" + "\u030b" * 80, "A\u0301\u0301\u0301")),
    ("scaled-and-escaped", _ONES32, 6, ('id <a&b> "q" \x08 \r\n\t \x85 \ufffe end',)),
]

# (name, payload). The parser reads the header before it judges the length, so
# a payload of another version is reported as such whatever its length.
_PAYLOAD_CASES = [
    ("valid-zeros32", qr_payload(bytes(32))),
    ("valid-ones32", qr_payload(_ONES32)),
    ("valid-seq32", qr_payload(_SEQ32)),
    ("empty", b""),
    ("magic-only", b"B3ID"),
    ("header-only", b"B3ID\x01"),
    ("one-byte-short", qr_payload(_SEQ32)[:-1]),
    ("one-byte-long", qr_payload(_SEQ32) + b"\x00"),
    ("lowercase-magic", b"b3id\x01" + _SEQ32),
    ("magic-off-by-one-bit", b"B3IE\x01" + _SEQ32),
    ("wrong-magic-and-length", b"QRID\x01" + _SEQ32[:7]),
    ("version-0", b"B3ID\x00" + _SEQ32),
    ("version-2", b"B3ID\x02" + _SEQ32),
    ("version-2-longer", b"B3ID\x02" + _SEQ32 + _SEQ32),
    # What a text-oriented scanner makes of the payloads above: zero bytes
    # dropped, and bytes that are not UTF-8 replaced by U+FFFD.
    ("zero-bytes-dropped", qr_payload(bytes(32)).replace(b"\x00", b"")),
    ("replacement-characters", qr_payload(_ONES32).decode("utf-8", "replace").encode("utf-8")),
]


def _write(path: Path, case: dict[str, object]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        json.dumps(case, indent=2, sort_keys=True, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )


def main() -> None:
    for name, digest in DIGEST_CASES:
        mask, rows = qr_modules(digest)
        _write(
            ROOT / "qr" / f"{name}.json",
            {
                "digest": digest.hex(),
                "payload": qr_payload(digest).hex(),
                "mask": mask,
                "modules": "\n".join(rows),
                "svg": qr_svg(rows),
            },
        )
    for name, digest, scale, captions in _SVG_CASES:
        _, rows = qr_modules(digest)
        # Three caption fields are always written; `captions` says how many count.
        padded = captions + ("",) * (3 - len(captions))
        _write(
            ROOT / "qr-svg" / f"{name}.json",
            {
                "digest": digest.hex(),
                "scale": scale,
                "captions": len(captions),
                **{f"caption{i}": line for i, line in enumerate(padded)},
                "svg": qr_svg(rows, scale, captions),
            },
        )
    for name, payload in _PAYLOAD_CASES:
        result = qr_parse_payload(payload)
        accepted = isinstance(result, bytes)
        _write(
            ROOT / "qr-payload" / f"{name}.json",
            {
                "payload": payload.hex(),
                "result": "digest" if accepted else result,
                "digest": result.hex() if accepted else "",
            },
        )
    count = len(DIGEST_CASES) + len(_SVG_CASES) + len(_PAYLOAD_CASES)
    print(f"{count} QR vectors written below {ROOT}")


if __name__ == "__main__":
    main()
