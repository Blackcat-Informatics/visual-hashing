// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! The renderings and the fingerprint check of `visual-hashing` as exports of
//! a WebAssembly module.
//!
//! `js/visual-hashing.mjs` wraps these exports for JavaScript and is the
//! interface a program uses. This file states the interface below it.
//!
//! # Memory
//!
//! The module owns four input slots and one output buffer. The caller asks for
//! a slot of a length with `vh_input`, which returns the address of that many
//! bytes in the exported `memory`, or zero when the slot does not exist, the
//! length is above 268435456 or the memory cannot grow. The caller writes the bytes there and then calls an
//! operation. An operation reads the slots that its description names, so the
//! caller fills each of those before the call. Text is UTF-8.
//!
//! An operation returns a status. Status 0 is success, and the result is the
//! `vh_output_len` bytes at `vh_output_ptr`. Any other status is a refusal:
//! the output holds a message in UTF-8, and `vh_detail` gives the number that
//! the status documents, such as a byte offset. An address is valid until the
//! next call into the module.
//!
//! A result that grows with its input is written with allocations that can
//! fail, and a failure is the refusal `Memory`. The limit on a slot keeps the
//! memory that the small allocations need.
//!
//! # Unsafe code
//!
//! The module holds no `unsafe` block and reads no raw pointer: it reads and
//! writes its own vectors, and the caller reaches them through the exported
//! memory. The one use of the `unsafe_code` lint is the `#[no_mangle]`
//! attribute that names each export, which the `export!` macro writes on a
//! function that only calls a safe one.

#![deny(unsafe_code)]

use std::fmt::{self, Display, Write as _};
use std::sync::{Mutex, MutexGuard, PoisonError};

use visual_hashing::{
    emoji_indices, emojihash, emojihash_labels, DigestQr, EmojiHash, LabelError, LabelField,
    LengthError, Mosaic, ParseError, PayloadError, Randomart, SshRandomart, DEFAULT_LENGTH,
};

/// The number of input slots.
const SLOTS: usize = 4;

/// The largest fingerprint length an operation accepts, as in the
/// command-line tool. It bounds the memory one call takes.
const MAX_LENGTH: u32 = 1024;

/// The largest input slot, in bytes: 256 MiB. Four full slots leave three
/// quarters of a 32-bit address space to the results.
const MAX_INPUT: usize = 1 << 28;

/// The status of an operation. `js/visual-hashing.mjs` names each in the same
/// order.
#[derive(Clone, Copy)]
enum Status {
    /// A text slot is not UTF-8. The detail is the offset of the first bad byte.
    InvalidUtf8 = 1,
    /// A digest is not 32 bytes. The detail is its length.
    DigestLength = 2,
    /// Mosaic symbols are not 16 bytes. The detail is their length.
    SymbolsLength = 3,
    /// A fingerprint length is outside the range the operation accepts.
    Length = 4,
    /// A fingerprint text holds no symbol.
    FingerprintEmpty = 5,
    /// A fingerprint text holds more than 64 symbols.
    FingerprintTooLong = 6,
    /// A fingerprint text mixes emoji and names.
    FingerprintMixedForms = 7,
    /// A fingerprint text holds an unknown symbol. The detail is its byte
    /// offset in the UTF-8 text.
    FingerprintUnknownSymbol = 8,
    /// A fingerprint text is refused for a reason this module does not name.
    Fingerprint = 9,
    /// The key type holds a byte that is not printable ASCII. The detail is
    /// its offset.
    LabelKeyType = 10,
    /// The hash label holds a byte that is not printable ASCII. The detail is
    /// its offset.
    LabelHash = 11,
    /// A label is refused for a reason this module does not name.
    Label = 12,
    /// A payload does not begin with the magic bytes.
    WrongMagic = 13,
    /// A payload states another version. The detail is that version.
    UnsupportedVersion = 14,
    /// A payload has the wrong length. The detail is its length.
    WrongLength = 15,
    /// A payload is refused for a reason this module does not name.
    Payload = 16,
    /// A scale is above 65535.
    Scale = 17,
    /// The caption slot is not a sequence of length-prefixed lines.
    Captions = 18,
    /// The module has no memory for the result.
    Memory = 19,
}

