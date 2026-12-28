<!--
SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0
-->
# Changelog

All notable changes to `visual-hashing` are recorded here.

## [Unreleased]

## [1.1.0] - 2026-12-28

### Added

- `visual-hashing-wasm` in `wasm/`: the renderings and the fingerprint check as
  a WebAssembly module with a JavaScript wrapper and its type declarations.
  The exports are written by hand over the module's memory, the package
  depends on the library alone, and a test runs every vector through the built
  module. It is not published to a package registry.
- `SPEC.md`, a specification of the emoji fingerprint, its parsing and the
  randomart renderings for implementations in other languages, with the
  alphabet as a table of index, code point, emoji and label, and the shape of
  the vector files. No output changes.

- `visual-hash`, a command-line tool in the second package
  `visual-hashing-cli`. It prints the emoji, label, pair and randomart forms
  and a JSON object for a file, standard input or hexadecimal bytes, and its
  `verify` subcommand checks a fingerprint with the exit statuses 0 for a
  match, 1 for a mismatch and 2 for text that does not parse. The library is
  unchanged and keeps no dependency.

- An accessibility section in the README: the 25 symbols whose Unicode
  character name differs from the label, and the form to compare by ear and
  at small sizes.

- `SshRandomart`, the randomart that `ssh-keygen -lv` prints, byte for byte:
  the OpenSSH frame with the key type and size above and a hash label below,
  and `E` where a walk ends on its start square. A label that is not printable
  ASCII is refused with a `LabelError`, which names the label as a
  `LabelField`. Vectors under `vectors/ssh-randomart` hold recorded
  `ssh-keygen` output. `randomart` and `Randomart` keep their output.

- More frozen vectors, for implementations in other languages. emojihash
  gains lengths 0, 1, 6, 43 and 65 and an input longer than one BLAKE3 chunk.
  randomart gains a walk that passes the top of the character ramp, a walk
  that ends on its start square, and labels of 14 and of 15 characters. No
  existing vector changes.

- `DigestQr`, a 32-byte digest as a standard QR code for an exact check by a
  scanner. The payload is `B3ID`, a version byte and the digest; the symbol is
  version 4 at level Q in byte mode with the standard mask of lowest penalty.
  `DigestQr::parse_payload` returns the digest of scanned bytes or a
  `PayloadError` that names a wrong magic, an unsupported version or a wrong
  length. `DigestQrSvg` writes the symbol with its quiet zone, an optional pixel
  scale and optional caption lines. Vectors under `vectors/qr`, `vectors/qr-svg`
  and `vectors/qr-payload` pin it, and the example `qr_card` draws a card and
  checks a scan.

- `Mosaic`, a monochrome shape-mosaic fingerprint. It draws a 32-byte digest as
  an 8 by 8 grid of two-bit glyphs under its own hash domain, and writes
  deterministic SVG that uses no font, colour or outside resource. `Glyph` and
  `MosaicSvg` accompany it, and vectors under `vectors/mosaic` and
  `vectors/mosaic-symbols` pin it.

- `EmojiHash`, an emoji fingerprint of 1 to 64 symbols as a fixed-size value. It
  is built and written without heap allocation, implements `Display`, and gives
  the name form with `labels()` and emoji-and-name pairs with `paired()`.
- Checking. `EmojiHash` implements `FromStr` for a fingerprint written as emoji
  or as names, to compare with the fingerprint computed from the bytes it
  should describe. Equality covers the length. Parsing ignores letter case, commas, repeated whitespace and emoji
  variation selectors, and accepts a hyphenated name as two words. A refusal is
  a `ParseError` that gives the reason.
- `Randomart`, the drunken-bishop grid as a fixed-size value with `Display`,
  `labelled(label)` and `rows()`.
- `DEFAULT_LENGTH`, the conventional 11 symbols.

### Fixed

