<!--
SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0
-->
# Specification

This document states the emoji fingerprint and the randomart renderings of
`visual-hashing` so that an implementation in any language can produce the same
text. An implementation conforms to a rendering when it follows every rule stated
for it here, the parsing and refusal rules included, and reproduces every file of
that rendering's directories under `vectors/`. The vectors cover the renderings
and not every refusal, and no vector holds the paired form, so they are necessary
and not sufficient.

The words "must" and "must not" state requirements. A byte is eight bits. Text is
a sequence of Unicode scalar values, and a file or stream holds it as UTF-8. A
line break is the single character U+000A, and no rendering ends with one.

This document does not specify the mosaic or the QR code of a digest.
[README.md](README.md) states their derivation, geometry and QR parameters. It
does not state the SVG text or the order in which a payload is refused; the
Python reference `python/scripts/reference_visual_hashing.py`, the Rust source
and the vectors state those. Their vector files are
described in [Vector files](#vector-files).

## Emoji fingerprint

### Symbols

The inputs are `data`, a sequence of zero or more bytes, and `length`, a
non-negative integer. The output is a sequence of symbols, each an integer from 0
to 63.

1. Let `n` be `length`, or 1 when `length` is 0. A length of 0 gives one symbol.
2. Let `k` be `n × 6` divided by 8 and rounded up: the number of bytes that hold
   `n` symbols.
3. Let `digest` be the first `k` bytes of the BLAKE3 extendable output of `data`,
   in the plain hash mode, with no key and no context string.
4. Read `digest` as a string of bits, each byte from its most significant bit to
   its least. Symbol `i`, counted from 0, is the integer whose six bits are bits
   `6 × i` to `6 × i + 5` of that string, the first being the most significant.
5. The output is symbols 0 to `n − 1`. Bits after the last symbol are not used.

The BLAKE3 output is a stream, so the symbols of a shorter fingerprint are the
first symbols of a longer one for the same data. A fingerprint of `n` symbols
carries `6 × n` bits. The conventional length is 11 symbols, 66 bits.

The steps above accept any length, as the functions `emoji_indices`, `emojihash`
and `emojihash_labels` of the Rust crate do. Its typed value `EmojiHash` holds 1
to 64 symbols and refuses a length of 0 and a length above 64.

### Text forms

Each symbol is an index into the [alphabet](#alphabet).

- **Emoji form.** The emoji of each symbol, joined by one space, U+0020.
- **Label form.** The label of each symbol, joined by one space.
- **Paired form.** For each symbol, its emoji, one space and its label. The pairs
  are joined by a comma and a space. This form is for display and does not parse.

No form has a leading or trailing separator.

### Alphabet

The alphabet has 64 entries. Each emoji is one Unicode scalar value. Each label is
lowercase ASCII letters, with one hyphen in two of them.

| Index | Code point | Emoji | Label |
| --- | --- | --- | --- |
| 0 | U+1F435 | 🐵 | `monkey` |
| 1 | U+1F436 | 🐶 | `dog` |
| 2 | U+1F43A | 🐺 | `wolf` |
| 3 | U+1F98A | 🦊 | `fox` |
| 4 | U+1F431 | 🐱 | `cat` |
| 5 | U+1F981 | 🦁 | `lion` |
| 6 | U+1F42F | 🐯 | `tiger` |
| 7 | U+1F434 | 🐴 | `horse` |
| 8 | U+1F984 | 🦄 | `unicorn` |
| 9 | U+1F993 | 🦓 | `zebra` |
| 10 | U+1F98C | 🦌 | `deer` |
| 11 | U+1F42E | 🐮 | `cow` |
| 12 | U+1F437 | 🐷 | `pig` |
| 13 | U+1F417 | 🐗 | `boar` |
| 14 | U+1F42D | 🐭 | `mouse` |
| 15 | U+1F439 | 🐹 | `hamster` |
| 16 | U+1F430 | 🐰 | `rabbit` |
| 17 | U+1F43B | 🐻 | `bear` |
| 18 | U+1F43C | 🐼 | `panda` |
| 19 | U+1F428 | 🐨 | `koala` |
| 20 | U+1F438 | 🐸 | `frog` |
| 21 | U+1F432 | 🐲 | `dragon` |
| 22 | U+1F414 | 🐔 | `chicken` |
| 23 | U+1F427 | 🐧 | `penguin` |
| 24 | U+1F986 | 🦆 | `duck` |
| 25 | U+1F985 | 🦅 | `eagle` |
| 26 | U+1F989 | 🦉 | `owl` |
| 27 | U+1F987 | 🦇 | `bat` |
| 28 | U+1F422 | 🐢 | `turtle` |
| 29 | U+1F40D | 🐍 | `snake` |
| 30 | U+1F98E | 🦎 | `lizard` |
| 31 | U+1F40A | 🐊 | `crocodile` |
| 32 | U+1F433 | 🐳 | `whale` |
| 33 | U+1F42C | 🐬 | `dolphin` |
| 34 | U+1F41F | 🐟 | `fish` |
| 35 | U+1F420 | 🐠 | `tropical-fish` |
| 36 | U+1F421 | 🐡 | `blowfish` |
| 37 | U+1F988 | 🦈 | `shark` |
| 38 | U+1F419 | 🐙 | `octopus` |
| 39 | U+1F991 | 🦑 | `squid` |
| 40 | U+1F980 | 🦀 | `crab` |
| 41 | U+1F99E | 🦞 | `lobster` |
| 42 | U+1F990 | 🦐 | `shrimp` |
| 43 | U+1F98B | 🦋 | `butterfly` |
| 44 | U+1F40C | 🐌 | `snail` |
| 45 | U+1F41E | 🐞 | `lady-beetle` |
| 46 | U+1F41D | 🐝 | `bee` |
| 47 | U+1F41C | 🐜 | `ant` |
| 48 | U+1F982 | 🦂 | `scorpion` |
| 49 | U+1F34E | 🍎 | `apple` |
| 50 | U+1F350 | 🍐 | `pear` |
| 51 | U+1F34A | 🍊 | `orange` |
| 52 | U+1F34B | 🍋 | `lemon` |
| 53 | U+1F34C | 🍌 | `banana` |
| 54 | U+1F349 | 🍉 | `watermelon` |
| 55 | U+1F347 | 🍇 | `grapes` |
| 56 | U+1F353 | 🍓 | `strawberry` |
| 57 | U+1F352 | 🍒 | `cherries` |
| 58 | U+1F34D | 🍍 | `pineapple` |
| 59 | U+1F95D | 🥝 | `kiwi` |
| 60 | U+1F351 | 🍑 | `peach` |
| 61 | U+1F965 | 🥥 | `coconut` |
| 62 | U+1F955 | 🥕 | `carrot` |
| 63 | U+1F33D | 🌽 | `corn` |

### Parsing

Parsing reads a text as a sequence of 1 to 64 symbols, or fails. It accepts the
emoji form and the label form, and variations of them that a person produces.

**Separators.** A separator is a comma or a character with the Unicode
`White_Space` property. Separators divide the text into tokens. Any number of
separators may stand between two tokens, before the first and after the last.

**Reading a token.** A token is read from its start, one item at a time. A name
character is an ASCII letter or a hyphen.

1. If the next character is U+FE0E or U+FE0F, a variation selector, it is
   skipped. It gives no symbol.
2. Otherwise, if the next character is not a name character, it must be the emoji
   of an alphabet entry, and it gives that symbol. Emoji therefore need no
   separator between them.
3. Otherwise, take the longest run of name characters as a word.
   - If the word equals a label, ignoring the case of ASCII letters, it gives
     that symbol.
   - Otherwise, if the word ends its token, and the word and the whole of the
     next token equal the two parts of a label on either side of its hyphen,
     ignoring the case of ASCII letters, the two tokens together give that
     symbol. `tropical fish` is read as `tropical-fish`.
   - Otherwise parsing fails.

**One form.** The first symbol decides whether the text is in emoji or in labels.
A later symbol in the other form makes parsing fail, so the paired form fails.

**Length.** A text with no symbol fails. A text with more than 64 symbols fails.

**Errors.** The text is read from its start and parsing fails at the first fault.
The Rust implementation names four faults: no symbol; more than 64 symbols; mixed
forms; and an unknown symbol, with the byte offset in the UTF-8 text of the
character or word that is not in the alphabet. A character or word that is not in
the alphabet is reported as unknown, whichever form the text has. For each symbol
the form is judged before the count, so a 65th symbol in the other form is
reported as mixed forms.

**What parsing does not prove.** A label of the alphabet that is the wrong label
parses. Only the comparison of two fingerprints finds it.

### Comparison

Two fingerprints are equal when they have the same number of symbols and the same
symbols. A fingerprint that is a correct beginning of a longer one is not equal
to it. A check must compute the expected fingerprint at the length it requires
and compare it with the parsed text.

## Randomart

### The walk

The input is `data`, a sequence of zero or more bytes. The walk is on a grid of
17 columns and 9 rows. Column `x` runs from 0 at the left to 16, and row `y` from
0 at the top to 8. Each square holds a count that starts at 0.

1. The position starts at column 8, row 4: the centre square.
2. The bytes are taken in order. Each byte gives four moves, from its bit pairs:
   bits 0 and 1 first, then bits 2 and 3, then bits 4 and 5, then bits 6 and 7,
   where bit 0 is the least significant.
3. In a move, the lower bit of the pair sets the column: 0 moves one column left
   and 1 one column right. The upper bit sets the row: 0 moves one row up and 1
   one row down.
4. A move that would leave the grid stays at the edge in that direction. The
   column and the row are limited separately, so a move along an edge still
   changes the other coordinate.
5. After each move, the count of the square the position is now on rises by one.
   The start square is not counted before the first move.

The end square is the position after the last move. For empty data it is the
start square.

### Characters

A square is drawn as the character of this string at the index of its count,
where the first character, a space, has index 0:

```text
 .o+=*BOX@%&#/^
```

A count above 14 is drawn as the last character, `^`.

Two squares are then marked: `S` on the start square and `E` on the end square.
When the walk ends on its start square, the two renderings differ:

| Rendering | Mark on a shared start and end square |
| --- | --- |
| `randomart` and `Randomart` | `S` |
| `SshRandomart` | `E` |

### Frame of `randomart`

The output is 11 lines joined by line breaks: a header, 9 body lines and a
footer. The input is `data` and a `label`, which may be empty.

- **Body.** Each row of the grid, from row 0, is a line of `|`, the 17 characters
  of the row and `|`: 19 characters.
- **Footer.** `+`, 16 hyphens and `+`: 18 characters.
- **Header without a label.** The same as the footer: 18 characters.
- **Header with a label.** `+--[`, the label, then spaces until the label and the
  spaces together are 14 scalar values, then `]+`. With a label of 14 scalar
  values or fewer the header is 20 characters. A longer label is written whole
  and makes the header longer. The label is not checked or escaped.

The count of 11 lines and the widths above hold only for a label of one line. A
label that holds a line break adds lines to the header. The caller must pass a
single line of at most 14 scalar values from a trusted source; `SshRandomart`
refuses a label that could break its frame.

The three widths differ. This frame is fixed and does not change.

### Frame of `SshRandomart`

`SshRandomart` writes the randomart that `ssh-keygen -lv` of OpenSSH prints
below its fingerprint line. Its input is the
digest of the key's fingerprint, the key type, the key size as a non-negative
integer below 2 to the power 32, and the hash label. It walks the digest. All 11
lines are 19 characters.

The body lines are as in the frame of `randomart`. Each of the two borders is
`+`, a text centred in 17 columns of hyphens, and `+`:

1. **Upper text.** `[`, the key type, one space, the key size in decimal with no
   leading zero, and `]`. If that text is longer than 17 characters, the text is
   `[`, the key type and `]`.
2. **Lower text.** `[`, the hash label and `]`.
3. **Cut.** A text longer than 16 characters is cut to its first 16.
4. **Centring.** With a text of `t` characters, the border has `(17 − t) ÷ 2`
   hyphens before the text, rounded down, and the rest of the 17 columns after
   it.

A key type or hash label must hold only the characters U+0020 to U+007E. The
Rust implementation refuses any other, and names the label and the byte offset
of the first such character. It judges the key type before the hash label.

## Vector files

Each file under `vectors/` is one JSON object in UTF-8, with a line break after
it. A value is a string, a non-negative integer or an array of non-negative
integers. Strings hold characters outside ASCII directly, and the only escapes
are those of the quotation mark, the backslash and the control characters. Every
file of a directory has the same keys. Bytes are written as lowercase hexadecimal
digits, two for each byte, and an empty string is no bytes.

The Python scripts under `python/scripts/` write the files. A file is not edited
by hand.

### `vectors/emojihash`

| Key | Value |
| --- | --- |
| `data` | the input bytes, in hexadecimal |
| `length` | the requested length, which may be 0 or above 64 |
| `indices` | the symbols |
| `emoji` | the emoji form |
| `labels` | the label form |

### `vectors/randomart`

| Key | Value |
| --- | --- |
| `data` | the input bytes, in hexadecimal |
| `label` | the label, or an empty string for none |
| `art` | the output of `randomart` |

### `vectors/ssh-randomart`

| Key | Value |
| --- | --- |
| `digest` | the digest that is walked, in hexadecimal |
| `key_type` | the key type |
| `key_bits` | the key size |
| `hash_label` | the hash label |
| `art` | the output of `SshRandomart` |
| `command` | the `ssh-keygen` command that printed `art` below its fingerprint line, or an empty string |
| `public_key` | the public key line the command was run on, or an empty string |
| `fingerprint` | the fingerprint the command printed, or an empty string |

A file with a command records real output of OpenSSH. A file without one pins a
case that `ssh-keygen` was not observed to print.

### `vectors/mosaic` and `vectors/mosaic-symbols`

| Key | Directory | Value |
| --- | --- | --- |
| `data` | `mosaic` | the 32 digest bytes, in hexadecimal |
| `symbols` | both | the 16 symbol bytes, in hexadecimal |
| `description` | `mosaic-symbols` | the description of the image, or an empty string for none |
| `svg` | both | the SVG text |

### `vectors/qr`, `vectors/qr-svg` and `vectors/qr-payload`

| Key | Directory | Value |
| --- | --- | --- |
| `digest` | `qr`, `qr-svg` | the 32 digest bytes, in hexadecimal |
| `payload` | `qr` | the 37 payload bytes, in hexadecimal |
| `mask` | `qr` | the mask pattern, 0 to 7 |
| `modules` | `qr` | 33 lines of 33 characters, `1` for a dark module and `0` for a light one |
| `svg` | `qr`, `qr-svg` | the SVG text |
| `scale` | `qr-svg` | the pixels for each module, or 0 for no stated size |
| `captions` | `qr-svg` | the number of caption lines, 0 to 3 |
| `caption0`, `caption1`, `caption2` | `qr-svg` | the caption lines; those at and after `captions` are unused |
| `payload` | `qr-payload` | the bytes given to the payload parser, in hexadecimal |
| `result` | `qr-payload` | `digest`, `wrong-length`, `wrong-magic` or `unsupported-version` |
| `digest` | `qr-payload` | the digest the parser returns, in hexadecimal, or an empty string when `result` is not `digest` |
