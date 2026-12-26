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
  character ramp of `ssh-keygen -lv`. `SshRandomart` reproduces the randomart
  that `ssh-keygen -lv` prints exactly, for comparing with it.

For a surface that shows pictures there is a third rendering:

- **mosaic** — a 32-byte digest drawn as an 8×8 grid of black and white shapes in
  SVG. It needs no font and no colour, so it does not depend on the platform.

For a scanner there is a fourth, which carries the digest itself:

- **QR code** — a 32-byte digest as a standard QR code with every parameter fixed.
  A scanner recovers all 256 bits, and the caller compares them exactly.

All four are pure, deterministic, byte-for-byte stable functions of the input. An emoji
fingerprint that a person typed or read back can be parsed and compared with the
fingerprint of the bytes it should describe.

## What it looks like

Given the 32 bytes `00` to `1f`, `visual-hashing` renders:

```text
emojihash   🍒 🐼 🐠 🦞 🐲 🍒 🐳 🦊 🐊 🐊 🐰
  (spoken)  cherries panda tropical-fish lobster dragon cherries whale fox crocodile crocodile rabbit

randomart   +----------------+
            |^^O@@E.          |
            |@@O++..          |
            |o+.. ..          |
            |       .         |
            |        S        |
            |                 |
            |                 |
            |                 |
            |                 |
            +----------------+
```

```rust
use visual_hashing::{emojihash, emojihash_labels, randomart};

let bytes: Vec<u8> = (0u8..32).collect();
assert_eq!(emojihash(&bytes, 11), "🍒 🐼 🐠 🦞 🐲 🍒 🐳 🦊 🐊 🐊 🐰");
assert_eq!(
    emojihash_labels(&bytes, 11),
    "cherries panda tropical-fish lobster dragon cherries whale fox crocodile crocodile rabbit"
);
assert_eq!(
    randomart(&bytes, ""),
    "\
+----------------+
|^^O@@E.          |
|@@O++..          |
|o+.. ..          |
|       .         |
|        S        |
|                 |
|                 |
|                 |
|                 |
+----------------+"
);
```

Flip a single bit of the input and the emoji change completely. The randomart follows
the bytes it is given: these bytes count upwards, so the walk stays in one corner. Draw
it from a digest of the key and the walk spreads over the grid and changes completely too.

## Install

```bash
cargo add visual-hashing
```

