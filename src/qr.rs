// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! A QR code that carries a complete 32-byte BLAKE3 identity.
//!
//! The symbol is a standard QR Code Model 2 symbol with every parameter fixed:
//! version 4 (33 by 33 modules), error-correction level Q, and one byte-mode
//! segment that holds the 37-byte payload. The mask is the one of the eight
//! standard masks with the lowest penalty score, and the lowest index among
//! equals. Nothing is chosen at run time but the mask, so one digest has one
//! symbol.
//!
//! A scanner recovers all 256 bits, where the other renderings ask a person to
//! compare a picture. The symbol is an encoding: it is not a hash, and its
//! error correction is not authentication.

use core::fmt;

/// Modules along each edge of a version 4 symbol.
const SIZE: usize = 33;

/// Data codewords in each of the two blocks of version 4 at level Q.
const BLOCK_DATA: usize = 24;

/// Error-correction codewords in each block.
const BLOCK_PARITY: usize = 26;

/// Codewords in the whole symbol: two blocks of data and parity.
const CODEWORDS: usize = 2 * (BLOCK_DATA + BLOCK_PARITY);

/// One bit for each module: `grid[row]` holds the row, and bit `column` of it
/// is the module.
type Grid = [u64; SIZE];

const fn set(grid: &mut Grid, row: usize, column: usize) {
    grid[row] |= 1 << column;
}

const fn get(grid: &Grid, row: usize, column: usize) -> bool {
    grid[row] >> column & 1 == 1
}

/// The modules that carry no data: where they are, and which are dark. The
/// format modules are reserved here and coloured by [`MASKS`].
struct Patterns {
    function: Grid,
    dark: Grid,
}

/// Draw a square pattern of concentric rings around a centre, as far as it
/// lies inside the symbol. `rings` has one bit for each distance from the
/// centre: a set bit is a dark ring.
const fn stamp(patterns: &mut Patterns, centre: (usize, usize), radius: isize, rings: u32) {
    let mut down = -radius;
    while down <= radius {
        let mut across = -radius;
        while across <= radius {
            let row = centre.0 as isize + down;
            let column = centre.1 as isize + across;
            if row >= 0 && row < SIZE as isize && column >= 0 && column < SIZE as isize {
                let distance = if down.abs() > across.abs() {
                    down.abs()
                } else {
                    across.abs()
                };
                let (row, column) = (row as usize, column as usize);
                set(&mut patterns.function, row, column);
                patterns.dark[row] &= !(1 << column);
                if rings >> distance & 1 == 1 {
                    set(&mut patterns.dark, row, column);
                }
            }
            across += 1;
        }
        down += 1;
    }
}

const PATTERNS: Patterns = {
    let mut patterns = Patterns {
        function: [0; SIZE],
        dark: [0; SIZE],
    };

    // The timing patterns: row 6 and column 6, dark at even positions.
    let mut i = 0;
    while i < SIZE {
        set(&mut patterns.function, 6, i);
        set(&mut patterns.function, i, 6);
        if i % 2 == 0 {
            set(&mut patterns.dark, 6, i);
            set(&mut patterns.dark, i, 6);
        }
        i += 1;
    }

    // A finder pattern in three corners: a dark centre of radius 1, a light
    // ring, a dark ring, and the light separator at distance 4.
    stamp(&mut patterns, (3, 3), 4, 0b01011);
    stamp(&mut patterns, (3, SIZE - 4), 4, 0b01011);
    stamp(&mut patterns, (SIZE - 4, 3), 4, 0b01011);

    // The one alignment pattern of version 4: a dark centre, a light ring and
    // a dark ring.
    stamp(&mut patterns, (SIZE - 7, SIZE - 7), 2, 0b101);

    // The two copies of the format bits, beside the finder patterns.
    let mut i = 0;
    while i <= 8 {
        set(&mut patterns.function, i, 8);
        set(&mut patterns.function, 8, i);
        i += 1;
    }
    let mut i = SIZE - 8;
    while i < SIZE {
        set(&mut patterns.function, i, 8);
        set(&mut patterns.function, 8, i);
        i += 1;
    }

    // The module that is always dark.
    set(&mut patterns.dark, SIZE - 8, 8);

    patterns
};

/// Version 4 leaves 807 modules for data: 100 codewords and 7 spare bits.
const _: () = {
    let mut free = 0;
    let mut row = 0;
    while row < SIZE {
        free += SIZE as u32 - PATTERNS.function[row].count_ones();
        row += 1;
    }
    assert!(free == 8 * CODEWORDS as u32 + 7);
};

