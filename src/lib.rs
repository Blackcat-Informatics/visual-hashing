// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Human-friendly **visual fingerprints** for keys, checksums, and any byte
//! string you need a human to compare out-of-band.
//!
//! Two text renderings, both pure functions of the input bytes:
//!
//! - [`emojihash`] / [`emojihash_labels`] — a BLAKE3-XOF digest sliced into
//!   6-bit symbols indexing a fixed, nameable 64-emoji alphabet. Short, glanceable,
//!   and speakable ("peach scorpion coconut …").
//! - [`randomart`] — a "Drunken Bishop" ASCII-art grid, using the walk and the
//!   character ramp of `ssh-keygen -lv`.
//!   [`SshRandomart`] is the same walk in the exact frame of `ssh-keygen`, for
//!   comparing with its output.
//!
//! A third, [`Mosaic`], draws a 32-byte digest as an 8 by 8 grid of black and
//! white shapes in SVG, for surfaces that show pictures.
//!
//! [`DigestQr`] is not a fingerprint for the eye: it encodes a 32-byte digest
//! as a standard QR code, so that a scanner recovers every bit and
//! [`DigestQr::parse_payload`] returns the digest for an exact comparison.
//!
//! ```
//! use visual_hashing::{emojihash, emojihash_labels, randomart};
//!
//! let key = b"\x00\x01\x02\x03";
//! assert_eq!(emojihash(key, 6), "🍑 🦂 🥥 🦉 🐌 🦀");
//! assert_eq!(emojihash_labels(key, 6), "peach scorpion coconut owl snail crab");
//! assert!(randomart(key, "ED25519").starts_with("+--[ED25519       ]+\n"));
//! ```
//!
//! [`EmojiHash`] and [`Randomart`] are the same renderings as fixed-size values
//! that implement [`Display`](core::fmt::Display), for use without heap
//! allocation. [`EmojiHash`] also parses a fingerprint that a person typed or
//! read back, to compare with the fingerprint of the bytes it should describe:
//!
//! ```
//! use visual_hashing::EmojiHash;
//!
//! let heard: EmojiHash = "peach scorpion coconut owl snail crab".parse()?;
//! assert_eq!(heard, EmojiHash::new(b"\x00\x01\x02\x03", 6)?);
//! # Ok::<(), Box<dyn core::error::Error>>(())
//! ```
//!
//! Every rendering is byte-for-byte deterministic and gated by a frozen
//! conformance corpus, so independent implementations agree exactly.
//!
//! The crate has **no runtime dependencies** and works on `no_std` targets and
//! wasm. It links `alloc` for the functions that return a `String` or a `Vec`,
//! so a `no_std` program that uses it provides a global allocator. The
//! fixed-size values do not allocate.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

#[cfg(test)]
extern crate std;

mod blake3;
mod emojihash;
mod mosaic;
mod qr;
mod randomart;
mod xml;

pub use emojihash::{
    emoji_indices, emojihash, emojihash_labels, EmojiHash, EmojiLabels, EmojiPairs, LengthError,
    ParseError, ALPHABET_SIZE, DEFAULT_LENGTH, EMOJI, LABELS,
};
pub use mosaic::{Glyph, Mosaic, MosaicSvg};
pub use qr::{DigestQr, DigestQrSvg, PayloadError};
pub use randomart::{
    randomart, LabelError, LabelField, LabelledRandomart, Randomart, SshRandomart,
};

/// Runs the README's examples as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
