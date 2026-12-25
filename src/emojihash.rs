// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! A nameable 64-emoji visual hash.
//!
//! A BLAKE3-XOF digest is sliced into 6-bit symbols, each indexing a fixed
//! alphabet that favours common animals and then familiar foods over abstract,
//! confusable symbols — a fingerprint only helps if a human can read it back.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;
use core::iter::once;
use core::str::FromStr;

/// The 64-entry emoji alphabet (a 6-bit digit set).
pub const EMOJI: [&str; 64] = [
    "🐵", "🐶", "🐺", "🦊", "🐱", "🦁", "🐯", "🐴", "🦄", "🦓", "🦌", "🐮", "🐷", "🐗", "🐭", "🐹",
    "🐰", "🐻", "🐼", "🐨", "🐸", "🐲", "🐔", "🐧", "🦆", "🦅", "🦉", "🦇", "🐢", "🐍", "🦎", "🐊",
    "🐳", "🐬", "🐟", "🐠", "🐡", "🦈", "🐙", "🦑", "🦀", "🦞", "🦐", "🦋", "🐌", "🐞", "🐝", "🐜",
    "🦂", "🍎", "🍐", "🍊", "🍋", "🍌", "🍉", "🍇", "🍓", "🍒", "🍍", "🥝", "🍑", "🥥", "🥕", "🌽",
];

/// The stable label for each entry in [`EMOJI`], by index.
pub const LABELS: [&str; 64] = [
    "monkey",
    "dog",
    "wolf",
    "fox",
    "cat",
    "lion",
    "tiger",
    "horse",
    "unicorn",
    "zebra",
    "deer",
    "cow",
    "pig",
    "boar",
    "mouse",
    "hamster",
    "rabbit",
    "bear",
    "panda",
    "koala",
    "frog",
    "dragon",
    "chicken",
    "penguin",
    "duck",
    "eagle",
    "owl",
    "bat",
    "turtle",
    "snake",
    "lizard",
    "crocodile",
    "whale",
    "dolphin",
    "fish",
    "tropical-fish",
    "blowfish",
    "shark",
    "octopus",
    "squid",
    "crab",
    "lobster",
    "shrimp",
    "butterfly",
    "snail",
    "lady-beetle",
    "bee",
    "ant",
    "scorpion",
    "apple",
    "pear",
    "orange",
    "lemon",
    "banana",
    "watermelon",
    "grapes",
    "strawberry",
    "cherries",
    "pineapple",
    "kiwi",
    "peach",
    "coconut",
    "carrot",
    "corn",
];

/// The number of distinct emoji digits (a 6-bit alphabet).
pub const ALPHABET_SIZE: usize = 64;

/// The conventional fingerprint length, in symbols: 66 bits.
pub const DEFAULT_LENGTH: usize = 11;

/// The number of digest bytes that hold `symbols` 6-bit symbols.
const fn digest_len(symbols: usize) -> usize {
    (symbols * 6).div_ceil(8)
}

/// Pass the first `wanted` 6-bit symbols of `digest` to `emit`, reading bits
/// most-significant first.
fn slice_symbols(digest: &[u8], wanted: usize, mut emit: impl FnMut(u8)) {
    let mut emitted = 0;
    let mut acc: u32 = 0;
    let mut bits: u32 = 0;
    for &byte in digest {
        acc = (acc << 8) | u32::from(byte);
        bits += 8;
        while bits >= 6 && emitted < wanted {
            bits -= 6;
            emit(((acc >> bits) & 0x3f) as u8);
            emitted += 1;
        }
        acc &= (1u32 << bits) - 1; // keep only the unconsumed low bits
    }
}

/// Write the table entry of each symbol, separated by single spaces.
fn write_joined(out: &mut impl fmt::Write, symbols: &[u8], table: &[&str; 64]) -> fmt::Result {
    for (n, &symbol) in symbols.iter().enumerate() {
        if n > 0 {
            out.write_char(' ')?;
        }
        out.write_str(table[usize::from(symbol)])?;
    }
    Ok(())
}

/// Return the first `length` 6-bit symbols of the BLAKE3 extendable output of
/// `data`, each in `0..64`.
///
/// A `length` of zero is treated as one, so the result is never empty. A
/// fingerprint of `length` symbols carries `6 × length` bits; the symbols of a
/// shorter fingerprint are a prefix of a longer one.
///
/// ```
/// use visual_hashing::emoji_indices;
///
/// assert_eq!(emoji_indices(b"\x00\x01\x02\x03", 4), [60, 48, 61, 26]);
/// assert_eq!(emoji_indices(b"\x00\x01\x02\x03", 0), [60]);
/// ```
#[must_use]
pub fn emoji_indices(data: &[u8], length: usize) -> Vec<usize> {
    let wanted = length.max(1);
    let mut digest = vec![0u8; digest_len(wanted)];
    crate::blake3::hash_xof(data, &mut digest);

    let mut out = Vec::with_capacity(wanted);
    slice_symbols(&digest, wanted, |symbol| out.push(usize::from(symbol)));
    out
}