/// One of the eight masks, ready to apply: `flip` inverts data modules, and
/// `fixed` holds the dark function modules with the format bits of this mask.
/// Each is held by rows and again by columns, so that scoring a candidate
/// reads its columns without turning the symbol.
struct Mask {
    flip: Grid,
    fixed: Grid,
    flip_columns: Grid,
    fixed_columns: Grid,
}

/// The same modules with rows and columns exchanged.
const fn transposed(grid: &Grid) -> Grid {
    let mut out = [0u64; SIZE];
    let mut row = 0;
    while row < SIZE {
        let mut column = 0;
        while column < SIZE {
            if get(grid, row, column) {
                set(&mut out, column, row);
            }
            column += 1;
        }
        row += 1;
    }
    out
}

/// Whether mask `index` inverts the module at `row` and `column`.
const fn inverts(index: usize, row: usize, column: usize) -> bool {
    let (x, y) = (column, row);
    match index {
        0 => (x + y) % 2 == 0,
        1 => y % 2 == 0,
        2 => x % 3 == 0,
        3 => (x + y) % 3 == 0,
        4 => (x / 3 + y / 2) % 2 == 0,
        5 => x * y % 2 + x * y % 3 == 0,
        6 => (x * y % 2 + x * y % 3) % 2 == 0,
        _ => ((x + y) % 2 + x * y % 3) % 2 == 0,
    }
}

/// The 15 format bits of level Q with mask `index`: five data bits, the ten
/// bits of their BCH(15, 5) check, and the fixed format mask.
const fn format_bits(index: usize) -> u32 {
    // Level Q is written as the two bits `11`.
    let data = ((0b11 << 3) | index as u32) << 10;
    // The check is the remainder of the data bits divided by the generator
    // `x^10 + x^8 + x^5 + x^4 + x^2 + x + 1`, by long division from the top.
    let mut remainder = data;
    let mut bit = 14;
    while bit >= 10 {
        if remainder >> bit & 1 == 1 {
            remainder ^= 0b101_0011_0111 << (bit - 10);
        }
        bit -= 1;
    }
    (data | remainder) ^ 0b101_0100_0001_0010
}

const MASKS: [Mask; 8] = {
    const EMPTY: Mask = Mask {
        flip: [0; SIZE],
        fixed: [0; SIZE],
        flip_columns: [0; SIZE],
        fixed_columns: [0; SIZE],
    };
    let mut masks = [EMPTY; 8];
    let mut index = 0;
    while index < 8 {
        let mut flip = [0; SIZE];
        let mut row = 0;
        while row < SIZE {
            let mut column = 0;
            while column < SIZE {
                if !get(&PATTERNS.function, row, column) && inverts(index, row, column) {
                    set(&mut flip, row, column);
                }
                column += 1;
            }
            row += 1;
        }

        let mut fixed = PATTERNS.dark;
        let bits = format_bits(index);
        let mut i = 0;
        while i < 15 {
            if bits >> i & 1 == 1 {
                // The first copy runs up column 8 and along row 8 around the
                // top-left finder pattern, passing over the timing patterns.
                let (row, column) = match i {
                    0..=5 => (i, 8),
                    6 => (7, 8),
                    7 => (8, 8),
                    8 => (8, 7),
                    _ => (8, 14 - i),
                };
                set(&mut fixed, row, column);
                // The second copy is split between the other two finders.
                let (row, column) = if i < 8 {
                    (8, SIZE - 1 - i)
                } else {
                    (SIZE - 15 + i, 8)
                };
                set(&mut fixed, row, column);
            }
            i += 1;
        }

        masks[index] = Mask {
            flip,
            fixed,
            flip_columns: transposed(&flip),
            fixed_columns: transposed(&fixed),
        };
        index += 1;
    }
    masks
};

/// Powers of the element 2 in the field of 256 elements that QR uses, whose
/// elements are polynomials over one bit reduced by `x^8 + x^4 + x^3 + x^2 + 1`:
/// `POWERS[i]` is 2 to the power `i`. The table is twice the length of the
/// cycle of 255, so that the sum of two logarithms indexes it without a
/// reduction.
const POWERS: [u8; 510] = {
    let mut powers = [0u8; 510];
    let mut value = 1u16;
    let mut i = 0;
    while i < 510 {
        powers[i] = value as u8;
        // Times `x`, then less the modulus where a ninth bit appears.
        value <<= 1;
        if value & 0x100 != 0 {
            value ^= 0x11D;
        }
        i += 1;
    }
    powers
};

