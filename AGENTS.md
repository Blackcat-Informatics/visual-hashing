<!--
SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0
-->
# Instructions for coding agents

## Purpose

`visual-hashing` is a Rust library crate. It renders bytes in forms that a person or a
scanner can compare: an emoji fingerprint (`src/emojihash.rs`), a randomart grid
(`src/randomart.rs`), a shape mosaic (`src/mosaic.rs`) and a QR code of a digest
(`src/qr.rs`). `src/blake3.rs` is the crate's own one-shot BLAKE3.

`cli/` is a second package, `visual-hashing-cli`, with the binary
`visual-hash`. It prints and checks fingerprints from a shell and uses the
library and the standard library only.

`wasm/` is a third package, `visual-hashing-wasm`. `wasm/src/lib.rs` exports
the renderings and the fingerprint check from a WebAssembly module, and
`wasm/js/visual-hashing.mjs` wraps those exports for JavaScript, with its types
in `wasm/js/visual-hashing.d.mts`. `wasm/test/vectors.test.mjs` runs every vector
through the built module.

[README.md](README.md) states the contract of each rendering.
[SPEC.md](SPEC.md) states the emoji fingerprint and the randomart renderings for
an implementation in another language; a test holds its alphabet table to the
code.
[CONTRIBUTING.md](CONTRIBUTING.md) states how to contribute, and
[LICENSING.md](LICENSING.md) the licence terms.

## Invariants

- **Frozen output.** An existing public item keeps its signature and its output,
  byte for byte. The vectors under `vectors/` pin every rendering, and
  `tests/conformance.rs` fails on any difference. The paired form of the emoji
  fingerprint has no vector; the tests check it.
- **No runtime dependency.** `[dependencies]` in `Cargo.toml` stays empty, and
  `cli/Cargo.toml` and `wasm/Cargo.toml` name the library alone.
  `scripts/check-licenses.py` fails if a dependency appears. The
  `thin-rust-blake3` crate is the test oracle in `tests/blake3_equivalence.rs`
  and is a development dependency.
- **No unsafe code.** The crate is `#![forbid(unsafe_code)]`. The WebAssembly
  module holds no `unsafe` block either: it allows the lint only for the
  attribute that names an export.
- **`no_std` with `alloc`.** The library does no input or output and builds for
  the WebAssembly and bare-metal targets that the checks below name. The
  fixed-size values are built and written without heap allocation.
- **Generated vectors.** The scripts under `python/scripts/` write the files
  under `vectors/` from the Python reference
  `python/scripts/reference_visual_hashing.py`. Do not edit a vector by hand.
- **One licence expression.** Every file except the licence texts carries
  `SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0`, in its own
  header or through `REUSE.toml`. `scripts/check-licenses.py` checks this.

## Checks

Run the checks that cover what you changed. These are the checks of
`.github/workflows/ci.yml`. `CONTRIBUTING.md` lists the same commands and one
more, which prints the file list of the package:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --locked --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
cargo build --lib --target wasm32-unknown-unknown
cargo build --lib --target thumbv7em-none-eabihf
cargo build -p visual-hashing-wasm --release --target wasm32-unknown-unknown
node --test wasm/test/vectors.test.mjs
cargo deny --workspace check
python3 scripts/check-licenses.py
cargo publish --locked --dry-run
```

The Rust code blocks of `README.md` run as doctests in `cargo test`, so an
example there must assert its exact output.

## Adding a rendering

A new rendering is a new, separately named item. It does not change a frozen one.

1. Write the rendering in its own module under `src/` and export it from
   `src/lib.rs`. Give it its own hash domain if it hashes.
2. Write the same rendering in `python/scripts/reference_visual_hashing.py`, and
   a generator script beside it that writes a new directory under `vectors/`.
3. Read the new vectors in `tests/conformance.rs`, and add the directory to
   `include` in `Cargo.toml`.
4. Export the rendering from `wasm/src/lib.rs` and `wasm/js/`, and check the
   new directory in `wasm/test/vectors.test.mjs`, which fails on a directory
   it does not know.
5. State the contract in the rustdoc of each public item and in `README.md`, and
   record the addition in `CHANGELOG.md`. Describe the new vector directory in
   `SPEC.md`.

To change what an existing rendering draws, add a new named scheme beside it.

## Text

Documents, comments and commit messages state the current contract in the
present tense. They carry no personal name, no tracker number and no account of
earlier approaches; `CHANGELOG.md` is the place for history.
