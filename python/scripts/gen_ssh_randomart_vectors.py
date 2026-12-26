# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0
"""Regenerate the ssh-randomart conformance vectors.

Six vectors are output of `ssh-keygen -lv` from OpenSSH 10.6, recorded below
with the public key each was taken from. To take the output again, write the
public key line to a file and run the command of the vector on it. The digest
that the art walks is the one in the fingerprint that the command prints: the
SHA-256 of the key blob, the Base64 field of the key line, and for a
certificate the SHA-256 of the blob of the key it certifies. A vector is
written only if the reference reproduces the recorded art.

The other vectors have no `ssh-keygen` output. They pin what the reference does
with an empty digest and at the limits of the border text, which follow
`fingerprint_randomart` in the OpenSSH source file `sshkey.c`. Reproducible from
the repository root:

    python python/scripts/gen_ssh_randomart_vectors.py
    git diff --exit-code vectors/ssh-randomart
"""

from __future__ import annotations

import base64
import hashlib
import json
from pathlib import Path
from typing import NamedTuple

from reference_visual_hashing import ssh_randomart

VECTORS_DIR = Path(__file__).resolve().parents[2] / "vectors" / "ssh-randomart"

_COMMAND = "ssh-keygen -lv -E sha256 -f key.pub"


class _Recorded(NamedTuple):
    name: str
    public_key: str
    key_type: str
    key_bits: int
    fingerprint: str
    certificate: bool
    art: str


_ED25519_ROWS = (
    "|                 |\n"
    "|               . |\n"
    "|              o .|\n"
    "|             = +o|\n"
    "|        S   . B==|\n"
    "|         . ...*=E|\n"
    "|        o....*.*+|\n"
    "|      +.ooo.=+=..|\n"
    "|     . OO*o==o+o |\n"
)