/// Logarithms to base 2 in the field. The entry for 0, which has none, is
/// never read.
const LOGARITHMS: [u8; 256] = {
    let mut logarithms = [0u8; 256];
    let mut i = 0;
    while i < 255 {
        logarithms[POWERS[i] as usize] = i as u8;
        i += 1;
    }
    logarithms
};

/// The Reed-Solomon generator of degree 26, highest power first: the product
/// of `x + 2^i` for `i` from 0 to 25. Its leading coefficient is 1.
const GENERATOR: [u8; BLOCK_PARITY + 1] = {
    let mut generator = [0u8; BLOCK_PARITY + 1];
    generator[0] = 1;
    let mut degree = 0;
    while degree < BLOCK_PARITY {
        // Times `x + root`: each coefficient gains `root` times the one
        // before it. Going down keeps the one before unchanged until used.
        let root = degree;
        let mut i = degree + 1;
        while i > 0 {
            let before = generator[i - 1];
            if before != 0 {
                generator[i] ^= POWERS[LOGARITHMS[before as usize] as usize + root];
            }
            i -= 1;
        }
        degree += 1;
    }
    generator
};

/// The logarithm of each coefficient of [`GENERATOR`] after the leading 1.
/// None of them is 0.
const GENERATOR_LOGARITHMS: [u8; BLOCK_PARITY] = {
    let mut logarithms = [0u8; BLOCK_PARITY];
    let mut i = 0;
    while i < BLOCK_PARITY {
        assert!(GENERATOR[i + 1] != 0);
        logarithms[i] = LOGARITHMS[GENERATOR[i + 1] as usize];
        i += 1;
    }
    logarithms
};

/// The 26 error-correction codewords of one block of 24 data codewords: the
/// remainder of the data, as a polynomial raised by 26 powers, divided by the
/// generator.
fn parity(data: &[u8]) -> [u8; BLOCK_PARITY] {
    let mut work = [0u8; BLOCK_DATA + BLOCK_PARITY];
    work[..BLOCK_DATA].copy_from_slice(data);
    for lead in 0..BLOCK_DATA {
        // Subtract the multiple of the generator that clears the leading term.
        let factor = work[lead];
        if factor == 0 {
            continue;
        }
        let factor = usize::from(LOGARITHMS[usize::from(factor)]);
        for (slot, &coefficient) in work[lead + 1..].iter_mut().zip(&GENERATOR_LOGARITHMS) {
            *slot ^= POWERS[usize::from(coefficient) + factor];
        }
    }
    let mut remainder = [0u8; BLOCK_PARITY];
    remainder.copy_from_slice(&work[BLOCK_DATA..]);
    remainder
}

/// The 100 codewords of the symbol, in the order they are placed.
fn codewords(payload: &[u8; DigestQr::PAYLOAD_LEN]) -> [u8; CODEWORDS] {
    // The bit stream: the byte-mode indicator `0100`, the count as eight bits,
    // the payload, and the terminator `0000`. Each payload byte therefore
    // straddles two codewords. Pad codewords fill the rest.
    let mut data = [0u8; 2 * BLOCK_DATA];
    let count = DigestQr::PAYLOAD_LEN as u8;
    data[0] = 0x40 | count >> 4;
    data[1] = count << 4;
    for (i, &byte) in payload.iter().enumerate() {
        data[i + 1] |= byte >> 4;
        data[i + 2] = byte << 4;
    }
    for (slot, pad) in data[DigestQr::PAYLOAD_LEN + 2..]
        .iter_mut()
        .zip([0xEC, 0x11].into_iter().cycle())
    {
        *slot = pad;
    }

    // The two blocks are interleaved codeword by codeword, data before parity.
    let (first, second) = data.split_at(BLOCK_DATA);
    let (first_parity, second_parity) = (parity(first), parity(second));
    let mut out = [0u8; CODEWORDS];
    for i in 0..BLOCK_DATA {
        out[2 * i] = first[i];
        out[2 * i + 1] = second[i];
    }
    for i in 0..BLOCK_PARITY {
        out[2 * BLOCK_DATA + 2 * i] = first_parity[i];
        out[2 * BLOCK_DATA + 2 * i + 1] = second_parity[i];
    }
    out
}