/// Why an operation is refused.
struct Refusal {
    status: Status,
    detail: usize,
    message: String,
}

impl Refusal {
    fn new(status: Status, detail: usize, message: impl ToString) -> Self {
        Self {
            status,
            detail,
            message: message.to_string(),
        }
    }
}

impl Refusal {
    fn memory() -> Self {
        Self::new(Status::Memory, 0, "the module has no memory for the result")
    }
}

/// A byte sink whose growth can fail, so that a result too large for the
/// memory is a refusal.
struct Sink(Vec<u8>);

impl fmt::Write for Sink {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.0.try_reserve(text.len()).map_err(|_| fmt::Error)?;
        self.0.extend_from_slice(text.as_bytes());
        Ok(())
    }
}

/// The text of a value, for a result that grows with its input.
fn text_of(value: impl Display) -> Result<Vec<u8>, Refusal> {
    let mut sink = Sink(Vec::new());
    write!(sink, "{value}").map_err(|_| Refusal::memory())?;
    Ok(sink.0)
}

impl From<LengthError> for Refusal {
    fn from(error: LengthError) -> Self {
        Self::new(Status::Length, 0, error)
    }
}

impl From<ParseError> for Refusal {
    fn from(error: ParseError) -> Self {
        let (status, detail) = match error {
            ParseError::Empty => (Status::FingerprintEmpty, 0),
            ParseError::TooLong => (Status::FingerprintTooLong, 0),
            ParseError::MixedForms => (Status::FingerprintMixedForms, 0),
            ParseError::UnknownSymbol { at } => (Status::FingerprintUnknownSymbol, at),
            _ => (Status::Fingerprint, 0),
        };
        Self::new(status, detail, error)
    }
}

impl From<LabelError> for Refusal {
    fn from(error: LabelError) -> Self {
        let status = match error.field() {
            LabelField::KeyType => Status::LabelKeyType,
            LabelField::Hash => Status::LabelHash,
            _ => Status::Label,
        };
        Self::new(status, error.index(), error)
    }
}

impl From<PayloadError> for Refusal {
    fn from(error: PayloadError) -> Self {
        let (status, detail) = match error {
            PayloadError::WrongMagic => (Status::WrongMagic, 0),
            PayloadError::UnsupportedVersion { found } => {
                (Status::UnsupportedVersion, usize::from(found))
            }
            PayloadError::WrongLength { found } => (Status::WrongLength, found),
            _ => (Status::Payload, 0),
        };
        Self::new(status, detail, error)
    }
}

/// The input slots, as an operation reads them.
struct Inputs([Vec<u8>; SLOTS]);

impl Inputs {
    fn bytes(&self, slot: usize) -> &[u8] {
        &self.0[slot]
    }

    fn text(&self, slot: usize) -> Result<&str, Refusal> {
        std::str::from_utf8(self.bytes(slot)).map_err(|error| {
            Refusal::new(
                Status::InvalidUtf8,
                error.valid_up_to(),
                format_args!("input {slot} is not UTF-8: {error}"),
            )
        })
    }

    fn digest(&self, slot: usize) -> Result<[u8; 32], Refusal> {
        let bytes = self.bytes(slot);
        bytes.try_into().map_err(|_| {
            Refusal::new(
                Status::DigestLength,
                bytes.len(),
                format_args!("a digest is 32 bytes; found {}", bytes.len()),
            )
        })
    }

    fn symbols(&self, slot: usize) -> Result<[u8; 16], Refusal> {
        let bytes = self.bytes(slot);
        bytes.try_into().map_err(|_| {
            Refusal::new(
                Status::SymbolsLength,
                bytes.len(),
                format_args!("mosaic symbols are 16 bytes; found {}", bytes.len()),
            )
        })
    }

