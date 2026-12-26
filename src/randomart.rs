// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! OpenSSH-style "Drunken Bishop" ASCII-art fingerprint.
//!
//! A bishop starts in the centre of a 17×9 grid and makes four moves per input
//! byte (two bits each), incrementing a visit count on every square it lands on.
//! The counts are rendered through a character ramp; the start and end squares
//! are marked `S` and `E`. The walk and the ramp are those of OpenSSH; the frame
//! is this crate's own and is not rectangular.

use alloc::string::{String, ToString};
use core::fmt::{self, Write as _};

const WIDTH: usize = 17;
const HEIGHT: usize = 9;

/// Character ramp indexed by visit count. The first slot (count 0) is blank; the
/// last is drawn for every count of 14 or more. Matches OpenSSH's
/// `augmentation_string`.
const VALUES: &[u8] = b" .o+=*BOX@%&#/^";

/// The square the bishop starts on, as column and row: the centre of the grid.
const START: (usize, usize) = (WIDTH / 2, HEIGHT / 2);

/// Walk `data` and return the grid as ramp characters, without the start and
/// end marks, and the square the walk ends on as column and row.
fn walk(data: &[u8]) -> ([[u8; WIDTH]; HEIGHT], (usize, usize)) {
    let mut counts = [[0u32; WIDTH]; HEIGHT];
    let (mut x, mut y) = START;

    for &byte in data {
        for shift in [0u32, 2, 4, 6] {
            let step = (byte >> shift) & 0x3;
            x = if step & 0x1 == 0 {
                x.saturating_sub(1)
            } else {
                (x + 1).min(WIDTH - 1)
            };
            y = if step & 0x2 == 0 {
                y.saturating_sub(1)
            } else {
                (y + 1).min(HEIGHT - 1)
            };
            counts[y][x] = counts[y][x].saturating_add(1);
        }
    }

    let mut rows = [[b' '; WIDTH]; HEIGHT];
    for (row, row_counts) in rows.iter_mut().zip(&counts) {
        for (cell, &count) in row.iter_mut().zip(row_counts) {
            let level = usize::try_from(count)
                .map_or(VALUES.len() - 1, |count| count.min(VALUES.len() - 1));
            *cell = VALUES[level];
        }
    }
    (rows, (x, y))
}

/// The footer, and the header of unlabelled art: 18 columns.
const RULE: &str = "+----------------+";

/// A drunken-bishop fingerprint: the 17 by 9 grid a bishop marks while it walks
/// the input.
///
/// The bishop makes four moves for each input byte, and the ramp stops
/// distinguishing visit counts above 14, so a long input fills the grid and
/// stops being distinctive. Pass a digest of at most 32 bytes.
///
/// [`Display`](fmt::Display) writes the art without a label, as
/// [`randomart`] does for an empty label. The value is fixed-size and is built
/// and written without heap allocation.
///
/// ```
/// use visual_hashing::Randomart;
///
/// let art = Randomart::new(&[0x00, 0x01, 0x02, 0x03]);
/// assert_eq!(art.rows()[4], *b"        S        ");
/// assert_eq!(art.to_string().lines().count(), 11);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Randomart {
    /// The rendered cells, row by row. Every byte is printable ASCII.
    rows: [[u8; WIDTH]; HEIGHT],
}

impl Randomart {
    /// The number of columns in the grid.
    pub const WIDTH: usize = WIDTH;
    /// The number of rows in the grid.
    pub const HEIGHT: usize = HEIGHT;

    /// Walk `data` and render the grid.
    #[must_use]
    pub fn new(data: &[u8]) -> Self {
        let (mut rows, (x, y)) = walk(data);
        // The end mark is written first: where the walk ends on its start
        // square, the start mark wins.
        rows[y][x] = b'E';
        rows[START.1][START.0] = b'S';
        Self { rows }
    }

    /// The grid, row by row. Each cell is a printable ASCII byte: a ramp
    /// character, `S` for the start square or `E` for the end square.
    #[must_use]
    pub fn rows(&self) -> &[[u8; Self::WIDTH]; Self::HEIGHT] {
        &self.rows
    }

    /// The art with `label` in its header, as [`randomart`] writes it.
    ///
    /// An empty label gives the unlabelled header. The label is written as
    /// given, padded to 14 characters: it is not checked, escaped or
    /// truncated. Pass a single line of at most 14 characters from a trusted
    /// source.
    #[must_use]
    pub fn labelled<'a>(&'a self, label: &'a str) -> LabelledRandomart<'a> {
        LabelledRandomart { art: self, label }
    }
}

impl fmt::Display for Randomart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.labelled("").fmt(f)
    }
}