/// Place the codeword bits in the data modules, unmasked, and return them by
/// rows and by columns. The path climbs and descends in columns two modules
/// wide from the bottom right, and skips the vertical timing pattern. The
/// seven spare modules stay light.
fn place(codewords: &[u8; CODEWORDS]) -> (Grid, Grid) {
    let mut rows = [0u64; SIZE];
    let mut columns = [0u64; SIZE];
    let mut bit = 0;
    let mut right = SIZE - 1;
    let mut upward = true;
    loop {
        for step in 0..SIZE {
            let row = if upward { SIZE - 1 - step } else { step };
            for column in [right, right - 1] {
                if bit < 8 * CODEWORDS && !get(&PATTERNS.function, row, column) {
                    if codewords[bit / 8] >> (7 - bit % 8) & 1 == 1 {
                        set(&mut rows, row, column);
                        set(&mut columns, column, row);
                    }
                    bit += 1;
                }
            }
        }
        upward = !upward;
        right = match right {
            1 => break,
            // Column 6 is the timing pattern; the pair to its left is 5 and 4.
            8 => 5,
            _ => right - 2,
        };
    }
    (rows, columns)
}

/// The penalty of one row or column for runs of five or more modules of one
/// colour, and for patterns that resemble a finder pattern.
///
/// `line` holds the dark modules. Every shift brings in zeros, which read as
/// light, so the light border around the symbol needs no padding.
fn line_penalty(line: u64) -> u32 {
    // A set bit in `same` joins two neighbours of one colour, so a run of five
    // is four set bits in a row. A run scores three points at five modules and
    // one more for each module beyond: two for the run and one for each place
    // in it where five modules start.
    let same = !(line ^ (line >> 1)) & ((1 << (SIZE - 1)) - 1);
    let fives = same & (same >> 1) & (same >> 2) & (same >> 3);
    let mut penalty = fives.count_ones() + 2 * (fives & !(fives << 1)).count_ones();

    // `dark[n - 1]` marks where `n` dark modules start, `wide[n - 1]` where
    // `3 * n` start, and `any[n - 1]` where at least one of the next `n`
    // modules is dark.
    let pair = line & (line >> 1);
    let three = pair & (line >> 2);
    let six = three & (three >> 3);
    let dark = [line, pair, three, three & (line >> 3)];
    let wide = [three, six, six & (three >> 6), six & (six >> 6)];
    let any = {
        let two = line | (line >> 1);
        let three = two | (line >> 2);
        [line, two, three, three | (line >> 3)]
    };

    // A finder-like pattern is dark, light, dark, light, dark in the ratio
    // 1:1:3:1:1 with exact run lengths, with light at least four units wide on
    // one side and at least one unit wide on the other. Each side that
    // qualifies counts once. The unit is at most four modules in 33.
    for unit in 1..=4 {
        let (n, i) = (unit as u32, unit - 1);
        let found = dark[i]
            & !(line << 1)
            & !(any[i] >> n)
            & (wide[i] >> (2 * n))
            & !(any[i] >> (5 * n))
            & (dark[i] >> (6 * n))
            & !(line >> (7 * n));
        if found == 0 {
            continue;
        }
        // Where a dark module lies within `4 * n` modules after, and within
        // `n` and `4 * n` modules before.
        let mut after = 0;
        let mut before = 0;
        let mut before_wide = 0;
        for step in 0..4 * n {
            after |= line >> (7 * n + step);
            before_wide |= line << (step + 1);
            if step < n {
                before |= line << (step + 1);
            }
        }
        let after_unit = !(any[i] >> (7 * n));
        penalty += 40 * (found & !before_wide & after_unit).count_ones();
        penalty += 40 * (found & !before & !after).count_ones();
    }
    penalty
}

/// The standard penalty score of a complete symbol, given by rows and by
/// columns.
fn penalty(rows: &Grid, columns: &Grid) -> u32 {
    let mut dark = 0;
    let mut score = 0;
    for (&row, &column) in rows.iter().zip(columns) {
        score += line_penalty(row) + line_penalty(column);
        dark += row.count_ones();
    }

    // Each two-by-two block of one colour.
    for pair in rows.windows(2) {
        let (upper, lower) = (pair[0], pair[1]);
        let blocks = !(upper ^ upper >> 1) & !(lower ^ lower >> 1) & !(upper ^ lower);
        score += 3 * (blocks & ((1 << (SIZE - 1)) - 1)).count_ones();
    }

    // Ten points for each whole five percent the dark share is from one half.
    let total = (SIZE * SIZE) as u32;
    let excess = (20 * dark).abs_diff(10 * total);
    score + 10 * (excess.div_ceil(total).saturating_sub(1))
}