- Documents and comments that the code contradicts. The README said a shorter
  fingerprint is not the beginning of a longer one; it is. `CONTRIBUTING.md`
  told a contributor to regenerate vectors on a behavior change; existing
  vectors never change. The README sample at the top names its input and is
  asserted by a test. The licence notes, the issue and pull request templates
  and the package description name what the repository holds. No output
  changes.

- `randomart` no longer overflows a visit counter on an input above 1 GiB,
  where a debug build panicked and a release build drew a wrapped count. The
  count saturates, as it does in the Python reference. No smaller input is
  affected.

### Changed

- Rustdoc states each item's contract, and the examples in rustdoc and in the
  README assert their output and run as tests. The crate-level example showed
  output the functions do not produce.
- The README describes the randomart frame as it is drawn and states how the
  output differs from `ssh-keygen -lv`.
- The stability statement says that new items and new named renderings are
  additions.
- The minimum supported Rust version is 1.101.0.
- Updated six transitive development dependencies used by the upstream BLAKE3
  conformance tests.

## [1.0.0] - 2026-09-17

### Added

- **A third licence option: `MulanPSL-2.0`.** The crate is now offered under
  `MIT OR Apache-2.0 OR MulanPSL-2.0` — pick any one. Note that MulanPSL-2.0 is
  bilingual and its §6 makes the Chinese text controlling where the versions
  diverge; `LICENSING.md` covers what else differs between the three. The
  pinned bilingual text ships as `LICENSE-MULAN`, digest-verified in CI.
- `no_std` support. The library needs only `alloc` and builds for bare-metal
  targets (CI proves it on `thumbv7em-none-eabihf`) as well as `wasm32`.
- `scripts/check-licenses.py` and `deny.toml`, which turn this project's
  licensing and dependency claims into CI gates rather than assertions.

### Removed

- **Every runtime dependency.** `blake3` was the last one, and with it went a
  build script, a C-compiler requirement and nine transitive crates. The crate
  now carries the part of BLAKE3 it needs in `src/blake3.rs` — unkeyed,
  one-shot, extendable output, `#![forbid(unsafe_code)]`.

  Output is unchanged: the frozen conformance vectors pass byte-for-byte, and
  `tests/blake3_equivalence.rs` diffs the implementation against the upstream
  `blake3` crate (now a dev-only oracle) across every block, chunk and subtree
  boundary on each CI run.

  Being portable rather than SIMD, it favours auditability over throughput. If
  you hash large inputs in bulk, hash them with `blake3` directly and pass the
  digest in.

- The `serde_json` dev-dependency, replaced by a strict reader for the
  generated vector format.

### Stability

`1.0` makes the wire contract binding. The 64-emoji alphabet, the randomart
character ramp and the public API will not change: a fingerprint already
printed in a log, a CLI banner or a user's notes has to keep meaning what it
meant, so a change to either rendering would be a new crate rather than a new
major version.

### Note for existing users

`0.1.3 → 1.0.0` is a semver-incompatible jump, so a `visual-hashing = "0.1.3"`
requirement will **not** pick this up — for a `0.x` crate the minor slot is the
breaking one, giving `>=0.1.3, <0.2.0`. Update the requirement to
`visual-hashing = "1"` deliberately.

Nothing about the output changed: the public API is identical and every
rendering is byte-for-byte the same, as the frozen vectors demonstrate. What
changed is the shape of the crate around it — no runtime dependencies, no build
script, `no_std`, and a third licence option.

## [0.1.3] - 2026-06-22

### Changed

- Moved the canonical source repository to
  `https://github.com/Blackcat-Informatics/visual-hashing`.
- Included the emojihash and randomart conformance vectors in the source
  repository and package tests, so fresh checkouts run strict corpus checks.
- Added standalone CI, release automation, citation metadata, and project
  support files for crate-only maintenance.

## [0.1.2] - 2026-06-19

### Changed

- Last monorepo-published release from `Blackcat-Informatics/gmeow-gts`.