    /// The caption lines of a slot: each line is its length in bytes as four
    /// little-endian bytes, followed by that many bytes of UTF-8.
    fn captions(&self, slot: usize) -> Result<Vec<&str>, Refusal> {
        let malformed = || {
            Refusal::new(
                Status::Captions,
                0,
                "the captions are not length-prefixed lines",
            )
        };
        let mut rest = self.bytes(slot);
        let mut lines = Vec::new();
        while !rest.is_empty() {
            let (prefix, tail) = rest.split_first_chunk::<4>().ok_or_else(malformed)?;
            let len = usize::try_from(u32::from_le_bytes(*prefix)).map_err(|_| malformed())?;
            let (line, tail) = tail.split_at_checked(len).ok_or_else(malformed)?;
            let line = std::str::from_utf8(line).map_err(|error| {
                Refusal::new(
                    Status::InvalidUtf8,
                    error.valid_up_to(),
                    format_args!("caption {} is not UTF-8: {error}", lines.len()),
                )
            })?;
            lines.try_reserve(1).map_err(|_| Refusal::memory())?;
            lines.push(line);
            rest = tail;
        }
        Ok(lines)
    }
}

/// Everything the module keeps between calls.
struct State {
    inputs: Inputs,
    output: Vec<u8>,
    detail: u32,
}

static STATE: Mutex<State> = Mutex::new(State {
    inputs: Inputs([Vec::new(), Vec::new(), Vec::new(), Vec::new()]),
    output: Vec::new(),
    detail: 0,
});

/// The state. A WebAssembly instance runs one call at a time, so the lock is
/// free. Taking a poisoned lock as it is keeps this function without a panic.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Run one operation and leave its result, or its refusal, in the output.
fn run(operation: impl FnOnce(&Inputs) -> Result<Vec<u8>, Refusal>) -> i32 {
    let mut state = state();
    let state = &mut *state;
    // The last result is freed before the next one is built.
    state.output = Vec::new();
    match operation(&state.inputs) {
        Ok(output) => {
            state.output = output;
            state.detail = 0;
            0
        }
        Err(refusal) => {
            state.output = refusal.message.into_bytes();
            state.detail = u32::try_from(refusal.detail).unwrap_or(u32::MAX);
            refusal.status as i32
        }
    }
}

/// A fingerprint length for the functions that accept any length.
fn free_length(length: u32) -> Result<usize, Refusal> {
    let refusal = || {
        Refusal::new(
            Status::Length,
            0,
            format_args!("this module writes at most {MAX_LENGTH} symbols"),
        )
    };
    if length > MAX_LENGTH {
        return Err(refusal());
    }
    usize::try_from(length).map_err(|_| refusal())
}

/// A fingerprint length for [`EmojiHash`]; a length it cannot hold is refused
/// by [`EmojiHash::new`] itself.
fn value_length(length: u32) -> usize {
    usize::try_from(length).unwrap_or(usize::MAX)
}

mod operations {
    //! The safe function behind each export.

    use super::{
        emoji_indices, emojihash, emojihash_labels, free_length, run, state, text_of, value_length,
        DigestQr, EmojiHash, Mosaic, Randomart, Refusal, SshRandomart, Status, DEFAULT_LENGTH,
        MAX_INPUT,
    };

    pub fn input(slot: u32, len: u32) -> *mut u8 {
        let mut state = state();
        let slot = usize::try_from(slot).ok();
        let Some(buffer) = slot.and_then(|slot| state.inputs.0.get_mut(slot)) else {
            return std::ptr::null_mut();
        };
        // The bytes the slot held are freed before the new ones are taken.
        drop(std::mem::take(buffer));
        let Some(len) = usize::try_from(len).ok().filter(|&len| len <= MAX_INPUT) else {
            return std::ptr::null_mut();
        };
        if buffer.try_reserve_exact(len).is_err() {
            return std::ptr::null_mut();
        }
        buffer.resize(len, 0);
        buffer.as_mut_ptr()
    }

    pub fn output_ptr() -> *const u8 {
        state().output.as_ptr()
    }

    pub fn output_len() -> u32 {
        // A length the module can hold fits its 32-bit address space.
        u32::try_from(state().output.len()).unwrap_or(u32::MAX)
    }

    pub fn detail() -> u32 {
        state().detail
    }

    pub fn default_length() -> u32 {
        u32::try_from(DEFAULT_LENGTH).unwrap_or(u32::MAX)
    }