/// The symbols of [`emoji_indices`], each replaced by its `table` entry and
/// joined by single spaces.
fn joined(data: &[u8], length: usize, table: &[&str; 64]) -> String {
    let indices = emoji_indices(data, length);
    let mut out = String::new();
    for (n, index) in indices.into_iter().enumerate() {
        if n > 0 {
            out.push(' ');
        }
        out.push_str(table[index]);
    }
    out
}

/// Map `data` to `length` emoji from [`EMOJI`], joined by single spaces.
///
/// A `length` of zero is treated as one. The fingerprint carries `6 × length`
/// bits: [`DEFAULT_LENGTH`] symbols give 66 bits. [`EmojiHash`] produces the
/// same text without heap allocation and can check a fingerprint read back by a
/// person.
///
/// ```
/// use visual_hashing::emojihash;
///
/// assert_eq!(emojihash(b"\x00\x01\x02\x03", 4), "🍑 🦂 🥥 🦉");
/// ```
#[must_use]
pub fn emojihash(data: &[u8], length: usize) -> String {
    joined(data, length, &EMOJI)
}

/// Map `data` to the [`LABELS`] names of its [`emojihash`] symbols, joined by
/// single spaces.
///
/// A `length` of zero is treated as one.
///
/// ```
/// use visual_hashing::emojihash_labels;
///
/// assert_eq!(emojihash_labels(b"\x00\x01\x02\x03", 4), "peach scorpion coconut owl");
/// ```
#[must_use]
pub fn emojihash_labels(data: &[u8], length: usize) -> String {
    joined(data, length, &LABELS)
}

/// An emoji fingerprint of 1 to [`EmojiHash::MAX_LENGTH`] symbols.
///
/// The value is fixed-size and is built, compared and written without heap
/// allocation. Two values are equal when they have the same symbols and the
/// same length; the comparison is not constant-time, as a fingerprint is not a
/// secret. Its [`Display`](fmt::Display) form is the text of [`emojihash`];
/// [`labels`](Self::labels) and [`paired`](Self::paired) give the other forms.
///
/// To check a fingerprint that a person typed or read back, parse it with
/// [`str::parse`] and compare it with the fingerprint computed at the length
/// the check requires. Equality covers the length, so a shorter fingerprint
/// that is a correct prefix is not accepted:
///
/// ```
/// use visual_hashing::{EmojiHash, DEFAULT_LENGTH};
///
/// let key = b"\x00\x01\x02\x03";
/// let shown = EmojiHash::new(key, DEFAULT_LENGTH)?;
/// assert_eq!(shown.to_string(), "🍑 🦂 🥥 🦉 🐌 🦀 🌽 🐳 🐻 🍒 🐶");
/// assert_eq!(shown.bits(), 66);
///
/// let heard: EmojiHash =
///     "Peach, scorpion, coconut, owl, snail, crab, corn, whale, bear, cherries, dog".parse()?;
/// assert_eq!(heard, shown);
/// assert_ne!(heard, EmojiHash::new(b"another key", DEFAULT_LENGTH)?);
///
/// // A correct but shorter fingerprint checks fewer bits and is not equal.
/// let short: EmojiHash = "peach scorpion".parse()?;
/// assert_ne!(short, shown);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
///
/// # Parsing
///
/// The text is a sequence of emoji from [`EMOJI`] or of names from [`LABELS`],
/// separated by whitespace or commas. Letter case is ignored. Emoji may be
/// written without separators and may carry variation selectors. A hyphenated
/// name may be written as two words, such as `tropical fish`. Emoji and names
/// may not be mixed, so the [`paired`](Self::paired) form does not parse.
///
/// A name that is in [`LABELS`] but is the wrong one parses; only the
/// comparison detects it.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct EmojiHash {
    /// Symbols in `0..64`; entries at and after `len` are zero.
    symbols: [u8; Self::MAX_LENGTH],
    len: usize,
}

impl EmojiHash {
    /// The largest number of symbols a value holds: 384 bits.
    pub const MAX_LENGTH: usize = 64;

