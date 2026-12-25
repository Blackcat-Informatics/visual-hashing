<!--
SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0
-->
# visual-hashing

[![crates.io](https://img.shields.io/crates/v/visual-hashing.svg)](https://crates.io/crates/visual-hashing)
[![docs.rs](https://docs.rs/visual-hashing/badge.svg)](https://docs.rs/visual-hashing)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0%20OR%20MulanPSL--2.0-blue.svg)](#license)

**Human-friendly visual fingerprints** for keys, checksums, and any byte string you
need a person to compare out-of-band — the *"is this the right key?"* glance.

Comparing 64 hex characters by eye is error-prone and nobody actually does it.
`visual-hashing` renders the same bytes in ways a human can *actually* check:

- **emojihash** — a BLAKE3-XOF digest sliced into 6-bit symbols indexing a fixed,
  nameable 64-emoji alphabet. Short, glanceable, and *speakable* (`pig duck monkey …`),
  so two people can verify a fingerprint over the phone.
- **randomart** — a "Drunken Bishop" ASCII-art grid, drawn with the walk and the
  character ramp of `ssh-keygen -lv`.

For a surface that shows pictures there is a third rendering:

- **mosaic** — a 32-byte digest drawn as an 8×8 grid of black and white shapes in
  SVG. It needs no font and no colour, so it does not depend on the platform.

All three are pure, deterministic, byte-for-byte stable functions of the input. An emoji
fingerprint that a person typed or read back can be parsed and compared with the
fingerprint of the bytes it should describe.

## What it looks like

Given a 32-byte Ed25519 public key, `visual-hashing` renders:

```text
emojihash   🐷 🦆 🐵 🦋 🍎 🍐 🦊 🐸 🐟 🍒 🍎
  (spoken)  pig duck monkey butterfly apple pear fox frog fish cherries apple

randomart   +--[ED25519 256   ]+
            |      =  .o .    |
            |     = +   o . ..|
            |      * . .   .o+|
            |     . + o     +*|
            |    . o S   . +.=|
            |     o     . . BE|
            |          .   = O|
            |           . o X=|
            |           .*+@O=|
            +----------------+
```

Flip a single bit of the key and the emoji change completely. The randomart follows the
bytes it is given, so draw it from a digest of the key and it changes completely too.

## Install

```bash
cargo add visual-hashing
```

## Usage

```rust
use visual_hashing::{emojihash, emojihash_labels, randomart};

let key: &[u8] = b"\x00\x01\x02\x03"; // any bytes: a public key, a file digest, …

// A short, speakable emoji fingerprint (11 symbols is the conventional length).
assert_eq!(emojihash(key, 11), "🍑 🦂 🥥 🦉 🐌 🦀 🌽 🐳 🐻 🍒 🐶");
// The same symbols, named.
assert_eq!(
    emojihash_labels(key, 11),
    "peach scorpion coconut owl snail crab corn whale bear cherries dog",
);

// A bigger ASCII-art fingerprint; the label only annotates the header.
assert_eq!(
    randomart(key, "ED25519 256"),
    "\
+--[ED25519 256   ]+
|E ..o.           |
| o   .           |
|      .          |
|       .         |
|        S        |
|                 |
|                 |
|                 |
|                 |
+----------------+",
);
```

Every Rust example in this file runs as a test, so the output it asserts is the real
output.

### Checking a fingerprint

`EmojiHash` is the same fingerprint as a value. It parses what a person typed or read
back, as emoji or as names. Compare the result with the fingerprint computed at the
length your check requires:

```rust
use visual_hashing::{EmojiHash, ParseError, DEFAULT_LENGTH};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let key: &[u8] = b"\x00\x01\x02\x03";
    let shown = EmojiHash::new(key, DEFAULT_LENGTH)?;

    // Read back over the phone and typed in by the other party.
    let heard: EmojiHash =
        "Peach, scorpion, coconut, owl, snail, crab, corn, whale, bear, cherries, dog".parse()?;
    assert_eq!(heard, shown);
    assert_ne!(heard, EmojiHash::new(b"some other key", DEFAULT_LENGTH)?);

    // Emoji parse too, with or without separators.
    let pasted: EmojiHash = "🍑🦂🥥🦉🐌🦀🌽🐳🐻🍒🐶".parse()?;
    assert_eq!(pasted, shown);

    // Equality covers the length: a correct but shorter fingerprint checks
    // fewer bits and is refused.
    let short: EmojiHash = "peach scorpion".parse()?;
    assert_ne!(short, shown);

    // Text that is not in the alphabet is an error that says where it is.
    assert_eq!(
        "peach walrus".parse::<EmojiHash>(),
        Err(ParseError::UnknownSymbol { at: 6 }),
    );
    Ok(())
}
```

Parsing ignores letter case, repeated whitespace, commas and emoji variation
selectors, and accepts a hyphenated name as two words (`tropical fish`). Emoji and
names may not be mixed in one fingerprint.

### Without heap allocation

`EmojiHash` and `Randomart` are fixed-size values that implement `Display`, so they
write straight into a formatter, a log macro or any `core::fmt::Write` sink:

```rust
use visual_hashing::{EmojiHash, LengthError, Randomart};

fn main() -> Result<(), LengthError> {
    let key: &[u8] = b"\x00\x01\x02\x03";
    let hash = EmojiHash::new(key, 4)?;
    assert_eq!(format!("{hash}"), "🍑 🦂 🥥 🦉");
    assert_eq!(format!("{}", hash.labels()), "peach scorpion coconut owl");
    assert_eq!(
        format!("{}", hash.paired()),
        "🍑 peach, 🦂 scorpion, 🥥 coconut, 🦉 owl",
    );

    let art = Randomart::new(key);
    let labelled = format!("{}", art.labelled("ED25519 256"));
    assert_eq!(labelled.lines().next(), Some("+--[ED25519 256   ]+"));
    assert_eq!(format!("{art}").lines().count(), 11);
    Ok(())
}
```

### Mosaic

`Mosaic` draws a 32-byte digest as a picture. Pass the digest bytes themselves: a
caller that holds an identity as words, a prefix or hexadecimal text resolves it to
the bytes first, because another spelling draws an unrelated picture.

```rust
use visual_hashing::{Glyph, Mosaic};

let digest = [0u8; 32];
let mosaic = Mosaic::from_digest(&digest);

// The picture as SVG text, with the exact identity attached as its description.
let identity = "0".repeat(64);
let svg = mosaic.svg().described(&identity).to_string();
assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 96 96\""));
assert!(svg.contains(&format!("<desc>{identity}</desc>")));

// A caller with its own BLAKE3 derives the 16 symbol bytes and draws those.
assert_eq!(Mosaic::from_symbols(*mosaic.symbols()), mosaic);

// Each cell is one of four glyphs.
assert!(matches!(
    mosaic.glyph(0, 0),
    Some(Glyph::Empty | Glyph::Solid | Glyph::LeftHalf | Glyph::TopHalf)
));
```

The SVG sets no size; the page that embeds it does. Show it at 80 pixels square or
larger, and prefer a multiple of 24 pixels such as 96 or 120, where every half cell
has the same whole number of pixels. A half cell is 4 of the picture's 96 units: 2
pixels at 48, under 3 at 64, between 3 and 4 at 80, and 5 at 120.

Embed the SVG as an image (an `img` element or a data URL) where the page's
stylesheet must not reach it. Inline in a page, a rule such as
`svg path { fill: currentColor }` recolours the shapes.

`python/scripts/mosaic_sheet.py` writes a comparison sheet: six pairs of unrelated
digests and six pairs that differ in one bit, at 48, 64, 80 and 120 pixels, on a light
and on a dark page. The picture is black and white, so a grayscale display shows it
unchanged. The sheet was read as screenshots from Chromium at one device pixel per
CSS pixel:

- Every pair differs visibly at every size, on both pages. A pair that differs in
  one bit looks as different as an unrelated pair.
- At 120 pixels each cell and half cell can be picked out. At 80 pixels half cells
  are still told from whole cells. At 64 and at 48 pixels a half cell is too small to
  tell from its neighbours, and only the overall pattern can be compared.
- On the dark page each picture keeps its white ground, quiet zone and orientation
  bar.
- Beside each pair, six emoji of the same digests are at least as easy to compare.

These are readings of a rendering, not a study of people comparing fingerprints.

A mosaic is an aid to comparison. There are 2^128 distinct pictures, which counts
exact renderings and is not a measure of how reliably a person tells two apart. The
sheet gives no evidence that a mosaic is easier to compare than the emoji. A match by
eye does not prove that two identities are equal: compare the full digests.

### Choosing a length

Each symbol carries six bits. A person compares a short fingerprint more reliably, and
a long one is harder to forge, so choose the shortest length that covers the threat.

| Symbols | Bits | Use |
| --- | --- | --- |
| 4 | 24 | Telling a few known items apart. Not a defence against a forger. |
| 6 | 36 | A chip in a tight interface, against accidental mix-ups. |
| 11 (`DEFAULT_LENGTH`) | 66 | A key-verification prompt. |
| 43 | 258 | The whole of a 256-bit digest. |

These are counts of distinct fingerprints. A person who compares only the first and
last few symbols gets the strength of those symbols alone.

## Why

A fingerprint only helps if a human can read it back, so the emoji alphabet favours
common animals and then familiar foods over abstract, confusable symbols (no
`🜲`/`⊕`/`◈`). Because every rendering is **byte-for-byte deterministic** and pinned
by a frozen conformance corpus, independent implementations — in any language — agree
exactly. That matters when the *same* key fingerprint must look identical on a CLI, in
a server log, and in a mobile app, so a user can compare across all three.

## API

| Function | Returns |
| --- | --- |
| `emojihash(data, length)` | `length` space-joined emoji digits |
| `emojihash_labels(data, length)` | the same digits as space-joined names |
| `emoji_indices(data, length)` | the raw `0..64` symbol indices |
| `randomart(data, label)` | a 17×9 drunken-bishop grid; `label` annotates the header (`""` for none) |

The three emoji functions treat a `length` of zero as one.

| Type | Purpose |
| --- | --- |
| `EmojiHash` | an emoji fingerprint of 1 to 64 symbols: `new`, `Display`, `labels()`, `paired()`, `indices()`, `bits()`, equality, and `FromStr` for parsing |
| `Randomart` | the 17×9 grid: `new`, `Display`, `labelled(label)`, `rows()` |
| `LengthError`, `ParseError` | why a length or a text was refused |
| `Mosaic` | a 32-byte digest as an 8×8 grid of two-bit glyphs: `from_digest`, `from_symbols`, `symbols()`, `glyph(row, column)`, `svg()` |
| `MosaicSvg` | the SVG text of a mosaic: `Display`, `described(text)` |
| `Glyph` | the four cell glyphs: `Empty`, `Solid`, `LeftHalf`, `TopHalf` |

`EMOJI`, `LABELS`, and `ALPHABET_SIZE` expose the 64-entry alphabet directly, in case
you want to render it yourself. `DEFAULT_LENGTH` is the conventional 11 symbols.

## How it works

**emojihash.** BLAKE3 in extendable-output (XOF) mode produces exactly
`ceil(length × 6 / 8)` bytes; those bits are consumed six at a time, most-significant
first, and each 6-bit symbol (`0..64`) selects one entry from the alphabet. Using a XOF
rather than a truncated fixed hash means any `length` is well-defined and a prefix of a
longer fingerprint is *not* a shorter one (the whole digest shifts).

**randomart.** A bishop starts in the centre of a 17×9 grid and makes four diagonal
moves per input byte (two bits each), incrementing a visit counter on every square it
lands on. Counts render through the OpenSSH character ramp `" .o+=*BOX@%&#/^"` (a leading
space for unvisited cells); the start and end squares are marked `S` and `E`.

The walk and the ramp are those of OpenSSH. Three things differ from `ssh-keygen -lv`,
so the two outputs are not comparable:

- **The input.** `ssh-keygen` walks a digest of the key. This crate walks the bytes it
  is given. Four moves per byte fill a 17×9 grid quickly, so pass a digest of at most
  32 bytes; a longer input stops being distinctive.
- **The frame.** It is this crate's own and is not rectangular. A body row is 19
  columns, the footer and the unlabelled header are 18, and a labelled header is 20.
  The label is written as given, padded to 14 characters. It is not checked, escaped
  or truncated: a longer label widens the header, and a label holding a newline breaks
  the art. Pass a single line of at most 14 characters from a trusted source.

- **A walk that ends where it began.** This crate marks that square `S`;
  `ssh-keygen` marks it `E`.

All three are part of the frozen output and stay as they are.

**mosaic.** The symbols are the first 16 bytes of the BLAKE3 extendable output of
the domain `visual-hashing/mosaic/1` and a zero byte, followed by the 32 digest
bytes. The domain separates the scheme from emojihash. Those 128 bits are 64 two-bit
symbols, most-significant bits first, placed row by row from the top left of an 8×8
grid. Nothing is mirrored and no bit is dropped. Symbol 0 is a white cell, 1 a black
cell, 2 a cell whose left half is black and 3 a cell whose top half is black.

The picture is 96 units square. Each cell is 8 units, and the grid starts 16 units
from the top and left edges. A black bar 30 units long and 6 high sits 6 units from
the top and left edges, outside the grid. It carries no digest bit and marks the
orientation: a rotated or mirrored picture shows the bar in another place. The
background is an explicit white square, so the picture keeps its quiet zone on a dark
page. The SVG uses no font, stylesheet, script or other resource.

All black shapes are one path. For a grid of 64 black cells the path is 896 bytes,
and the same cells as one `rect` element each are 2688 bytes; a whole document
without a description is between 221 and 1117 bytes.

`cargo run --release --locked --manifest-path measure/Cargo.toml` measures the cost.
On a loaded development host, three runs gave these means:

| Step | Mosaic | emojihash, 11 symbols | randomart |
| --- | --- | --- | --- |
| Derive the value | 186 to 230 ns | 219 to 406 ns | 336 to 408 ns |
| Write the text from a held value | 1209 to 1691 ns | 75 to 95 ns | 491 to 586 ns |

The mosaic module uses only `core`: deriving the symbols and writing the SVG call no
allocator. The only allocations are those of the sink. The measurement counts the
growths of a `String` sink: writing the SVG into an empty `String` grows it 4 times,
and into a `String` with room, or into a buffer on the stack, 0 times. Writing the
emoji text into an empty `String` grows it 4 times and the randomart text 5 times.

## Stability

The mosaic's domain, symbol order, glyph assignment, geometry and SVG text are pinned
by vectors like the other renderings, and join the wire contract in the first release
that ships them.

The 64-emoji alphabet and the randomart character ramp are a **wire contract**, and as
of `1.0` that contract is binding: they will not change, because a fingerprint that
renders differently across versions is worse than useless. A change to either would be
a new crate, not a new major version — anything already printed in a log, a CLI banner
or a user's notes has to keep meaning what it meant.

The API is frozen on the same terms: an existing item keeps its signature and its
output. New items and new, separately named renderings are additions and arrive in
minor versions. Vectors under `vectors/` pin every rendering byte-for-byte, and CI
fails on any drift.

**No dependencies.** Not a short list — none. The crate carries its own one-shot
BLAKE3 (`src/blake3.rs`), so there is no build script, no C compiler and nothing
transitive to audit in a crate you are embedding next to key material. It is
`#![forbid(unsafe_code)]`, `no_std` + `alloc`, does no I/O, and builds for
`wasm32` and bare-metal targets unchanged. `EmojiHash` and `Randomart` do not
allocate; only the functions that return a `String` or a `Vec` do. The crate links
`alloc` for those, so a `no_std` program provides a global allocator.

That implementation is not taken on trust: the upstream
[`blake3`](https://crates.io/crates/blake3) crate is kept as a *dev*-dependency
purely as an oracle, and `tests/blake3_equivalence.rs` diffs the two across every
block, chunk and subtree boundary on each CI run. Published known-answer vectors
are pinned separately, so agreement is checked against a fixed external answer
too. Being portable rather than SIMD, it is built for auditability over
throughput — the right trade for fingerprinting keys and checksums.

## Provenance

`visual-hashing` was factored out of
[`gmeow-gts`](https://github.com/Blackcat-Informatics/gmeow-gts), where the same
fingerprints identify embedded transport keys. This standalone repository is now
the canonical source for the Rust crate. Its conformance corpus is generated by a
Python reference implementation and kept in `vectors/`, so renderings are
portable beyond Rust.

## License

Licensed under any one of
[MIT](https://github.com/Blackcat-Informatics/visual-hashing/blob/main/LICENSE-MIT),
[Apache-2.0](https://github.com/Blackcat-Informatics/visual-hashing/blob/main/LICENSE-APACHE), or
[MulanPSL-2.0](https://github.com/Blackcat-Informatics/visual-hashing/blob/main/LICENSE-MULAN),
at your option — pick one and comply with that one.

Note that MulanPSL-2.0 is published in Chinese and English, and that **its §6
makes the Chinese version controlling** where the two diverge. See
[LICENSING.md](https://github.com/Blackcat-Informatics/visual-hashing/blob/main/LICENSING.md)
for what differs between the three and for the vector and third-party
provenance — it includes a 中文说明 summarising the grant in Chinese.

© Blackcat Informatics® Inc.
