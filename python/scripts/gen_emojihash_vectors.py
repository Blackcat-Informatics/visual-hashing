# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0
"""Regenerate the emojihash conformance vectors.

emojihash is a deterministic BLAKE3-XOF → 6-bit → 64-emoji mapping, so every
the Rust implementation must reproduce the indices, emoji string, and labels
for each input. Reproducible from the repository root:

    python python/scripts/gen_emojihash_vectors.py
    git diff --exit-code vectors/emojihash
"""

from __future__ import annotations

import json
from pathlib import Path

from reference_visual_hashing import emoji_indices, emojihash, emojihash_labels

VECTORS_DIR = Path(__file__).resolve().parents[2] / "vectors" / "emojihash"

_SEQ32 = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"

# (name, data-hex, length). The empty input and a 32-byte key are the
# load-bearing ones. The lengths bound the contract: 0 is treated as 1, 43
# covers a whole 256-bit digest, and 65 is above the limit of the typed value,
# which the functions that return text do not have. The last input is longer
# than one BLAKE3 chunk of 1024 bytes.
_CASES = [
    ("empty", "", 11),
    ("ascii-gts", "677473", 11),
    ("seq32", _SEQ32, 11),
    ("zeros32", "00" * 32, 11),
    ("seq32-length-0", _SEQ32, 0),
    ("seq32-length-1", _SEQ32, 1),
    ("seq32-length-6", _SEQ32, 6),
    ("seq32-length-43", _SEQ32, 43),
    ("seq32-length-65", _SEQ32, 65),
    ("two-chunks-1025", bytes(i % 251 for i in range(1025)).hex(), 11),
]


def main() -> None:
    VECTORS_DIR.mkdir(parents=True, exist_ok=True)
    for name, data_hex, length in _CASES:
        data = bytes.fromhex(data_hex)
        case = {
            "data": data_hex,
            "length": length,
            "indices": emoji_indices(data, length),
            "emoji": emojihash(data, length),
            "labels": emojihash_labels(data, length),
        }
        (VECTORS_DIR / f"{name}.json").write_text(
            json.dumps(case, indent=2, sort_keys=True, ensure_ascii=False) + "\n",
            encoding="utf-8",
        )
    print(f"{len(_CASES)} emojihash vectors written to {VECTORS_DIR}")


if __name__ == "__main__":
    main()