/// A [`Randomart`] with a header label, returned by [`Randomart::labelled`].
#[derive(Debug, Clone, Copy)]
pub struct LabelledRandomart<'a> {
    art: &'a Randomart,
    label: &'a str,
}

impl fmt::Display for LabelledRandomart<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.label.is_empty() {
            f.write_str(RULE)?;
        } else {
            write!(f, "+--[{:<14}]+", self.label)?;
        }
        for row in &self.art.rows {
            f.write_str("\n|")?;
            for &cell in row {
                f.write_char(char::from(cell))?;
            }
            f.write_char('|')?;
        }
        f.write_char('\n')?;
        f.write_str(RULE)
    }
}

/// The longest text a border holds, brackets included. `ssh-keygen` cuts a
/// longer text to this length.
const LABEL_FIELD: usize = WIDTH - 1;

/// The text of a border: a label in its brackets, cut to the field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Bracketed {
    text: [u8; LABEL_FIELD],
    len: usize,
}

impl Bracketed {
    /// `parts` joined inside one pair of brackets, cut to the field.
    fn cut(parts: &[&[u8]]) -> Self {
        let inner = parts.iter().flat_map(|part| part.iter().copied());
        let mut text = [0u8; LABEL_FIELD];
        let mut len = 0;
        for byte in core::iter::once(b'[')
            .chain(inner)
            .chain(core::iter::once(b']'))
            .take(LABEL_FIELD)
        {
            text[len] = byte;
            len += 1;
        }
        Self { text, len }
    }

    /// The text of the lower border.
    fn hash(label: &str) -> Result<Self, LabelError> {
        printable(label, LabelField::Hash)?;
        Ok(Self::cut(&[label.as_bytes()]))
    }

    /// The text of the upper border: the type and the size, or the type alone
    /// where both in their brackets are wider than the border.
    fn key(key_type: &str, key_bits: u32) -> Result<Self, LabelError> {
        printable(key_type, LabelField::KeyType)?;
        let mut digits = [0u8; 10];
        let mut first = digits.len();
        let mut rest = key_bits;
        loop {
            first -= 1;
            digits[first] = b"0123456789"[(rest % 10) as usize];
            rest /= 10;
            if rest == 0 {
                break;
            }
        }
        let size = &digits[first..];
        // Two brackets and a space surround the type and the size.
        Ok(if key_type.len() + size.len() + 3 > WIDTH {
            Self::cut(&[key_type.as_bytes()])
        } else {
            Self::cut(&[key_type.as_bytes(), b" ", size])
        })
    }

    /// Write a border: the text centred in a rule 17 columns wide, with the
    /// odd column to its right, between two corners.
    fn border(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let left = (WIDTH - self.len) / 2;
        f.write_char('+')?;
        for _ in 0..left {
            f.write_char('-')?;
        }
        for &byte in &self.text[..self.len] {
            f.write_char(char::from(byte))?;
        }
        for _ in left + self.len..WIDTH {
            f.write_char('-')?;
        }
        f.write_char('+')
    }
}

/// Refuse a label that holds a byte outside printable ASCII.
fn printable(label: &str, field: LabelField) -> Result<(), LabelError> {
    match label
        .bytes()
        .position(|byte| !(0x20..=0x7e).contains(&byte))
    {
        Some(index) => Err(LabelError { field, index }),
        None => Ok(()),
    }
}

/// A label of an [`SshRandomart`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LabelField {
    /// The key type, in the upper border.
    KeyType,
    /// The hash label, in the lower border.
    Hash,
}

/// Why [`SshRandomart::new`] refused a label: it holds a byte that is not
/// printable ASCII, such as a control character or part of a character
/// outside ASCII.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LabelError {
    field: LabelField,
    index: usize,
}

impl LabelError {
    /// The label that was refused.
    #[must_use]
    pub const fn field(&self) -> LabelField {
        self.field
    }

    /// The byte offset of the first refused byte in that label.
    #[must_use]
    pub const fn index(&self) -> usize {
        self.index
    }
}

impl fmt::Display for LabelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self.field {
            LabelField::KeyType => "key type",
            LabelField::Hash => "hash label",
        };
        write!(
            f,
            "the {name} holds a byte that is not printable ASCII at offset {}; use only the \
             characters from space to tilde",
            self.index
        )
    }
}

impl core::error::Error for LabelError {}