/// The data modules under a mask, with the function modules of that mask.
fn applied(data: &Grid, flip: &Grid, fixed: &Grid) -> Grid {
    core::array::from_fn(|line| (data[line] ^ flip[line]) | fixed[line])
}

/// Why a payload was refused by [`DigestQr::parse_payload`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PayloadError {
    /// The bytes do not begin with [`DigestQr::MAGIC`]: the scanned symbol is
    /// not an identity symbol, or the scanner did not return the raw bytes.
    WrongMagic,
    /// The payload states a version other than
    /// [`DigestQr::PAYLOAD_VERSION`]. A reader of that version is needed.
    UnsupportedVersion {
        /// The version byte found.
        found: u8,
    },
    /// The payload is not [`DigestQr::PAYLOAD_LEN`] bytes long. A scanner that
    /// returns text can drop zero bytes or substitute characters, and that
    /// often changes the length; use one that returns the raw bytes.
    WrongLength {
        /// The number of bytes found.
        found: usize,
    },
}

impl fmt::Display for PayloadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongMagic => f.write_str(
                "the payload does not begin with the bytes `B3ID`; scan an identity symbol with \
                 a decoder that returns raw bytes",
            ),
            Self::UnsupportedVersion { found } => write!(
                f,
                "the payload has version {found}; this reader handles version {}",
                DigestQr::PAYLOAD_VERSION
            ),
            Self::WrongLength { found } => write!(
                f,
                "the payload is {found} bytes long; a version {} payload is exactly {} bytes, so \
                 use a decoder that returns raw bytes",
                DigestQr::PAYLOAD_VERSION,
                DigestQr::PAYLOAD_LEN
            ),
        }
    }
}

impl core::error::Error for PayloadError {}

/// A QR code of one 32-byte BLAKE3 identity.
///
/// The payload is the four bytes `B3ID`, the version byte `0x01` and the 32
/// digest bytes in their own order: 37 bytes, nothing else. The digest is not
/// hashed again, so two callers that hold the same digest draw the same
/// symbol. Pass the authoritative digest bytes: a caller that holds the
/// identity as words, a prefix or an alias resolves it to those bytes first
/// and rejects one it cannot resolve.
///
/// The symbol is version 4 at error-correction level Q in byte mode, with the
/// standard mask of lowest penalty. Reading it back needs a QR decoder that
/// returns the raw payload bytes. A scanner that shows text is not that
/// interface, because the digest is not text.
///
/// Scanning proves only that two symbols carry the same bytes. Compare the
/// recovered digest with the expected digest in full, and verify content
/// against the digest as before: the error correction of the symbol repairs
/// damage and authenticates nothing.
///
/// The value is fixed-size and is built and written without heap allocation.
///
/// ```
/// use visual_hashing::DigestQr;
///
/// let digest = [0x5a; 32];
/// let qr = DigestQr::new(&digest);
/// assert_eq!(qr.payload()[..5], *b"B3ID\x01");
/// assert_eq!(qr.module(0, 0), Some(true));
/// assert_eq!(qr.module(33, 0), None);
///
/// // What a scanner returns is parsed strictly and compared in full.
/// let scanned: &[u8] = qr.payload();
/// assert_eq!(DigestQr::parse_payload(scanned), Ok(digest));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DigestQr {
    payload: [u8; Self::PAYLOAD_LEN],
    mask: u8,
    rows: Grid,
}

impl DigestQr {
    /// The number of modules along each edge of the symbol.
    pub const SIZE: usize = SIZE;

    /// The width of the light border that a rendering keeps on every side, in
    /// modules.
    pub const QUIET_ZONE: usize = 4;

    /// The bytes that begin every payload.
    pub const MAGIC: [u8; 4] = *b"B3ID";

    /// The payload version this crate writes and reads.
    pub const PAYLOAD_VERSION: u8 = 1;

    /// The length of a payload in bytes: magic, version and digest.
    pub const PAYLOAD_LEN: usize = 37;

