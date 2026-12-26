<!--
SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0
-->
## Summary

- what changed
- why it changed

## Validation

- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --locked --workspace`
- [ ] `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`
- [ ] `cargo build --lib --target wasm32-unknown-unknown`
- [ ] `cargo build --lib --target thumbv7em-none-eabihf`
- [ ] `cargo build -p visual-hashing-wasm --release --target wasm32-unknown-unknown`
- [ ] `node --test wasm/test/vectors.test.mjs`
- [ ] `cargo deny --workspace check`
- [ ] `python3 scripts/check-licenses.py`
- [ ] `cargo publish --locked --dry-run`
