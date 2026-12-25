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
/// last is reserved for the end square. Matches OpenSSH's `augmentation_string`.
const VALUES: &[u8] = b" .o+=*BOX@%&#/^";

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
        let start = (WIDTH / 2, HEIGHT / 2);
        let mut counts = [[0u32; WIDTH]; HEIGHT];
        let (mut x, mut y) = start;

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
        // The end mark is written first: where the walk ends on its start
        // square, the start mark wins.
        rows[y][x] = b'E';
        rows[start.1][start.0] = b'S';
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