    /// Encode a 32-byte digest.
    #[must_use]
    pub fn new(digest: &[u8; 32]) -> Self {
        let mut payload = [0u8; Self::PAYLOAD_LEN];
        payload[..4].copy_from_slice(&Self::MAGIC);
        payload[4] = Self::PAYLOAD_VERSION;
        payload[5..].copy_from_slice(digest);

        let (data, data_columns) = place(&codewords(&payload));
        let mut best = (u32::MAX, 0, [0u64; SIZE]);
        for (index, mask) in MASKS.iter().enumerate() {
            let rows = applied(&data, &mask.flip, &mask.fixed);
            let columns = applied(&data_columns, &mask.flip_columns, &mask.fixed_columns);
            let score = penalty(&rows, &columns);
            if score < best.0 {
                best = (score, index as u8, rows);
            }
        }
        Self {
            payload,
            mask: best.1,
            rows: best.2,
        }
    }

    /// The 37 payload bytes the symbol carries.
    #[must_use]
    pub const fn payload(&self) -> &[u8; Self::PAYLOAD_LEN] {
        &self.payload
    }

    /// The index of the mask the symbol uses, in `0..8`.
    #[must_use]
    pub const fn mask(&self) -> u8 {
        self.mask
    }

    /// Whether the module at `row` and `column`, counted from the top left of
    /// the symbol, is dark. `None` outside the symbol. The quiet zone is not
    /// part of the symbol.
    #[must_use]
    pub const fn module(&self, row: usize, column: usize) -> Option<bool> {
        if row >= SIZE || column >= SIZE {
            return None;
        }
        Some(get(&self.rows, row, column))
    }

    /// Recover the digest from payload bytes that a scanner returned.
    ///
    /// The bytes are taken as they are: no text decoding, trimming or repair.
    /// A payload of the right form is accepted whatever its digest bytes are,
    /// so bytes that a scanner altered without changing the form come back as
    /// another digest. Compare the result with the expected digest in full.
    ///
    /// # Errors
    ///
    /// [`PayloadError::WrongLength`] if fewer than five bytes are given, so
    /// that no header can be read. Otherwise [`PayloadError::WrongMagic`] if
    /// the first four bytes are not [`MAGIC`](Self::MAGIC), then
    /// [`PayloadError::UnsupportedVersion`] if the fifth is not
    /// [`PAYLOAD_VERSION`](Self::PAYLOAD_VERSION), then
    /// [`PayloadError::WrongLength`] if the length is not
    /// [`PAYLOAD_LEN`](Self::PAYLOAD_LEN).
    pub fn parse_payload(bytes: &[u8]) -> Result<[u8; 32], PayloadError> {
        let wrong_length = PayloadError::WrongLength { found: bytes.len() };
        let (header, digest) = bytes.split_at_checked(5).ok_or(wrong_length)?;
        if header[..4] != Self::MAGIC {
            return Err(PayloadError::WrongMagic);
        }
        if header[4] != Self::PAYLOAD_VERSION {
            return Err(PayloadError::UnsupportedVersion { found: header[4] });
        }
        digest.try_into().map_err(|_| wrong_length)
    }

    /// The symbol as SVG text.
    ///
    /// The text is a pure function of the digest, the scale and the captions.
    /// One user unit is one module. The picture is 41 units wide: the symbol
    /// and its quiet zone of four modules on every side, as explicit black
    /// shapes on an explicit white background. It refers to no stylesheet,
    /// script or other resource. Unless [`scaled`](DigestQrSvg::scaled) is
    /// used it sets no size: the embedding page does, and gives every module
    /// the same whole number of device pixels, at least four.
    #[must_use]
    pub const fn svg(&self) -> DigestQrSvg<'_> {
        DigestQrSvg {
            qr: self,
            scale: 0,
            captions: &[],
        }
    }
}

/// The SVG form of a [`DigestQr`], returned by [`DigestQr::svg`].
///
/// [`Display`](fmt::Display) writes the document to any formatter. A sink that
/// refuses a write ends the rendering with that error.
#[derive(Debug, Clone, Copy)]
pub struct DigestQrSvg<'a> {
    qr: &'a DigestQr,
    scale: u16,
    captions: &'a [&'a str],
}

impl<'a> DigestQrSvg<'a> {
    /// Give the picture a size of `pixels_per_module` pixels for each user
    /// unit, as `width` and `height` attributes. A scale of 0 sets no size,
    /// which is the default.
    ///
    /// Four pixels for each module is the documented minimum: damaged and
    /// low-contrast images were checked only at that scale. The symbol with
    /// its quiet zone is then 164 pixels square.
    #[must_use]
    pub const fn scaled(mut self, pixels_per_module: u16) -> Self {
        self.scale = pixels_per_module;
        self
    }

