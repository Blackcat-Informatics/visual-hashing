<!--
SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0
-->
# Contributing to visual-hashing

Thanks for your interest in `visual-hashing`.

This repository contains the Rust library crate, the conformance vectors that
pin its emojihash, randomart, mosaic and QR output, and the command-line tool
`visual-hash` in `cli/`. An existing rendering keeps its output: its vectors
do not change, and the Rust implementation stays byte-for-byte equal to them.
A change to what a rendering draws is a new, separately named rendering with
its own vector directory.

Useful local checks:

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
cargo package --locked --list
cargo publish --locked --dry-run
```

The library must keep **zero runtime dependencies** — that claim is in the
README and is the reason the dependency licence surface stays small, so
`scripts/check-licenses.py` fails the build if one appears. `src/blake3.rs`
exists for the same reason; if you change it, `tests/blake3_equivalence.rs`
must still agree with the upstream `blake3` crate, and the frozen vectors must
still pass byte-for-byte.

`measure/` holds a measurement of rendering cost and output size. It is not a
test and no gate builds it; run it by name when a number is wanted:

```bash
cargo run --release --locked --manifest-path measure/Cargo.toml
```

The vector scripts live under `python/scripts/`. Run a script to add vectors or
a new directory, then review the JSON diff: no existing vector file may change.

`python/scripts/check_qr.py` compares the QR symbols with outside encoders and
decoders. No gate runs it, because it needs programs the crate does not: run it
after a change to `src/qr.rs`, as its header describes, and record what it prints.

## Contributor License Agreement

Contributions are accepted under the Blackcat Informatics® Inc. Individual
Contributor License Agreement:
https://gist.github.com/paudley/9dc0e45e79ad668b4c74b6c55a93e710

CLA Assistant asks for your signature on your first pull request. One
signature covers every Blackcat Informatics® repository that refers to it.

Contributors are responsible for the provenance and licensing of everything they
submit, regardless of the tools, methods or assistance used in its creation.

## Licence of contributions

Contributions are accepted under **MIT OR Apache-2.0 OR MulanPSL-2.0**. By
contributing, you agree that your contribution may be distributed under any of
the three. See [LICENSING.md](LICENSING.md) for what the three grants differ on
— in particular that MulanPSL-2.0 is bilingual and its Chinese text prevails.