    pub fn emoji(length: u32) -> i32 {
        run(|inputs| Ok(emojihash(inputs.bytes(0), free_length(length)?).into_bytes()))
    }

    pub fn labels(length: u32) -> i32 {
        run(|inputs| Ok(emojihash_labels(inputs.bytes(0), free_length(length)?).into_bytes()))
    }

    pub fn indices(length: u32) -> i32 {
        run(|inputs| {
            Ok(emoji_indices(inputs.bytes(0), free_length(length)?)
                .into_iter()
                // Every symbol is below 64.
                .map(|symbol| u8::try_from(symbol).unwrap_or(u8::MAX))
                .collect())
        })
    }

    pub fn pairs(length: u32) -> i32 {
        run(|inputs| {
            let hash = EmojiHash::new(inputs.bytes(0), value_length(length))?;
            Ok(hash.paired().to_string().into_bytes())
        })
    }

    pub fn parse_fingerprint() -> i32 {
        run(|inputs| {
            let hash: EmojiHash = inputs.text(0)?.parse()?;
            Ok(hash.indices().to_vec())
        })
    }

    pub fn fingerprint_matches(length: u32) -> i32 {
        run(|inputs| {
            let expected = EmojiHash::new(inputs.bytes(0), value_length(length))?;
            let stated: EmojiHash = inputs.text(1)?.parse()?;
            Ok(vec![u8::from(stated == expected)])
        })
    }

    pub fn randomart_text() -> i32 {
        // The text of `randomart`, which is this value written to a string.
        run(|inputs| text_of(Randomart::new(inputs.bytes(0)).labelled(inputs.text(1)?)))
    }

    pub fn ssh_randomart(key_bits: u32) -> i32 {
        run(|inputs| {
            let art =
                SshRandomart::new(inputs.bytes(0), inputs.text(1)?, key_bits, inputs.text(2)?)?;
            text_of(art)
        })
    }

    pub fn mosaic_symbols() -> i32 {
        run(|inputs| Ok(Mosaic::from_digest(&inputs.digest(0)?).symbols().to_vec()))
    }

    pub fn mosaic_svg(from_symbols: u32, described: u32) -> i32 {
        run(|inputs| {
            let mosaic = if from_symbols == 0 {
                Mosaic::from_digest(&inputs.digest(0)?)
            } else {
                Mosaic::from_symbols(inputs.symbols(0)?)
            };
            let svg = mosaic.svg();
            if described == 0 {
                text_of(svg)
            } else {
                text_of(svg.described(inputs.text(1)?))
            }
        })
    }

    pub fn qr_payload() -> i32 {
        run(|inputs| Ok(DigestQr::new(&inputs.digest(0)?).payload().to_vec()))
    }

    pub fn qr_mask() -> i32 {
        run(|inputs| Ok(vec![DigestQr::new(&inputs.digest(0)?).mask()]))
    }

    pub fn qr_modules() -> i32 {
        run(|inputs| {
            let qr = DigestQr::new(&inputs.digest(0)?);
            let mut modules = Vec::with_capacity(DigestQr::SIZE * DigestQr::SIZE);
            for row in 0..DigestQr::SIZE {
                for column in 0..DigestQr::SIZE {
                    // Every cell of the loop lies inside the symbol.
                    modules.push(u8::from(qr.module(row, column) == Some(true)));
                }
            }
            Ok(modules)
        })
    }

    pub fn qr_svg(scale: u32) -> i32 {
        run(|inputs| {
            let qr = DigestQr::new(&inputs.digest(0)?);
            let scale = u16::try_from(scale).map_err(|_| {
                Refusal::new(
                    Status::Scale,
                    0,
                    format_args!("a scale is at most {} pixels for each module", u16::MAX),
                )
            })?;
            let lines = inputs.captions(1)?;
            text_of(qr.svg().scaled(scale).captioned(&lines))
        })
    }

    pub fn qr_parse_payload() -> i32 {
        run(|inputs| Ok(DigestQr::parse_payload(inputs.bytes(0))?.to_vec()))
    }
}