/// The randomart that `ssh-keygen -lv` prints, byte for byte.
///
/// Pass the digest of the fingerprint that `ssh-keygen` prints beside the
/// art: for a `SHA256:` fingerprint, the 32 bytes that the Base64 text after
/// the colon encodes. That digest is the hash of the public key blob, and for
/// a certificate the hash of the blob of the key it certifies. `key_type` and
/// `key_bits` are the type and the size that `ssh-keygen -l` prints, such as
/// `ED25519` and 256 or `RSA` and 2048, and `hash_label` is the text of the
/// lower border, such as `SHA256`.
///
/// The frame is 19 columns wide on all 11 lines. Each border holds a text in
/// square brackets, centred, with the odd column to its right:
///
/// - The upper border holds the type, a space and the size. Where that text
///   with its brackets is longer than 17 bytes, it holds the type alone, so
///   an Ed25519 certificate shows `[ED25519-CERT]`.
/// - The lower border holds the hash label.
/// - A text longer than 16 bytes with its brackets is cut to 16, which drops
///   the closing bracket: the type `MLDSA44-ED25519` shows `[MLDSA44-ED25519`.
///
/// A walk that ends on its start square shows `E` there.
///
/// This rendering is separate from [`Randomart`], whose frame and marks are
/// frozen and differ. Use this one to compare with `ssh-keygen` output.
///
/// The value is fixed-size and is built and written without heap allocation.
/// [`Display`](fmt::Display) writes the 11 lines joined by `\n`, with no
/// trailing newline.
///
/// ```
/// use visual_hashing::SshRandomart;
///
/// let digest: Vec<u8> = (0u8..16).collect();
/// let art = SshRandomart::new(&digest, "ED25519", 256, "SHA256")?;
/// let expected = "\
/// +--[ED25519 256]--+
/// |EX+.o.           |
/// |XO.  .           |
/// |o..   .          |
/// |       .         |
/// |        S        |
/// |                 |
/// |                 |
/// |                 |
/// |                 |
/// +----[SHA256]-----+";
/// assert_eq!(art.to_string(), expected);
/// assert!(SshRandomart::new(&digest, "ED25519\n", 256, "SHA256").is_err());
/// # Ok::<(), visual_hashing::LabelError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SshRandomart {
    rows: [[u8; WIDTH]; HEIGHT],
    upper: Bracketed,
    lower: Bracketed,
}

impl SshRandomart {
    /// Walk `digest` and frame the grid with the key type and size above and
    /// the hash label below.
    ///
    /// # Errors
    ///
    /// [`LabelError`] if `key_type` or `hash_label` holds a byte that is not
    /// printable ASCII, which covers every control character. The key type is
    /// checked first.
    pub fn new(
        digest: &[u8],
        key_type: &str,
        key_bits: u32,
        hash_label: &str,
    ) -> Result<Self, LabelError> {
        let upper = Bracketed::key(key_type, key_bits)?;
        let lower = Bracketed::hash(hash_label)?;
        let (mut rows, (x, y)) = walk(digest);
        // The start mark is written first: where the walk ends on its start
        // square, the end mark wins, as in OpenSSH.
        rows[START.1][START.0] = b'S';
        rows[y][x] = b'E';
        Ok(Self { rows, upper, lower })
    }

    /// The grid, row by row. Each cell is a printable ASCII byte: a ramp
    /// character, `S` for the start square or `E` for the end square.
    #[must_use]
    pub fn rows(&self) -> &[[u8; Randomart::WIDTH]; Randomart::HEIGHT] {
        &self.rows
    }
}

impl fmt::Display for SshRandomart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.upper.border(f)?;
        for row in &self.rows {
            f.write_str("\n|")?;
            for &cell in row {
                f.write_char(char::from(cell))?;
            }
            f.write_char('|')?;
        }
        f.write_char('\n')?;
        self.lower.border(f)
    }
}

/// Render the drunken-bishop fingerprint of `data` as text.
///
/// The result is eleven lines joined by `\n`, with no trailing newline: a
/// header, nine body rows and a footer. `label` annotates the header (for
/// example `"ED25519 256"`); pass `""` for none. The art is a function of
/// `data` alone.
///
/// The frame is not rectangular. A body row is 19 columns, the footer and the
/// unlabelled header are 18, and a labelled header is 20 for a label of up to
/// 14 characters and wider for a longer one. The label is written unchecked;
/// see [`Randomart::labelled`]. Pass a digest of at most 32 bytes as `data`;
/// see [`Randomart`].
///
/// ```
/// use visual_hashing::randomart;
///
/// let digest: Vec<u8> = (0u8..16).collect();
/// let expected = "\
/// +--[ED25519 256   ]+
/// |EX+.o.           |
/// |XO.  .           |
/// |o..   .          |
/// |       .         |
/// |        S        |
/// |                 |
/// |                 |
/// |                 |
/// |                 |
/// +----------------+";
/// assert_eq!(randomart(&digest, "ED25519 256"), expected);
/// ```
#[must_use]
pub fn randomart(data: &[u8], label: &str) -> String {
    Randomart::new(data).labelled(label).to_string()
}
