// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! A monochrome shape-mosaic fingerprint.
//!
//! 128 bits are drawn as 64 two-bit symbols in an 8 by 8 grid. Each symbol is
//! one of four black-and-white cell glyphs, so the picture does not depend on
//! a font, a colour theme or the host platform. A fixed bar outside the grid
//! marks the orientation.
//!
//! The scheme is separate from emojihash: it hashes under its own domain, and
//! neither rendering can be derived from the other.

use core::fmt;

/// The number of packed symbol bytes: 64 two-bit symbols.
const SYMBOL_BYTES: usize = 16;

/// The coordinate of each row and column of the grid, in SVG user units. A
/// cell is 8 units square. The grid starts 16 units from the top and left
/// edges of the picture: a quiet zone of 6 units, the 6-unit orientation bar
/// and a 4-unit gap. The coordinates are text so that writing a cell formats
/// no number.
const OFFSETS: [&str; Mosaic::SIDE] = ["16", "24", "32", "40", "48", "56", "64", "72"];

/// The fixed text before the black shapes. The picture is 96 units square: the
/// 64-unit grid with 16 units on every side. The first shape is the
/// orientation bar, along the left part of the top edge.
const SVG_HEAD: &str = "<rect width=\"96\" height=\"96\" fill=\"white\"/>\
<path fill=\"black\" d=\"M6 6h30v6h-30z";

/// One cell of a [`Mosaic`]: the glyph of a two-bit symbol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Glyph {
    /// Symbol `0`: a white cell.
    Empty,
    /// Symbol `1`: a black cell.
    Solid,
    /// Symbol `2`: the left half of the cell is black.
    LeftHalf,
    /// Symbol `3`: the top half of the cell is black.
    TopHalf,
}

impl Glyph {
    const fn from_symbol(symbol: u8) -> Self {
        match symbol & 0x3 {
            0 => Self::Empty,
            1 => Self::Solid,
            2 => Self::LeftHalf,
            _ => Self::TopHalf,
        }
    }

    /// The symbol this glyph draws, in `0..4`.
    #[must_use]
    pub const fn symbol(self) -> u8 {
        match self {
            Self::Empty => 0,
            Self::Solid => 1,
            Self::LeftHalf => 2,
            Self::TopHalf => 3,
        }
    }
}

/// A shape-mosaic fingerprint: 64 two-bit symbols in an 8 by 8 grid.
///
/// The symbols fill the grid row by row from the top left, and each byte of
/// [`symbols`](Self::symbols) holds four of them, most-significant bits first.
/// The grid is not mirrored and no bit is discarded, so all 128 bits are drawn.
///
/// There are 2^128 distinct pictures. That counts exact renderings; it is not
/// a measure of how reliably a person tells two pictures apart. A match by eye
/// does not prove that two identities are equal: compare the full digests.
///
/// The value is fixed-size and is built and written without heap allocation.
///
/// ```
/// use visual_hashing::{Glyph, Mosaic};
///
/// let digest = [0u8; 32];
/// let mosaic = Mosaic::from_digest(&digest);
/// assert_eq!(mosaic, Mosaic::from_symbols(*mosaic.symbols()));
///
/// let drawn = Mosaic::from_symbols([0b00_01_10_11; 16]);
/// assert_eq!(drawn.glyph(0, 0), Some(Glyph::Empty));
/// assert_eq!(drawn.glyph(0, 3), Some(Glyph::TopHalf));
/// assert_eq!(drawn.glyph(8, 0), None);
/// assert!(drawn.svg().to_string().starts_with("<svg "));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Mosaic {
    symbols: [u8; SYMBOL_BYTES],
}

impl Mosaic {
    /// The number of cells along each edge of the grid.
    pub const SIDE: usize = 8;

    /// The domain that [`from_digest`](Self::from_digest) hashes before the
    /// digest. It names the scheme and its version.
    pub const DOMAIN: &'static [u8] = b"visual-hashing/mosaic/1\0";

    /// Derive the mosaic of a 32-byte digest.
    ///
    /// The symbols are the first 16 bytes of the BLAKE3 extendable output of
    /// [`DOMAIN`](Self::DOMAIN) followed by `digest`.
    ///
    /// Pass the authoritative digest bytes. A caller that holds an identity as
    /// words, a prefix, an alias or hexadecimal text resolves it to those
    /// bytes first; fingerprinting another spelling draws an unrelated picture.
    #[must_use]
    pub fn from_digest(digest: &[u8; 32]) -> Self {
        let mut input = [0u8; Self::DOMAIN.len() + 32];
        let (domain, tail) = input.split_at_mut(Self::DOMAIN.len());
        domain.copy_from_slice(Self::DOMAIN);
        tail.copy_from_slice(digest);

        let mut symbols = [0u8; SYMBOL_BYTES];
        crate::blake3::hash_xof(&input, &mut symbols);
        Self { symbols }
    }