/// Name a safe function as an export of the module.
macro_rules! export {
    ($(#[$doc:meta])* $name:ident($($arg:ident: $ty:ty),*) -> $ret:ty = $function:path) => {
        $(#[$doc])*
        #[allow(unsafe_code)]
        #[no_mangle]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret {
            $function($($arg),*)
        }
    };
}

export! {
    /// Size input `slot` to `len` zero bytes and return their address, or
    /// zero when the slot does not exist, `len` is above 268435456 or the
    /// memory cannot grow.
    vh_input(slot: u32, len: u32) -> *mut u8 = operations::input
}
export! {
    /// The address of the output of the last operation.
    vh_output_ptr() -> *const u8 = operations::output_ptr
}
export! {
    /// The length in bytes of the output of the last operation.
    vh_output_len() -> u32 = operations::output_len
}
export! {
    /// The detail of the last refusal, or zero.
    vh_detail() -> u32 = operations::detail
}
export! {
    /// The conventional fingerprint length.
    vh_default_length() -> u32 = operations::default_length
}
export! {
    /// The text of `emojihash` for the bytes of slot 0. A length above 1024 is
    /// refused.
    vh_emojihash(length: u32) -> i32 = operations::emoji
}
export! {
    /// The text of `emojihash_labels` for the bytes of slot 0. A length above
    /// 1024 is refused.
    vh_emojihash_labels(length: u32) -> i32 = operations::labels
}
export! {
    /// The symbols of `emoji_indices` for the bytes of slot 0, one byte each.
    /// A length above 1024 is refused.
    vh_emoji_indices(length: u32) -> i32 = operations::indices
}
export! {
    /// The paired form of the fingerprint of the bytes of slot 0. A length
    /// outside 1 to 64 is refused.
    vh_emojihash_pairs(length: u32) -> i32 = operations::pairs
}
export! {
    /// The symbols of the fingerprint text of slot 0, one byte each.
    vh_parse_fingerprint() -> i32 = operations::parse_fingerprint
}
export! {
    /// One byte: 1 when the fingerprint text of slot 1 equals the fingerprint
    /// of `length` symbols of the bytes of slot 0, and 0 when it does not,
    /// which includes a text of another length. A length outside 1 to 64 is
    /// refused.
    vh_fingerprint_matches(length: u32) -> i32 = operations::fingerprint_matches
}
export! {
    /// The text of `randomart` for the bytes of slot 0 and the label of slot 1.
    vh_randomart() -> i32 = operations::randomart_text
}
export! {
    /// The text of `SshRandomart` for the digest of slot 0, the key type of
    /// slot 1 and the hash label of slot 2.
    vh_ssh_randomart(key_bits: u32) -> i32 = operations::ssh_randomart
}
export! {
    /// The 16 symbol bytes of the mosaic of the 32-byte digest of slot 0.
    vh_mosaic_symbols() -> i32 = operations::mosaic_symbols
}
export! {
    /// The SVG text of a mosaic. Slot 0 holds a 32-byte digest, or 16 symbol
    /// bytes when `from_symbols` is not zero. When `described` is not zero,
    /// slot 1 holds the description.
    vh_mosaic_svg(from_symbols: u32, described: u32) -> i32 = operations::mosaic_svg
}
export! {
    /// The 37 payload bytes of the QR code of the 32-byte digest of slot 0.
    vh_qr_payload() -> i32 = operations::qr_payload
}
export! {
    /// One byte: the mask pattern of the QR code of the digest of slot 0.
    vh_qr_mask() -> i32 = operations::qr_mask
}
export! {
    /// The 33 rows of 33 modules of the QR code of the digest of slot 0, one
    /// byte each: 1 for a dark module and 0 for a light one.
    vh_qr_modules() -> i32 = operations::qr_modules
}
export! {
    /// The SVG text of the QR code of the digest of slot 0, at `scale` pixels
    /// for each module, with the caption lines of slot 1. Each line is its
    /// length in bytes as four little-endian bytes, then its UTF-8 bytes.
    vh_qr_svg(scale: u32) -> i32 = operations::qr_svg
}
export! {
    /// The 32 digest bytes of the payload of slot 0.
    vh_qr_parse_payload() -> i32 = operations::qr_parse_payload
}