    /// Compute the fingerprint of `data` with `length` symbols.
    ///
    /// The symbols equal those of [`emoji_indices`] for the same arguments.
    ///
    /// # Errors
    ///
    /// Returns [`LengthError`] when `length` is zero or exceeds
    /// [`MAX_LENGTH`](Self::MAX_LENGTH).
    pub fn new(data: &[u8], length: usize) -> Result<Self, LengthError> {
        if length == 0 || length > Self::MAX_LENGTH {
            return Err(LengthError(()));
        }
        let mut digest = [0u8; digest_len(Self::MAX_LENGTH)];
        let digest = &mut digest[..digest_len(length)];
        crate::blake3::hash_xof(data, digest);

        let mut hash = Self::empty();
        slice_symbols(digest, length, |symbol| {
            hash.symbols[hash.len] = symbol;
            hash.len += 1;
        });
        Ok(hash)
    }

    const fn empty() -> Self {
        Self {
            symbols: [0; Self::MAX_LENGTH],
            len: 0,
        }
    }

    /// The symbols, each in `0..64`. The slice is never empty.
    #[must_use]
    pub fn indices(&self) -> &[u8] {
        &self.symbols[..self.len]
    }

    /// The number of digest bits the fingerprint carries: six for each symbol.
    #[must_use]
    pub fn bits(&self) -> usize {
        self.len * 6
    }

    /// The fingerprint as [`LABELS`] names joined by single spaces: the text of
    /// [`emojihash_labels`].
    #[must_use]
    pub fn labels(&self) -> EmojiLabels<'_> {
        EmojiLabels(self)
    }

    /// The fingerprint as emoji-and-name pairs, such as `🐷 pig, 🦆 duck`.
    ///
    /// This form is for display. It does not parse.
    #[must_use]
    pub fn paired(&self) -> EmojiPairs<'_> {
        EmojiPairs(self)
    }

    /// Append one symbol, failing when the value is full.
    fn push(&mut self, symbol: u8) -> Result<(), ParseError> {
        let slot = self.symbols.get_mut(self.len).ok_or(ParseError::TooLong)?;
        *slot = symbol;
        self.len += 1;
        Ok(())
    }
}

impl fmt::Debug for EmojiHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("EmojiHash").field(&self.indices()).finish()
    }
}

impl fmt::Display for EmojiHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_joined(f, self.indices(), &EMOJI)
    }
}

/// The name form of an [`EmojiHash`], returned by [`EmojiHash::labels`].
#[derive(Debug, Clone, Copy)]
pub struct EmojiLabels<'a>(&'a EmojiHash);

impl fmt::Display for EmojiLabels<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_joined(f, self.0.indices(), &LABELS)
    }
}

/// The emoji-and-name form of an [`EmojiHash`], returned by
/// [`EmojiHash::paired`].
#[derive(Debug, Clone, Copy)]
pub struct EmojiPairs<'a>(&'a EmojiHash);

impl fmt::Display for EmojiPairs<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (n, &symbol) in self.0.indices().iter().enumerate() {
            if n > 0 {
                f.write_str(", ")?;
            }
            let index = usize::from(symbol);
            write!(f, "{} {}", EMOJI[index], LABELS[index])?;
        }
        Ok(())
    }
}

/// The error for a fingerprint length outside `1..=`[`EmojiHash::MAX_LENGTH`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LengthError(());

impl fmt::Display for LengthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "an emoji fingerprint has between 1 and {} symbols",
            EmojiHash::MAX_LENGTH
        )
    }
}

impl core::error::Error for LengthError {}

/// The reason a text is not an emoji fingerprint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseError {
    /// The text holds no symbol.
    Empty,
    /// The text holds more than [`EmojiHash::MAX_LENGTH`] symbols.
    TooLong,
    /// The text holds both an emoji of [`EMOJI`] and a name of [`LABELS`].
    MixedForms,
    /// The text at byte offset `at` is neither an emoji of [`EMOJI`] nor a
    /// name of [`LABELS`].
    UnknownSymbol {
        /// The byte offset of the unknown emoji or name.
        at: usize,
    },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("the fingerprint holds no symbol"),
            Self::TooLong => write!(
                f,
                "the fingerprint holds more than {} symbols",
                EmojiHash::MAX_LENGTH
            ),
            Self::MixedForms => f.write_str("the fingerprint mixes emoji and names"),
            Self::UnknownSymbol { at } => {
                write!(f, "unknown fingerprint symbol at byte offset {at}")
            }
        }
    }
}

impl core::error::Error for ParseError {}

/// Emoji variation selectors, which do not change the symbol.
const fn is_variation_selector(ch: char) -> bool {
    matches!(ch, '\u{fe0e}' | '\u{fe0f}')
}

/// The characters a name is written with.
const fn is_name_char(ch: char) -> bool {
    ch.is_ascii_alphabetic() || ch == '-'
}

const fn is_separator(ch: char) -> bool {
    ch.is_whitespace() || ch == ','
}