    /// Write lines of text below the picture, such as a label and the full
    /// canonical identity.
    ///
    /// Each line belongs to a strip that is added to the height of the
    /// picture, below the symbol and its quiet zone, and changes neither the
    /// payload nor any module. The symbol and its quiet zone are painted
    /// after the text, so a glyph that reaches above the strip, such as a
    /// letter under stacked marks, is covered and never covers a module. The text is escaped: a carriage return is
    /// written as a character reference, and a control character other than
    /// tab, line feed and carriage return is written as U+FFFD, as are U+FFFE
    /// and U+FFFF.
    ///
    /// The lines are set in the generic `monospace` font of the viewer, two
    /// modules high and centred. The caller breaks the lines: about 32
    /// characters fit across the picture, and a longer line is cut off at its
    /// edges.
    #[must_use]
    pub const fn captioned(mut self, lines: &'a [&'a str]) -> Self {
        self.captions = lines;
        self
    }

    /// The height of the picture in user units: the symbol with its quiet
    /// zone, three units for each caption line and one below the last.
    fn height(&self) -> u64 {
        let lines = u64::try_from(self.captions.len()).unwrap_or(u64::MAX);
        let strip = if lines == 0 {
            0
        } else {
            lines.saturating_mul(CAPTION_PITCH).saturating_add(1)
        };
        EXTENT.saturating_add(strip)
    }
}

/// The edge of the picture without captions, in user units: the symbol and
/// the quiet zone on both sides.
const EXTENT: u64 = (SIZE + 2 * DigestQr::QUIET_ZONE) as u64;

/// The distance between caption baselines, in user units.
const CAPTION_PITCH: u64 = 3;

/// The path text below holds the quiet zone as written numbers.
const _: () = assert!(DigestQr::QUIET_ZONE == 4);

/// One fixed piece of path text for each number it can hold, so that writing
/// a module formats no number and each run of modules is two writes.
macro_rules! pieces {
    ($before:literal, $after:literal; $($number:literal)*) => {
        [$(concat!($before, $number, $after)),*]
    };
}

/// `RECTANGLES[n - 1]` draws a rectangle `n` units wide and one high from the
/// pen, and leaves the pen where it started.
const RECTANGLES: [&str; SIZE] = [
    "h1v1h-1z",
    "h2v1h-2z",
    "h3v1h-3z",
    "h4v1h-4z",
    "h5v1h-5z",
    "h6v1h-6z",
    "h7v1h-7z",
    "h8v1h-8z",
    "h9v1h-9z",
    "h10v1h-10z",
    "h11v1h-11z",
    "h12v1h-12z",
    "h13v1h-13z",
    "h14v1h-14z",
    "h15v1h-15z",
    "h16v1h-16z",
    "h17v1h-17z",
    "h18v1h-18z",
    "h19v1h-19z",
    "h20v1h-20z",
    "h21v1h-21z",
    "h22v1h-22z",
    "h23v1h-23z",
    "h24v1h-24z",
    "h25v1h-25z",
    "h26v1h-26z",
    "h27v1h-27z",
    "h28v1h-28z",
    "h29v1h-29z",
    "h30v1h-30z",
    "h31v1h-31z",
    "h32v1h-32z",
    "h33v1h-33z",
];

/// `STEPS[n - 1]` moves the pen `n` units to the right.
const STEPS: [&str; SIZE] = pieces!("m", " 0"; 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33);

/// `STARTS[column]` moves the pen to the left edge of a column of the symbol,
/// past the quiet zone, and `ROWS[row]` completes the move with the top edge
/// of a row.
const STARTS: [&str; SIZE] = pieces!("M", " "; 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36);
const ROWS: [&str; SIZE] = pieces!("", ""; 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36);