_RECORDED = [
    _Recorded(
        "ed25519",
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOeeGyXv2mhD6MMCbicZIjNcyR4Rk7cQdS7luotfE4ux",
        "ED25519",
        256,
        "SHA256:367qIy92u+5hb3xu21xpWao/UzXyJN4PqbRNaRWat8c",
        False,
        "+--[ED25519 256]--+\n" + _ED25519_ROWS + "+----[SHA256]-----+",
    ),
    _Recorded(
        "rsa-2048",
        "ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABAQDWch7fF0/dONXvBw8rextyU/a/ilmL/VBdU8V9A7VP9+oR7+Vu/qX9BMOWeMGQO57qQNsMKQsHeXkJqU/o5BIJCgoq2P+SLZ7DaT+SddGNteD/LzPmKP7dI0CBtgxeIllx3cDC2kRUnRfZvcvKtmflHikLk1Pk3+I0UqyWqfxGztIxp9uIKRMfhTPAkiKdM+RWGqlaNocKm6r/Pg33NedkIjRsuIw62xmjuIMEnuUkCwbzzvsbOzE0Ea37aV+vk7u/edzDjncbE54+P5Rzhy8f5QzGq2bZ82w78LdvPb3+U7LjGLmwxpOv02mDfzN3jgiN0o7SBYwoLdENw1nrTXlT",
        "RSA",
        2048,
        "SHA256:3aNFZJenZfmCQNtA4xP27Ei8rq+c1IYXElco8nT9qOE",
        False,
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
    _Recorded(
        "ends-on-start",
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHl7I/LK8q3Atp9axRd6KoEfN9AKGe1wN1B1qxvHJGRu",
        "ED25519",
        256,
        "SHA256:7uIyuk1xeuEju4NYQ25EkyCUAnXXBYQZsii39MZUn+k",
        False,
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
    # A certificate of the `ed25519` key. The type and the size together are too
    # long for the border, which holds the type alone. The fingerprint and the
    # walk are those of the certified key.
    _Recorded(
        "ed25519-cert",
        "ssh-ed25519-cert-v01@openssh.com AAAAIHNzaC1lZDI1NTE5LWNlcnQtdjAxQG9wZW5zc2guY29tAAAAINpMuE6Tv1CuGZ707kZXP8Ux823pn1FOGSnvWrVmdfFtAAAAIOeeGyXv2mhD6MMCbicZIjNcyR4Rk7cQdS7luotfE4uxAAAAAAAAAAAAAAABAAAABnZlY3RvcgAAAAAAAAAAAAAAAP//////////AAAAAAAAAIIAAAAVcGVybWl0LVgxMS1mb3J3YXJkaW5nAAAAAAAAABdwZXJtaXQtYWdlbnQtZm9yd2FyZGluZwAAAAAAAAAWcGVybWl0LXBvcnQtZm9yd2FyZGluZwAAAAAAAAAKcGVybWl0LXB0eQAAAAAAAAAOcGVybWl0LXVzZXItcmMAAAAAAAAAAAAAADMAAAALc3NoLWVkMjU1MTkAAAAgLols4bsj0UQbNKXrwnMEw2+DBXrfabvqAXZJrk52VN0AAABTAAAAC3NzaC1lZDI1NTE5AAAAQEPOrhESK5ZMbKil8tHrrnpCwST5OGFHb5b7Aapqtp4tomDslJWnDr7F2S9RSLyPouYX9q+ZuOXxTzw1AkXAngI=",
        "ED25519-CERT",
        256,
        "SHA256:367qIy92u+5hb3xu21xpWao/UzXyJN4PqbRNaRWat8c",
        True,
        "+-[ED25519-CERT]--+\n" + _ED25519_ROWS + "+----[SHA256]-----+",
    ),
    # The type and the size fill the border text exactly.
    _Recorded(
        "ecdsa-521-cert",
        "ecdsa-sha2-nistp521-cert-v01@openssh.com AAAAKGVjZHNhLXNoYTItbmlzdHA1MjEtY2VydC12MDFAb3BlbnNzaC5jb20AAAAgiQNuHunpTNYTZWLAT5uAgxj3hNVymgmv6Uo4I5Cyqf8AAAAIbmlzdHA1MjEAAACFBACOHwtGQ944GbYKX1K1EJOUxbfelHKfn5XMSt+YDKB404YKEQZPo0YHnV+i2Mio5eCtDFwlPlhGmfj1bC9io/laAgAVzjCbhQak2Fyqo+gw9hLH1+ACaastYAbYCqtLPD04RUoq0QhbNvbhFwgZEVvD5dgtHUaVXe7DGMnCNplxD/XaXAAAAAAAAAAAAAAAAQAAAAZ2ZWN0b3IAAAAAAAAAAAAAAAD//////////wAAAAAAAACCAAAAFXBlcm1pdC1YMTEtZm9yd2FyZGluZwAAAAAAAAAXcGVybWl0LWFnZW50LWZvcndhcmRpbmcAAAAAAAAAFnBlcm1pdC1wb3J0LWZvcndhcmRpbmcAAAAAAAAACnBlcm1pdC1wdHkAAAAAAAAADnBlcm1pdC11c2VyLXJjAAAAAAAAAAAAAAAzAAAAC3NzaC1lZDI1NTE5AAAAIBApWJl7W/KqVNA9TvnWFssyoOnDzthvG0UmJBvVnULHAAAAUwAAAAtzc2gtZWQyNTUxOQAAAECvUpHLIM4u5QwX4d3cpsAHe5QpfKhMFIXEwvp9OfAs6L7vRRaKIoQgIuGPspRsthHNbFoXkXwg3HF89E+PlCkC",
        "ECDSA-CERT",
        521,
        "SHA256:mBHiwysPQibnOO3Z6JIP35kCTBfZM92N2T5TbEnqwH0",
        True,
        (
            "+[ECDSA-CERT 521]-+\n"
            "|    + o . = o..  |\n"
            "|   = = o.+.o.=   |\n"
            "|.o. = +  o.ooE   |\n"
            "|+* . o +  o+.    |\n"
            "|* * . o S  .o    |\n"
            "|.= B             |\n"
            "|.o+ o            |\n"
            "|o+.. o           |\n"
            "| o+.+            |\n"
            "+----[SHA256]-----+"
        ),
    ),
    # The type alone in its brackets is longer than the border text, which is
    # cut and loses the closing bracket.
    _Recorded(
        "mldsa44-ed25519",
        "ssh-mldsa44-ed25519 AAAAE3NzaC1tbGRzYTQ0LWVkMjU1MTkAAAVAqONYD1Y3gwjlsp0ZA7UpDWBUWvbnBpYlXHenuqVUgng5cEF5xuIleX/R6ZXMNmRnQ8W2m+OiM8pfFRTFFqNmYEWuh/9cyrH+Q4O5/hRpSIGjdE6MsLPN4OWS7Sqp5gwWyb/T/qf13VPjl4LXNhlXxc0km30b2LbWLVPzxT7/HsCVc6SmBrrewsTToxpdlE2kAqrGtQOFY2raaFX0niXQR+m/AFBuI375p6sf84A1nSAgwg5D+LB1KIO5yg8OeO9Ibmqzx8Fr+F5Tak5ARGHY1ImFeHhA0mriCTJgYLP+IhwnYjoFl6IUpyDsKIGAlISUn4zVLTOfJeIOwc38NFRElVgVbU1rPyKPKcvigaHb86QFYSCilPUEU5n9O6Ywgh8S776lXu/nEAYJ/TuThiOZTCPajlaBhYFeA2XfbP+y7I4Bsai9UVlr9WTG/FXaGaokF0UhLp80koEsi5JL0lMMFqHuh99hsk2ODCfydtfMLhHThTiigTD2hycQuudHfIBTdUSR0Lvc5f3Ug4wHCOKy7TPTSsXxTE5c6D+XL7NB6E8qrwa0puqeiRqCDdTP5Ib61VPaC81ChhxELk3++CD/vRiks6HXiCMfOgtl9YKfj/sv6oGTdOAy6RURUh8hIUZECnQdSkeupvpcuKPaOgy/qV00MkfGtvodHfMk40e12LX0USzC/AQV5icPNf3i0B1m6/58aWwaK9/Tsy+2SjEXE2dUbhoywotbChy64/In/+x3z8fRD9/yYCT2FVIAaejk2FUYKxx2Kv4k915mHyRtKWyQmLcPTpffyAspe+aRqnp+yosfX8Y5xFlXDAOrUyX4bI+ei5F/9+9fJs2seKV6fc7XxKs8KOBL72OyvHq/lXkev1FL2LlqNmC5IosttC4MaZYcwj1J80nfgZh3arKk9MYrHIdBVmJ0OMaSbUQBlHywxu3Kq+II1eVNmQ+FCy8h20JPTA6aAks/noilBEIe147eUwXRhJHClRZ6Bc2vhvcO+h4Nlb4cnv7o09/wRpiAnCi20B+qcroVyD7DuWhEUuPpkMAWAR1xKgGBgLbwmUCkFmAQEToxmCxadvccZAgGDPZXF31bZY7hiOgiAPBHjeKK5bus9274jIQbV6VWGs7BmvtUuxA8LmnuZmwOpI3SCRS/t94HwKxkgW8mMrkSAzcDfWrqUTJ730giq3ogYMcfs1A7IFpwpRs/xNodvNiNfCaM355LBX7JH7BuO0bPyrVQCbLJK23Vkz2vZBlTL8PmSacJnAIPMUwlyaNF6VNAzGnN0TqWSMGQOU1SQflgCtOVwCv/1/ZV53i5WzpxripFCY/hKVPFRfl4d6RevosfCF252FjKk3ICyMCi2BKG0fkea3U+k66x6rH015uUgHUnAmeMlEv4zpFZAAXMi1/9j/f6prWpsYyDdrX+3l2oj/U7GHGCTCfDzSUBuhl1bxxS1SJ3La9lMGnSXOLpTsi0TxZhjo7b2jwVV+9MIneyJKSlVEcymfIaQ4UqAE3hnpI4Xg9Q7QR5GIkqKyzLywz3fS7c/rn9h9AQlNI2P645+w8uXLcXo9gseFemM7GHY07pSzLqOCmwdVe8dc+b+6mBS4UkCa/JIDj7yIduNAwqi5DNzm7OM1THMhDEHHkN8wb9aKQaZQ7ucPMMoRZ5jrs2TBFCCyl/RZ0Ef7GhNGnncMx5h/B7pUKlXu35IX7BBxPOwBKLbw27AfnTAAd6z3nKvWBeEpgmE+dfJmqpDMnDxSvt5pbvGJdRBYp0jknSlJU8yjsBEs7oVKiXnxeHGP9r",
        "MLDSA44-ED25519",
        512,
        "SHA256:bJqFSn6bZqWq5DdeS12YapuAYbeCQl2KPNRH/JOPjrQ",
        False,
        (
            "+[MLDSA44-ED25519-+\n"
            "|    ..           |\n"
            "|  . ..           |\n"
            "| . . o. .        |\n"
            "|o o +  * o       |\n"
            "| =ooo . S .      |\n"
            "|.o.* + O.o       |\n"
            "|o + * %o.        |\n"
            "|.o .oE+B         |\n"
            "|  o+o=*          |\n"
            "+----[SHA256]-----+"
        ),
    ),
]

_SEQ16 = bytes(range(16))

# (name, digest, key type, key size, hash label): border texts that
# `ssh-keygen` was not observed to write.
_REFERENCE = [
    # One character more than fills the border text is still written with its
    # size, and is cut.
    ("title-17", _SEQ16, "ED25519-SK", 4096, "SHA256"),
    # One more again leaves the type alone.
    ("title-18", _SEQ16, "ED25519-SK", 16384, "SHA256"),
    ("bits-zero", _SEQ16, "NONE", 0, "SHA256"),
    ("bits-largest", _SEQ16, "RSA", 4294967295, "SHA256"),
    ("hash-cut", _SEQ16, "ED25519", 256, "SHA512/256-LONGER"),
    ("hash-empty", _SEQ16, "ED25519", 256, ""),
    ("empty-digest", b"", "ED25519", 256, "SHA256"),
]


def _write(name: str, case: dict[str, object]) -> None:
    (VECTORS_DIR / f"{name}.json").write_text(
        json.dumps(case, indent=2, sort_keys=True, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )


def _digest(case: _Recorded) -> bytes:
    """The digest of the recorded fingerprint, checked against the key blob."""
    scheme, _, text = case.fingerprint.partition(":")
    if scheme != "SHA256":
        raise SystemExit(f"{case.name}: the fingerprint is not SHA-256")
    digest = base64.b64decode(text + "=" * (-len(text) % 4))
    blob = base64.b64decode(case.public_key.split()[1])
    if not case.certificate and hashlib.sha256(blob).digest() != digest:
        raise SystemExit(f"{case.name}: the fingerprint is not that of the key")
    return digest


def main() -> None:
    VECTORS_DIR.mkdir(parents=True, exist_ok=True)
    for stale in VECTORS_DIR.glob("*.json"):
        stale.unlink()
    for case in _RECORDED:
        digest = _digest(case)
        art = ssh_randomart(digest, case.key_type, case.key_bits, "SHA256")
        if art != case.art:
            raise SystemExit(f"{case.name}: the reference does not reproduce the recorded output")
        _write(
            case.name,
            {
                "art": art,
                "command": _COMMAND,
                "digest": digest.hex(),
                "fingerprint": case.fingerprint,
                "hash_label": "SHA256",
                "key_bits": case.key_bits,
                "key_type": case.key_type,
                "public_key": case.public_key,
            },
        )
    for name, digest, key_type, key_bits, hash_label in _REFERENCE:
        _write(
            name,
            {
                "art": ssh_randomart(digest, key_type, key_bits, hash_label),
                "command": "",
                "digest": digest.hex(),
                "fingerprint": "",
                "hash_label": hash_label,
                "key_bits": key_bits,
                "key_type": key_type,
                "public_key": "",
            },
        )
    count = len(_RECORDED) + len(_REFERENCE)
    print(f"{count} ssh-randomart vectors written to {VECTORS_DIR}")


if __name__ == "__main__":
    main()