/// The symbol whose emoji is the single character `ch`.
fn emoji_symbol(ch: char) -> Option<u8> {
    (0u8..)
        .zip(EMOJI)
        .find_map(|(symbol, emoji)| emoji.chars().eq(once(ch)).then_some(symbol))
}

/// The symbol named `first`, or named `first-second` when `second` is given.
fn label_symbol(first: &str, second: Option<&str>) -> Option<u8> {
    (0u8..).zip(LABELS).find_map(|(symbol, label)| {
        let named = match second {
            None => label.eq_ignore_ascii_case(first),
            Some(second) => label.split_once('-').is_some_and(|(head, tail)| {
                head.eq_ignore_ascii_case(first) && tail.eq_ignore_ascii_case(second)
            }),
        };
        named.then_some(symbol)
    })
}

/// The separator-delimited tokens of a text, each with its byte offset.
struct Tokens<'a> {
    text: &'a str,
    pos: usize,
}

impl<'a> Iterator for Tokens<'a> {
    type Item = (usize, &'a str);

    fn next(&mut self) -> Option<Self::Item> {
        let rest = self.text.get(self.pos..)?;
        let start = rest.find(|ch| !is_separator(ch))?;
        let token = &rest[start..];
        let token = &token[..token.find(is_separator).unwrap_or(token.len())];
        let at = self.pos + start;
        self.pos = at + token.len();
        Some((at, token))
    }
}

impl FromStr for EmojiHash {
    type Err = ParseError;

    /// Parse a fingerprint written as emoji or as names, by the rules in the
    /// Parsing section of [`EmojiHash`].
    fn from_str(text: &str) -> Result<Self, ParseError> {
        let mut hash = Self::empty();
        let mut names: Option<bool> = None;
        let mut tokens = Tokens { text, pos: 0 }.peekable();

        while let Some((at, token)) = tokens.next() {
            let mut offset = 0;
            while let Some(ch) = token[offset..].chars().next() {
                let at = at + offset;
                let unknown = ParseError::UnknownSymbol { at };
                let rest = &token[offset..];
                let word = &rest[..rest.find(|ch| !is_name_char(ch)).unwrap_or(rest.len())];
                offset += word.len().max(ch.len_utf8());
                if is_variation_selector(ch) {
                    continue;
                }

                // Recognise the symbol first, so that unknown text is reported
                // as unknown whatever form the rest of the fingerprint has.
                let symbol = if word.is_empty() {
                    emoji_symbol(ch).ok_or(unknown)?
                } else if let Some(symbol) = label_symbol(word, None) {
                    symbol
                } else {
                    // A hyphenated name spoken as two words spans two tokens.
                    let second = tokens.peek().filter(|_| offset == token.len());
                    let symbol = second
                        .and_then(|&(_, second)| label_symbol(word, Some(second)))
                        .ok_or(unknown)?;
                    tokens.next();
                    symbol
                };
                if *names.get_or_insert(!word.is_empty()) == word.is_empty() {
                    return Err(ParseError::MixedForms);
                }
                hash.push(symbol)?;
            }
        }

        if hash.len == 0 {
            return Err(ParseError::Empty);
        }
        Ok(hash)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    /// INVARIANT: every symbol's emoji and name parse back to that symbol, in
    /// any letter case. Parsing reads an emoji as one character, so this also
    /// holds the alphabet to single-character emoji.
    #[test]
    fn every_symbol_parses_from_its_emoji_and_its_name() {
        for symbol in 0u8..64 {
            let index = usize::from(symbol);
            let from_emoji: EmojiHash = EMOJI[index].parse().expect("an alphabet emoji parses");
            let from_name: EmojiHash = LABELS[index]
                .to_uppercase()
                .parse()
                .expect("an alphabet name parses");
            assert_eq!(from_emoji.indices(), [symbol]);
            assert_eq!(from_name.indices(), [symbol]);
        }
    }

    /// BOUNDARY: a value holds at most `MAX_LENGTH` symbols, and a length of
    /// zero is an error instead of the one symbol `emoji_indices` returns.
    #[test]
    fn length_is_bounded_on_both_sides() {
        assert_eq!(EmojiHash::new(b"key", 0), Err(LengthError(())));
        assert_eq!(EmojiHash::new(b"key", 65), Err(LengthError(())));

        let full = EmojiHash::new(b"key", 64).expect("the maximum length is accepted");
        let expected: Vec<usize> = full.indices().iter().map(|&s| usize::from(s)).collect();
        assert_eq!(emoji_indices(b"key", 64), expected);

        let mut text = full.to_string();
        assert_eq!(text.parse::<EmojiHash>(), Ok(full));
        text.push_str(" 🐵");
        assert_eq!(text.parse::<EmojiHash>(), Err(ParseError::TooLong));
    }
}
