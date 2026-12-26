# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0
"""Regenerate the ssh-randomart conformance vectors.

Three vectors are output of `ssh-keygen -lv` from OpenSSH 10.6, recorded below
with the public key each was taken from. To take the output again, write the
public key line to a file and run the command of the vector on it. The digest
that the art walks is the SHA-256 of the key blob, the Base64 field of the key
line. A vector is written only if the reference reproduces the recorded art.

The other vectors have no `ssh-keygen` output: they pin what the reference does
with labels that `ssh-keygen` does not write. Reproducible from the repository
root:

    python python/scripts/gen_ssh_randomart_vectors.py
    git diff --exit-code vectors/ssh-randomart
"""

from __future__ import annotations

import base64
import hashlib
import json
from pathlib import Path

from reference_visual_hashing import ssh_randomart

VECTORS_DIR = Path(__file__).resolve().parents[2] / "vectors" / "ssh-randomart"

_COMMAND = "ssh-keygen -lv -E sha256 -f key.pub"

# (name, public key line, key label, recorded output of the command).
_RECORDED = [
    (
        "ed25519",
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOeeGyXv2mhD6MMCbicZIjNcyR4Rk7cQdS7luotfE4ux",
        "ED25519 256",
        (
            "+--[ED25519 256]--+\n"
            "|                 |\n"
            "|               . |\n"
            "|              o .|\n"
            "|             = +o|\n"
            "|        S   . B==|\n"
            "|         . ...*=E|\n"
            "|        o....*.*+|\n"
            "|      +.ooo.=+=..|\n"
            "|     . OO*o==o+o |\n"
            "+----[SHA256]-----+"
        ),
    ),
    (
        "rsa-2048",
        "ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABAQDWch7fF0/dONXvBw8rextyU/a/ilmL/VBdU8V9A7VP9+oR7+Vu/qX9BMOWeMGQO57qQNsMKQsHeXkJqU/o5BIJCgoq2P+SLZ7DaT+SddGNteD/LzPmKP7dI0CBtgxeIllx3cDC2kRUnRfZvcvKtmflHikLk1Pk3+I0UqyWqfxGztIxp9uIKRMfhTPAkiKdM+RWGqlaNocKm6r/Pg33NedkIjRsuIw62xmjuIMEnuUkCwbzzvsbOzE0Ea37aV+vk7u/edzDjncbE54+P5Rzhy8f5QzGq2bZ82w78LdvPb3+U7LjGLmwxpOv02mDfzN3jgiN0o7SBYwoLdENw1nrTXlT",
        "RSA 2048",
        (
            "+---[RSA 2048]----+\n"
            "|         oBo+ ...|\n"
            "|      . o++%....+|\n"
            "|       +.oB.=+ =.|\n"
            "|        .=.Bo + .|\n"
            "|        S.=o=  . |\n"
            "|         =E+ .   |\n"
            "|        o *      |\n"
            "|       o =       |\n"
            "|        =o.      |\n"
            "+----[SHA256]-----+"
        ),
    ),
    # The walk of this key ends on its start square, which shows `E`.
    (
        "ends-on-start",
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHl7I/LK8q3Atp9axRd6KoEfN9AKGe1wN1B1qxvHJGRu",
        "ED25519 256",
        (
            "+--[ED25519 256]--+\n"
            "|*+o.o +*oo.      |\n"
            "|o.+o =o..o       |\n"
            "|o.+.o   +        |\n"
            "| +o=   .         |\n"
            "| +. = o E        |\n"
            "|  =. = o         |\n"
            "| + o+ + .        |\n"
            "|. .o++.o         |\n"
            "|  oo+*...        |\n"
            "+----[SHA256]-----+"
        ),
    ),
]

_SEQ16 = bytes(range(16))

# (name, digest, key label, hash label): labels beyond what ssh-keygen writes.
# A label of 14 characters fills the field with its brackets; a longer one is
# cut; empty labels leave the brackets.
_REFERENCE = [
    ("label-14", _SEQ16, "ED25519-SK 256", "SHA256"),
    ("label-cut", _SEQ16, "ED25519-CERT 256", "SHA512/256-LONGER"),
    ("label-empty", _SEQ16, "", ""),
    ("empty-digest", b"", "ED25519 256", "SHA256"),
]


def _write(name: str, case: dict[str, str]) -> None:
    (VECTORS_DIR / f"{name}.json").write_text(
        json.dumps(case, indent=2, sort_keys=True, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )


def main() -> None:
    VECTORS_DIR.mkdir(parents=True, exist_ok=True)
    for name, public_key, key_label, recorded in _RECORDED:
        digest = hashlib.sha256(base64.b64decode(public_key.split()[1])).digest()
        art = ssh_randomart(digest, key_label, "SHA256")
        if art != recorded:
            raise SystemExit(f"{name}: the reference does not reproduce the recorded output")
        _write(
            name,
            {
                "art": art,
                "command": _COMMAND,
                "digest": digest.hex(),
                "hash_label": "SHA256",
                "key_label": key_label,
                "public_key": public_key,
            },
        )
    for name, digest, key_label, hash_label in _REFERENCE:
        _write(
            name,
            {
                "art": ssh_randomart(digest, key_label, hash_label),
                "command": "",
                "digest": digest.hex(),
                "hash_label": hash_label,
                "key_label": key_label,
                "public_key": "",
            },
        )
    count = len(_RECORDED) + len(_REFERENCE)
    print(f"{count} ssh-randomart vectors written to {VECTORS_DIR}")


if __name__ == "__main__":
    main()