impl fmt::Display for DigestQrSvg<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let height = self.height();
        write!(
            f,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {EXTENT} {height}\""
        )?;
        if self.scale != 0 {
            let scale = u64::from(self.scale);
            write!(
                f,
                " width=\"{}\" height=\"{}\"",
                EXTENT * scale,
                height.saturating_mul(scale)
            )?;
        }
        write!(
            f,
            " role=\"img\"><title>QR code of a BLAKE3 identity</title>\
<rect width=\"{EXTENT}\" height=\"{height}\" fill=\"white\"/>"
        )?;

        // The captions come first and the ground of the symbol is painted
        // over them, so that no glyph reaches the quiet zone or a module.
        let mut baseline = EXTENT + 2;
        for line in self.captions {
            write!(
                f,
                "<text x=\"20.5\" y=\"{baseline}\" font-family=\"monospace\" font-size=\"2\" \
text-anchor=\"middle\" fill=\"black\">"
            )?;
            crate::xml::write_text(f, line)?;
            f.write_str("</text>")?;
            baseline = baseline.saturating_add(CAPTION_PITCH);
        }
        if !self.captions.is_empty() {
            write!(
                f,
                "<rect width=\"{EXTENT}\" height=\"{EXTENT}\" fill=\"white\"/>"
            )?;
        }
        f.write_str("<path fill=\"black\" shape-rendering=\"crispEdges\" d=\"")?;

        // Each run of dark modules in a row is one rectangle, one unit high.
        // The first of a row is placed absolutely and the others relative to
        // the start of the one before, where closing a rectangle leaves the
        // pen.
        for (row, &line) in self.qr.rows.iter().enumerate() {
            let mut rest = line;
            let mut previous = None;
            while rest != 0 {
                let start = rest.trailing_zeros() as usize;
                let length = (rest >> start).trailing_ones() as usize;
                rest &= !(((1u64 << length) - 1) << start);
                match previous {
                    None => {
                        f.write_str(STARTS[start])?;
                        f.write_str(ROWS[row])?;
                    }
                    Some(previous) => f.write_str(STEPS[start - previous - 1])?,
                }
                f.write_str(RECTANGLES[length - 1])?;
                previous = Some(start);
            }
        }
        f.write_str("\"/></svg>")
    }
}

#[cfg(test)]
mod tests {
    use super::{line_penalty, SIZE};

    /// The line rule stated by run lengths: three points for a run of five
    /// and one for each module more, and forty for each light flank of a
    /// 1:1:3:1:1 pattern that is four units wide while the other is one.
    fn by_runs(line: u64) -> u32 {
        let mut runs = std::vec![0u32];
        let mut dark = false;
        for i in 0..SIZE {
            if (line >> i & 1 == 1) != dark {
                runs.push(0);
                dark = !dark;
            }
            *runs.last_mut().expect("a run") += 1;
        }
        let mut penalty: u32 = runs
            .iter()
            .filter(|&&run| run >= 5)
            .map(|run| run - 2)
            .sum();
        if dark {
            runs.push(0);
        }
        // The border is light without limit.
        runs[0] += 1000;
        *runs.last_mut().expect("a run") += 1000;
        for first in (1..runs.len().saturating_sub(5)).step_by(2) {
            let unit = runs[first];
            if runs[first + 1..first + 5] == [unit, 3 * unit, unit, unit] {
                let (before, after) = (runs[first - 1], runs[first + 5]);
                penalty += 40 * u32::from(before >= 4 * unit && after >= unit);
                penalty += 40 * u32::from(after >= 4 * unit && before >= unit);
            }
        }
        penalty
    }

    /// INVARIANT: the bit-parallel line score equals the rule stated by run
    /// lengths, for lines with short runs, long runs and planted patterns of
    /// every unit at every offset.
    #[test]
    fn line_score_equals_the_rule_by_runs() {
        let limit = (1u64 << SIZE) - 1;
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let mut finder_like = 0;
        for _ in 0..50_000 {
            let (a, b, c) = (next(), next(), next());
            // Even bits, mostly dark, mostly light, and long runs.
            for line in [a, a | b, a & b, a & (a >> 1) & b, (a | (a >> 1)) | b & c] {
                let line = line & limit;
                assert_eq!(line_penalty(line), by_runs(line), "line {line:033b}");
            }
        }
        for unit in 1..=4u32 {
            // Dark, light, three dark, light, dark, each `unit` wide.
            let mut pattern = 0u64;
            for position in 0..7 * unit {
                if !matches!(position / unit, 1 | 5) {
                    pattern |= 1 << position;
                }
            }
            for offset in 0..=SIZE as u32 - 7 * unit {
                for _ in 0..2_000 {
                    // Noise that leaves some lines with clear flanks.
                    let noise = next() & next() & next();
                    let window = ((1u64 << (7 * unit)) - 1) << offset;
                    let line = ((noise & !window) | (pattern << offset)) & limit;
                    let score = line_penalty(line);
                    assert_eq!(score, by_runs(line), "line {line:033b}");
                    finder_like += u32::from(score >= 40);
                }
            }
        }
        assert!(finder_like > 10_000, "the planted patterns must score");
    }
}