That installs the released version, 1.0.0, which holds `emojihash`,
`emojihash_labels`, `emoji_indices`, `randomart` and the alphabet. This document
describes the `main` branch. Everything under "Unreleased" in
[CHANGELOG.md](CHANGELOG.md) is on `main` and not in 1.0.0: `EmojiHash`,
`DEFAULT_LENGTH` and fingerprint checking, `Randomart`, `SshRandomart`, the
mosaic, the QR code, the command-line tool and the JavaScript module.
[Command line](#command-line) and [JavaScript](#javascript) state how to
install those two. To use the library items before a release,
depend on the repository:

```bash
cargo add visual-hashing --git https://github.com/Blackcat-Informatics/visual-hashing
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

### QR code of a digest

`DigestQr` encodes a 32-byte digest as a QR code, for a check by a scanner in place
of a comparison by eye. It is an encoding and not another hash: the symbol carries
the four bytes `B3ID`, the version byte `0x01` and the 32 digest bytes in their own
order, 37 bytes in all. Pass the digest bytes themselves. A caller that holds an
identity as words, a prefix or an alias resolves it to the full digest first and
rejects one it cannot resolve, so that every spelling of one identity gives one
symbol.

```rust
use visual_hashing::{DigestQr, PayloadError};

let digest = [0x5a; 32];
let qr = DigestQr::new(&digest);

// 33 by 33 modules, read by row and column from the top left; `true` is dark.
assert_eq!(DigestQr::SIZE, 33);
assert_eq!(qr.module(0, 0), Some(true));

// A card: 4 pixels for each module, with the identity below the symbol.
let identity = "5a".repeat(32);
let (upper, lower) = identity.split_at(32);
let card = qr.svg().scaled(4).captioned(&[upper, lower]).to_string();
assert!(card.starts_with(
    "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 41 48\" width=\"164\" height=\"192\""
));

// A scanner returns the payload bytes. Parse them strictly, then compare the
// whole digest with the one you expect.
let scanned: &[u8] = qr.payload();
assert_eq!(DigestQr::parse_payload(scanned), Ok(digest));
assert_eq!(
    DigestQr::parse_payload(b"B3ID\x02"),
    Err(PayloadError::UnsupportedVersion { found: 2 })
);
```

The payload is bytes and not text. Read a card with a QR decoder that returns the
raw payload bytes; a camera application that shows text is not that interface. Text
handling can drop a zero byte or substitute a character. `parse_payload` refuses the
result where its length or header changed, and a substitution that keeps both comes
back as another digest, which only the comparison of the whole digest catches. The
example program draws a card
and checks a scan, here with `rsvg-convert` and ZBar:

```bash
digest=000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f
cargo run --example qr_card -- svg $digest > card.svg
rsvg-convert card.svg -o card.png
zbarimg --quiet --raw --oneshot -Sbinary card.png \
    | cargo run --example qr_card -- check $digest
```

`check` exits with status 0 when the scanned digest equals the expected one, 1 when
the card carries another digest, and 2 when the bytes are not a payload.

The SVG is 41 units wide, one unit for each module: the symbol and a quiet zone of
four modules on every side, black on an explicit white background. Give every module
the same whole number of pixels, at least four; `scaled(4)` sets a width of 164
pixels. `captioned` writes lines of text below the quiet zone, in a strip that makes
the picture taller. The captions are escaped, use the viewer's `monospace` font, and
change no module. The symbol and its quiet zone are painted after the text, so a
glyph that reaches above the strip is covered. About 32 characters fit on a line.

A scan shows that a card carries a digest. It does not show that the digest is the
right one or that any content matches it: comparing the whole digest, and verifying
content against it, stay with the caller. The error correction of the symbol repairs
damage and authenticates nothing.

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

### Accessibility

The emoji form is for the eye. Two things limit it, and the label form avoids both.

**By ear.** A screen reader speaks a name for each emoji, and that name comes from
the reader or its platform, not from this crate. It can differ from the name in
`LABELS`. The Unicode character name is one such name, and for 25 of the 64 symbols
it is not the label. Two people who compare by voice must both read the label form,
or one hears "spouting whale" where the other reads `whale`.

| Emoji | Label | Unicode character name |
| --- | --- | --- |
| 🐵 | `monkey` | MONKEY FACE |
| 🐶 | `dog` | DOG FACE |
| 🐺 | `wolf` | WOLF FACE |
| 🦊 | `fox` | FOX FACE |
| 🐱 | `cat` | CAT FACE |
| 🦁 | `lion` | LION FACE |
| 🐯 | `tiger` | TIGER FACE |
| 🐴 | `horse` | HORSE FACE |
| 🦄 | `unicorn` | UNICORN FACE |
| 🦓 | `zebra` | ZEBRA FACE |
| 🐮 | `cow` | COW FACE |
| 🐷 | `pig` | PIG FACE |
| 🐭 | `mouse` | MOUSE FACE |
| 🐹 | `hamster` | HAMSTER FACE |
| 🐰 | `rabbit` | RABBIT FACE |
| 🐻 | `bear` | BEAR FACE |
| 🐼 | `panda` | PANDA FACE |
| 🐸 | `frog` | FROG FACE |
| 🐲 | `dragon` | DRAGON FACE |
| 🐳 | `whale` | SPOUTING WHALE |
| 🐝 | `bee` | HONEYBEE |
| 🍎 | `apple` | RED APPLE |
| 🍊 | `orange` | TANGERINE |
| 🥝 | `kiwi` | KIWIFRUIT |
| 🌽 | `corn` | EAR OF MAIZE |

The names are those of the Unicode Character Database, version 15.1. For the
other 39 symbols the Unicode character name, in lowercase with a hyphen for each
space, is the label.

**By eye.** Some symbols are hard to tell apart in some fonts and at small sizes.
This crate made no study of fonts, so it gives no complete list. One group follows
from the names alone: 🐟 `fish`, 🐠 `tropical-fish` and 🐡 `blowfish` are the three
symbols whose Unicode character names contain `FISH`. A second group is drawn as
the face of an animal: the 19 symbols whose Unicode character name ends in `FACE`,
all in the table above.

**Which form to compare.** Compare the label form by ear. At small sizes and
wherever the font is not known, show the paired form, such as `🐷 pig, 🦆 duck`,
and compare its labels. Every label is distinct, lowercase ASCII, and it parses
back with `str::parse`; the paired form is for display and does not parse.

## Command line

`visual-hash` prints and checks fingerprints from a shell. It is the package
`visual-hashing-cli` in `cli/`, and it uses this library and the Rust standard
library and nothing else. Install it from a checkout, or from the repository:

```bash
cargo install --path cli
cargo install --git https://github.com/Blackcat-Informatics/visual-hashing visual-hashing-cli
```

The bytes come from a file with `--file PATH`, from hexadecimal digits with
`--hex HEX`, or from standard input when neither is given. The tool holds the
whole input in memory, so the input must fit there.

```text
$ visual-hash --hex 00010203
🍑 🦂 🥥 🦉 🐌 🦀 🌽 🐳 🐻 🍒 🐶
$ visual-hash --format pairs --length 3 --hex 00010203
🍑 peach, 🦂 scorpion, 🥥 coconut
$ visual-hash --format labels --file id_ed25519.pub
```

The tool fingerprints the bytes it is given and knows no file format. For a
public key file those bytes are the whole line, with the key type and the comment,
so two files of one key with different comments give different fingerprints. To
fingerprint the key alone, pass its decoded bytes or a digest of them with `--hex`.

`--format` selects the output:

| Format | Output |
| --- | --- |
| `emoji` | the text of `emojihash`; the default |
| `labels` | the text of `emojihash_labels` |
| `pairs` | each emoji with its name, as `EmojiHash::paired` writes them |
| `randomart` | the text of `randomart` for the input bytes themselves, which are meant to be a digest of at most 32 bytes; `--label TEXT` sets the header label, and is refused with any other format and when it holds a control character |
| `json` | one object on one line |

`--length N` sets the number of symbols and is 11 without the option. Printing
accepts 0 to 1024, and 0 prints one symbol, as `emojihash` does. The option does
not apply to `randomart`, which draws every input byte, and is refused with it.

**JSON.** The object is on one line and always holds these seven keys:

```text
$ visual-hash --format json --length 3 --hex 00010203
{"bits":18,"emoji":"🍑 🦂 🥥","indices":[60,48,61],"input_bytes":4,"labels":"peach scorpion coconut","length":3,"pairs":"🍑 peach, 🦂 scorpion, 🥥 coconut"}
```

| Key | Value |
| --- | --- |
| `bits` | the number of digest bits the fingerprint carries: six for each symbol |
| `emoji` | the `emoji` format |
| `indices` | the symbols, each a number from 0 to 63 |
| `input_bytes` | the number of input bytes |
| `labels` | the `labels` format |
| `length` | the number of symbols |
| `pairs` | the `pairs` format |

A later version may add a key. It does not remove or rename one, and it does not
change the meaning of one.

**Checking.** `verify` takes a fingerprint as one argument, written as emoji or
as names by the rules of [Checking a fingerprint](#checking-a-fingerprint). It
compares the text with the fingerprint of the input at the length of `--length`,
which is 11 without the option and at most 64. It prints `match` or `mismatch`.
A correct fingerprint of another length is a mismatch, so a short prefix does not
pass. A text of more than 64 symbols does not parse.

Text that begins with a hyphen is read as an option. Put `--` before a
fingerprint that comes from elsewhere, so that no such text is read as one:
`visual-hash verify --file key.pub -- "$FINGERPRINT"`. `--help` and `--version`
are whole invocations and are refused beside any other argument.

```text
$ visual-hash verify --hex 00010203 "peach scorpion coconut owl snail crab corn whale bear cherries dog"
match
$ visual-hash verify --hex 00010203 "peach scorpion"
mismatch
```

**Exit status.**

| Status | Meaning |
| --- | --- |
| 0 | the output was printed, or the fingerprint matches |
| 1 | the fingerprint does not match |
| 2 | the fingerprint text does not parse |
| 3 | a wrong option or value, or input or output failed |

A failure prints its reason on standard error and nothing on standard output.

## JavaScript

`wasm/` holds the package `visual-hashing-wasm`: this library built as a
WebAssembly module, and a JavaScript module that wraps it. A browser or another
JavaScript host gets the output of every other caller, byte for byte, because
the Rust code draws it. The module uses this library and the Rust standard
library and nothing else, and it imports nothing from its host.

It is not published to a package registry. Build it from a checkout:

```bash
cargo build -p visual-hashing-wasm --release --target wasm32-unknown-unknown
```

That writes `target/wasm32-unknown-unknown/release/visual_hashing_wasm.wasm`.
Serve or ship that file beside `wasm/js/visual-hashing.mjs` and
`wasm/js/visual-hashing.d.mts`. The JavaScript module needs no build step.

```js
import { instantiate } from "./visual-hashing.mjs";

// In a browser. In Node.js, pass the bytes of the file.
const vh = await instantiate(fetch("./visual_hashing_wasm.wasm"));

const key = Uint8Array.of(0, 1, 2, 3);
vh.emojihash(key, 3); // "🍑 🦂 🥥"
vh.emojihashLabels(key, 3); // "peach scorpion coconut"
vh.fingerprintMatches(key, "Peach, scorpion, coconut", 3); // true
```

`instantiate` takes the bytes of the file, a compiled `WebAssembly.Module`, or
a `Response` or a promise of one, which the server sends with the media type
`application/wasm`. `instantiateSync` takes the first two and does not wait. Each returns an object with these functions:

| Function | Result |
| --- | --- |
| `emojihash(data, length)`, `emojihashLabels(data, length)` | the text of `emojihash` and of `emojihash_labels` |
| `emojihashPairs(data, length)` | the text of `EmojiHash::paired`; `length` is 1 to 64 |
| `emojiIndices(data, length)` | the symbols, as a `Uint8Array` |
| `parseFingerprint(text)` | the symbols of a fingerprint written as emoji or as names |
| `fingerprintMatches(data, text, length)` | whether the text is the fingerprint of `length` symbols of `data`; a text of another length, such as a correct prefix, does not match; `length` is 1 to 64 |
| `randomart(data, label)` | the text of `randomart` |
| `sshRandomart(digest, keyType, keyBits, hashLabel)` | the text of `SshRandomart` |
| `mosaicSymbols(digest)`, `mosaicSvg(digest, description)`, `mosaicSvgFromSymbols(symbols, description)` | the 16 symbol bytes and the SVG text of the mosaic |
| `qrPayload(digest)`, `qrMask(digest)`, `qrModules(digest)` | the 37 payload bytes, the mask pattern and the 33 rows of 33 modules of the QR code |
| `qrSvg(digest, { scale, captions })` | the SVG text of the QR code |
| `parseQrPayload(payload)` | the 32 digest bytes of a scanned payload |

Bytes are a `Uint8Array`, an `ArrayBuffer` or a view of one. `length` is 11
when it is left out and, where the table states no other range, at most 1024,
as in the command-line tool. One input is
at most 256 MiB. A call that the module refuses throws a `VisualHashingError`:
its `code` names the reason, such as `fingerprint-unknown-symbol` or
`wrong-length`, its `message` states the reason in English, and its `detail` is
the number that the code documents, such as a byte offset. A result too large
for the memory of the module is the refusal `memory`, and the module stays
usable. `visual-hashing.d.mts` states every type and
every code.

`node --test wasm/test/vectors.test.mjs` runs every vector under `vectors/` through the built
module.

## Why

A fingerprint only helps if a human can read it back, so the emoji alphabet favours
common animals and then familiar foods over abstract, confusable symbols (no
`🜲`/`⊕`/`◈`). Because every rendering is **byte-for-byte deterministic** and pinned
by a frozen conformance corpus, independent implementations — in any language — agree
exactly. That matters when the *same* key fingerprint must look identical on a CLI, in
a server log, and in a mobile app, so a user can compare across all three.

[SPEC.md](SPEC.md) states the emoji fingerprint, its parsing and the randomart
renderings for an implementation in another language, with the alphabet as a table
and the shape of the vector files.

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
| `EmojiLabels`, `EmojiPairs` | the label form and the paired form of an `EmojiHash`, from `labels()` and `paired()`: `Display` |
| `Randomart` | the 17×9 grid: `new`, `Display`, `labelled(label)`, `rows()` |
| `LabelledRandomart` | a `Randomart` with a header label, from `labelled(label)`: `Display` |
| `SshRandomart` | the randomart of `ssh-keygen -lv`, byte for byte: `new(digest, key_type, key_bits, hash_label)`, `Display`, `rows()` |
| `LabelError`, `LabelField` | why a label of `SshRandomart` was refused, and which label |
| `LengthError`, `ParseError` | why a length or a text was refused |
| `Mosaic` | a 32-byte digest as an 8×8 grid of two-bit glyphs: `from_digest`, `from_symbols`, `symbols()`, `glyph(row, column)`, `svg()` |
| `MosaicSvg` | the SVG text of a mosaic: `Display`, `described(text)` |
| `Glyph` | the four cell glyphs: `Empty`, `Solid`, `LeftHalf`, `TopHalf`; `symbol()` gives the two-bit value |
| `DigestQr` | a 32-byte digest as a version 4, level Q QR code: `new`, `payload()`, `mask()`, `module(row, column)`, `parse_payload(bytes)`, `svg()` |
| `DigestQrSvg` | the SVG text of the symbol: `Display`, `scaled(pixels)`, `captioned(lines)` |
| `PayloadError` | why scanned bytes are not a payload: wrong magic, unsupported version or wrong length |

`EMOJI`, `LABELS`, and `ALPHABET_SIZE` expose the 64-entry alphabet directly, in case
you want to render it yourself. `DEFAULT_LENGTH` is the conventional 11 symbols.

## How it works

**emojihash.** BLAKE3 in extendable-output (XOF) mode produces exactly
`ceil(length × 6 / 8)` bytes; those bits are consumed six at a time, most-significant
first, and each 6-bit symbol (`0..64`) selects one entry from the alphabet. Using a XOF
rather than a truncated fixed hash means any `length` is well-defined. The output is a
stream, so the symbols of a shorter fingerprint are the first symbols of a longer one
for the same data. A check therefore compares at one stated length.

**randomart.** A bishop starts in the centre of a 17×9 grid and makes four diagonal
moves per input byte (two bits each), incrementing a visit counter on every square it
lands on. Counts render through the OpenSSH character ramp `" .o+=*BOX@%&#/^"` (a leading
space for unvisited cells); the start and end squares are marked `S` and `E`.

The walk and the ramp are those of OpenSSH. Three things differ from `ssh-keygen -lv`,
so the output of `randomart` is not comparable with it:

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

All three are part of the frozen output and stay as they are. To compare with
`ssh-keygen`, use `SshRandomart`.

**SshRandomart.** `SshRandomart` writes the randomart that `ssh-keygen -lv` prints
below its fingerprint line, byte for byte:
the same walk in the OpenSSH frame, 19 columns on every line, with the key type and
size centred in the upper border and the hash label in the lower, and `E` on a
square where the walk both starts and ends. Pass the digest of the fingerprint that
`ssh-keygen` prints beside the art: for a `SHA256:` fingerprint, the 32 bytes that
the Base64 text after the colon encodes. The key type and size are the ones that
`ssh-keygen -l` prints, such as `ED25519` and 256.

```rust
use visual_hashing::SshRandomart;

let digest: Vec<u8> = (0u8..16).collect();
let art = SshRandomart::new(&digest, "ED25519", 256, "SHA256")?;
let expected = "\
+--[ED25519 256]--+
|EX+.o.           |
|XO.  .           |
|o..   .          |
|       .         |
|        S        |
|                 |
|                 |
|                 |
|                 |
+----[SHA256]-----+";
assert_eq!(art.to_string(), expected);
# Ok::<(), visual_hashing::LabelError>(())
```

A key type or a hash label that holds anything but printable ASCII is refused with
a `LabelError`, so a label cannot break the frame. The border texts follow
OpenSSH: where the type and the size in their brackets are longer than 17
characters, the upper border holds the type alone, so an Ed25519 certificate shows
`[ED25519-CERT]`; and a text longer than 16 characters is cut to 16, so the type
`MLDSA44-ED25519` shows `[MLDSA44-ED25519`.

Vectors under `vectors/ssh-randomart` hold the output of `ssh-keygen -lv` from
OpenSSH 10.6 for an Ed25519 key, an RSA key, a key whose walk ends on its start
square, two certificates and a key with a long type name, with the public key,
the fingerprint and the command beside each. The other vectors there pin an
empty digest and the limits of the border texts. Those limits follow the OpenSSH
source and were not observed from `ssh-keygen`.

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

**QR code.** The symbol is a QR Code Model 2 symbol as ISO/IEC 18004 defines it, with
nothing chosen at run time but the mask: version 4, which is 33 by 33 modules;
error-correction level Q; and one byte-mode segment that holds the 37 payload bytes.
Version 4 at level Q holds 46 bytes in byte mode, and version 3 holds 32. The finder,
separator, timing and alignment patterns, the dark module, the format bits and the
Reed-Solomon codewords are the standard ones: two blocks of 24 data and 26
error-correction codewords.

Each of the eight standard masks is applied and scored by the standard penalty rule,
and the lowest score wins, with the lowest mask index among equal scores. Encoders
differ in how they read the rule for patterns that resemble a finder pattern. This
crate counts a dark-light-dark-light-dark sequence in the ratio 1:1:3:1:1, of any
unit width, once for each side on which the light run is at least four units wide
while the other is at least one unit wide, and treats the border of the symbol as
light. That is the reading of the
[QR Code generator library](https://www.nayuki.io/page/qr-code-generator-library),
and the vectors pin the result.

`python/scripts/check_qr.py` compares the symbols with programs this project did not
write. For the 13 vector digests and 300 others:

- The Rust symbol and the Python reference equal the symbol of the `qrcodegen`
  package, which is that library, with the same version, level, segment and mask
  policy: the mask and every module, for 313 of 313 digests.
- The codewords equal those of `qrencode` 4.1.1 for all 313. `qrencode` scores masks
  differently and chose the same mask for 178 of 313; where it did, the whole symbol is
  equal.

The cards of the 13 vector digests, drawn by the example and turned into images by
`rsvg-convert` 2.63.5, were read by ZBar 0.23.95 and by ZXing-C++ through the `zxing-cpp` package 3.2.2. A read counts
only if it returns the exact 37 bytes. No read returned other bytes.

| Image | ZBar | ZXing-C++ |
| --- | --- | --- |
| 1 pixel for each module, unchanged | 4 of 13 | 13 of 13 |
| 2 pixels for each module, unchanged | 13 of 13 | 13 of 13 |
| 3 pixels for each module, unchanged | 13 of 13 | 13 of 13 |
| 4 pixels for each module, unchanged | 13 of 13 | 13 of 13 |
| 4 pixels: grey on grey, levels 35% and 65% | 13 of 13 | 13 of 13 |
| 4 pixels: grey on grey, levels 45% and 55% | 13 of 13 | 13 of 13 |
| 4 pixels: colours inverted | 0 of 13 | 13 of 13 |
| 4 pixels: Gaussian blur, sigma 1.5 pixels | 13 of 13 | 13 of 13 |
| 4 pixels: Gaussian blur, sigma 2.5 pixels | 0 of 13 | 0 of 13 |
| 4 pixels: JPEG at quality 5 | 13 of 13 | 13 of 13 |
| 4 pixels: rotated 30 degrees on white | 13 of 13 | 13 of 13 |
| 4 pixels: white square at the centre, 6 by 6 modules | 13 of 13 | 13 of 13 |
| 4 pixels: black square at the centre, 6 by 6 modules | 13 of 13 | 13 of 13 |
| 4 pixels: black square at the centre, 9 by 9 modules | 13 of 13 | 13 of 13 |
| 4 pixels: black square near the centre, 12 by 12 modules | 8 of 13 | 8 of 13 |
| 4 pixels: black stroke 2 modules wide, from module (0, 8) to module (25, 32) | 13 of 13 | 13 of 13 |
| 4 pixels: black stroke 2 modules wide, corner to corner of the symbol | 13 of 13 | 0 of 13 |
| 4 pixels: quiet zone cut off | 13 of 13 | 13 of 13 |

Each square covers modules around the centre of the symbol, and each stroke is drawn
between the named modules, given as row and column; where damage falls decides the
result. Both decoders also read the SVG vectors with captions, one of which stacks
marks far above its line. The quiet zone is part of the documented card, although
both decoders read these clean images without it. Four pixels for each module is the
documented minimum because the damaged and low-contrast images were made only at
that scale; the readings at smaller scales are of unchanged images. The table states
what these two decoders did with these images. It is not a promise that a given
share of any damage is corrected.

Encoding uses fixed-size values on the stack and calls no allocator. Its working
arrays are 1657 bytes: the payload, the data codewords, the two division buffers
and their remainders, the interleaved codewords, the data modules by rows and by columns, one candidate
symbol by rows and by columns, and the best candidate. The stack frame the compiler
makes of them was not measured. The crate holds three kinds of table that are
computed when it is compiled: powers and logarithms for the Reed-Solomon division
(766 bytes, and the generator), the eight masks with their format bits by rows and
by columns (8448 bytes), and the text of each path command.

The measurement program gave 7099 ns for `DigestQr::new` and 3108 ns for writing
the SVG from a held value, on a loaded host and in the run that gave 119 ns for
deriving a mosaic. A `DigestQr` is 304 bytes. Its SVG without captions is 3867 bytes
for the digest measured and between 3295 and 4304 over 256 digests of one repeated
byte. Writing it into an empty `String` grows the `String` 8 times, and into a
`String` with room, or into a buffer on the stack, 0 times. Draw several
presentations from one `DigestQr`: the scale and the captions belong to the SVG
adaptor, and the symbol is not encoded again.

## Stability

The mosaic's domain, symbol order, glyph assignment, geometry and SVG text are pinned
by vectors like the other renderings, and join the wire contract in the first release
that ships them. So do the QR payload, its version 4, level Q, byte-mode profile, the
mask rule and the SVG text of the symbol. A later payload version is a new version
byte, and `parse_payload` names a version it does not read.

The 64-emoji alphabet and the randomart character ramp are a **wire contract**, and as
of `1.0` that contract is binding: they will not change, because a fingerprint that
renders differently across versions is worse than useless. A change to either would be
a new crate, not a new major version — anything already printed in a log, a CLI banner
or a user's notes has to keep meaning what it meant.

The API is frozen on the same terms: an existing item keeps its signature and its
output. New items and new, separately named renderings are additions and arrive in
minor versions. Vectors under `vectors/` pin every rendering byte-for-byte, and CI
fails on any drift. One text form has no vector of its own: the paired form of the
emoji fingerprint, which is made of the emoji and the label that the vectors pin and
is checked by the tests.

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