    /// Draw 16 symbol bytes that the caller derived.
    ///
    /// A caller with its own BLAKE3 computes the bytes that
    /// [`from_digest`](Self::from_digest) documents and passes them here; the
    /// two paths give equal values.
    #[must_use]
    pub const fn from_symbols(symbols: [u8; SYMBOL_BYTES]) -> Self {
        Self { symbols }
    }

    /// The 16 packed symbol bytes.
    #[must_use]
    pub const fn symbols(&self) -> &[u8; SYMBOL_BYTES] {
        &self.symbols
    }

    /// The glyph at `row` and `column`, counted from the top left, or `None`
    /// outside the grid.
    #[must_use]
    pub fn glyph(&self, row: usize, column: usize) -> Option<Glyph> {
        if row >= Self::SIDE || column >= Self::SIDE {
            return None;
        }
        let index = row * Self::SIDE + column;
        let byte = self.symbols[index / 4];
        Some(Glyph::from_symbol(byte >> (6 - 2 * (index % 4))))
    }

    /// The picture as SVG text.
    ///
    /// The text is a pure function of the symbols and the description. It is
    /// 96 user units square, draws explicit black shapes on an explicit white
    /// background, and refers to no font, stylesheet, script or other
    /// resource. It sets no size: the embedding page does. Its accessible name
    /// is the fixed title `Mosaic fingerprint`.
    #[must_use]
    pub fn svg(&self) -> MosaicSvg<'_> {
        MosaicSvg {
            mosaic: self,
            description: None,
        }
    }
}

/// The SVG form of a [`Mosaic`], returned by [`Mosaic::svg`].
///
/// [`Display`](fmt::Display) writes the document to any formatter. A sink that
/// refuses a write ends the rendering with that error.
#[derive(Debug, Clone, Copy)]
pub struct MosaicSvg<'a> {
    mosaic: &'a Mosaic,
    description: Option<&'a str>,
}

impl<'a> MosaicSvg<'a> {
    /// Attach a description, such as the exact canonical identity the picture
    /// stands for. It becomes the accessible description of the picture.
    ///
    /// The text is escaped, and a carriage return is written as a character
    /// reference so that an XML parser keeps it. A control character other
    /// than tab, line feed and carriage return is written as U+FFFD, as are
    /// U+FFFE and U+FFFF. The description does not change any drawn shape.
    #[must_use]
    pub const fn described(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }
}

/// Write `text` as XML character data.
fn write_escaped(f: &mut fmt::Formatter<'_>, text: &str) -> fmt::Result {
    for ch in text.chars() {
        match ch {
            '&' => f.write_str("&amp;")?,
            '<' => f.write_str("&lt;")?,
            '>' => f.write_str("&gt;")?,
            '\r' => f.write_str("&#13;")?,
            '\t' | '\n' => fmt::Write::write_char(f, ch)?,
            ch if ch.is_control() || matches!(ch, '\u{fffe}' | '\u{ffff}') => {
                fmt::Write::write_char(f, '\u{fffd}')?;
            }
            ch => fmt::Write::write_char(f, ch)?,
        }
    }
    Ok(())
}

impl fmt::Display for MosaicSvg<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 96 96\" role=\"img\" \
shape-rendering=\"crispEdges\"><title>Mosaic fingerprint</title>",
        )?;
        if let Some(description) = self.description {
            f.write_str("<desc>")?;
            write_escaped(f, description)?;
            f.write_str("</desc>")?;
        }
        f.write_str(SVG_HEAD)?;
        for (row, y) in OFFSETS.iter().enumerate() {
            for (column, x) in OFFSETS.iter().enumerate() {
                // The rectangle of the glyph, drawn from the cell's top left.
                let rectangle = match self.mosaic.glyph(row, column) {
                    None | Some(Glyph::Empty) => continue,
                    Some(Glyph::Solid) => "h8v8h-8z",
                    Some(Glyph::LeftHalf) => "h4v8h-4z",
                    Some(Glyph::TopHalf) => "h8v4h-8z",
                };
                f.write_str("M")?;
                f.write_str(x)?;
                f.write_str(" ")?;
                f.write_str(y)?;
                f.write_str(rectangle)?;
            }
        }
        f.write_str("\"/></svg>")
    }
}
