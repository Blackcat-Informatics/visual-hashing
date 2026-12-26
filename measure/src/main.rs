// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Answers one question: what does each rendering cost, and how large is its
//! output? It times symbol derivation apart from text emission, and emission
//! into a reused buffer apart from emission into a new `String`.
//!
//! The figures depend on the host and its load. Run it on a quiet machine and
//! read the numbers; nothing asserts them.

use std::fmt::Write as _;
use std::hint::black_box;
use std::time::Instant;

use visual_hashing::{
    emojihash, randomart, DigestQr, EmojiHash, Mosaic, Randomart, DEFAULT_LENGTH,
};

const ROUNDS: u32 = 200_000;

/// A `String` that counts how often it grows. Each growth is one call to the
/// allocator, so the count is the number of allocations a write causes.
#[derive(Default)]
struct CountingString {
    text: String,
    growths: usize,
}

impl std::fmt::Write for CountingString {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        let before = self.text.capacity();
        self.text.push_str(text);
        if self.text.capacity() != before {
            self.growths += 1;
        }
        Ok(())
    }
}

/// A fixed buffer that accepts text until it is full.
struct StackSink {
    bytes: [u8; 8192],
    len: usize,
}

impl std::fmt::Write for StackSink {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        let end = self.len + text.len();
        let room = self.bytes.get_mut(self.len..end).ok_or(std::fmt::Error)?;
        room.copy_from_slice(text.as_bytes());
        self.len = end;
        Ok(())
    }
}

/// Time `work` over `ROUNDS` calls and print the mean in nanoseconds.
fn time(name: &str, mut work: impl FnMut()) {
    for _ in 0..ROUNDS / 10 {
        work();
    }
    let start = Instant::now();
    for _ in 0..ROUNDS {
        work();
    }
    let nanos = start.elapsed().as_nanos() / u128::from(ROUNDS);
    println!("{name:<44} {nanos:>7} ns");
}

fn main() {
    let digest: [u8; 32] = core::array::from_fn(|i| i as u8);
    let mosaic = Mosaic::from_digest(&digest);
    let art = Randomart::new(&digest);
    let hash = EmojiHash::new(&digest, DEFAULT_LENGTH).expect("the default length is in range");
    let qr = DigestQr::new(&digest);
    let mut buffer = String::with_capacity(8192);

    println!("-- derivation, no text");
    time("Mosaic::from_digest", || {
        black_box(Mosaic::from_digest(black_box(&digest)));
    });
    time("EmojiHash::new (11 symbols)", || {
        black_box(EmojiHash::new(black_box(&digest), DEFAULT_LENGTH).ok());
    });
    time("Randomart::new", || {
        black_box(Randomart::new(black_box(&digest)));
    });
    time("DigestQr::new", || {
        black_box(DigestQr::new(black_box(&digest)));
    });

    println!("-- emission from a held value into a reused buffer");
    time("Mosaic svg", || {
        buffer.clear();
        write!(buffer, "{}", black_box(&mosaic).svg()).expect("a String accepts text");
    });
    time("EmojiHash emoji", || {
        buffer.clear();
        write!(buffer, "{}", black_box(&hash)).expect("a String accepts text");
    });
    time("Randomart text", || {
        buffer.clear();
        write!(buffer, "{}", black_box(&art)).expect("a String accepts text");
    });
    time("DigestQr svg", || {
        buffer.clear();
        write!(buffer, "{}", black_box(&qr).svg()).expect("a String accepts text");
    });

    // A sink on the stack: the write reaches no allocator.
    let mut stack = StackSink {
        bytes: [0; 8192],
        len: 0,
    };
    time("Mosaic svg into a stack buffer", || {
        stack.len = 0;
        write!(stack, "{}", black_box(&mosaic).svg()).expect("the buffer holds the document");
    });
    time("DigestQr svg into a stack buffer", || {
        stack.len = 0;
        write!(stack, "{}", black_box(&qr).svg()).expect("the buffer holds the document");
    });
    black_box(&stack.bytes[..stack.len]);

    println!("-- derivation and emission into a new String");
    time("Mosaic::from_digest + svg().to_string()", || {
        black_box(Mosaic::from_digest(black_box(&digest)).svg().to_string());
    });
    time("DigestQr::new + svg().to_string()", || {
        black_box(DigestQr::new(black_box(&digest)).svg().to_string());
    });
    time("emojihash (11 symbols)", || {
        black_box(emojihash(black_box(&digest), DEFAULT_LENGTH));
    });
    time("randomart", || {
        black_box(randomart(black_box(&digest), ""));
    });

    println!("-- allocations while writing into an empty String");
    let mut svg = CountingString::default();
    write!(svg, "{}", mosaic.svg()).expect("a String accepts text");
    let mut emoji = CountingString::default();
    write!(emoji, "{hash}").expect("a String accepts text");
    let mut text = CountingString::default();
    write!(text, "{art}").expect("a String accepts text");
    println!(
        "Mosaic svg                                   {:>7}",
        svg.growths
    );
    println!(
        "EmojiHash emoji                              {:>7}",
        emoji.growths
    );
    println!(
        "Randomart text                               {:>7}",
        text.growths
    );
    let mut code = CountingString::default();
    write!(code, "{}", qr.svg()).expect("a String accepts text");
    println!(
        "DigestQr svg                                 {:>7}",
        code.growths
    );
    let mut roomy = CountingString {
        text: String::with_capacity(8192),
        growths: 0,
    };
    write!(roomy, "{}", mosaic.svg()).expect("a String accepts text");
    println!(
        "Mosaic svg into a String with room           {:>7}",
        roomy.growths
    );
    roomy.text.clear();
    write!(roomy, "{}", qr.svg()).expect("a String accepts text");
    println!(
        "DigestQr svg into a String with room         {:>7}",
        roomy.growths
    );

    println!("-- output size in bytes");
    let empty = Mosaic::from_symbols([0x00; 16]).svg().to_string().len();
    let full = Mosaic::from_symbols([0x55; 16]).svg().to_string().len();
    println!(
        "Mosaic svg, this digest                      {:>7}",
        mosaic.svg().to_string().len()
    );
    println!("Mosaic svg, no cell drawn / every cell drawn {empty:>7} / {full}");
    println!(
        "emojihash (11 symbols)                       {:>7}",
        hash.to_string().len()
    );
    println!(
        "randomart                                    {:>7}",
        art.to_string().len()
    );

    let sizes: Vec<usize> = (0..=255u8)
        .map(|byte| DigestQr::new(&[byte; 32]).svg().to_string().len())
        .collect();
    println!(
        "DigestQr svg, this digest                    {:>7}",
        qr.svg().to_string().len()
    );
    println!(
        "DigestQr svg, least / most of 256 digests    {:>7} / {}",
        sizes.iter().min().expect("256 sizes"),
        sizes.iter().max().expect("256 sizes")
    );
    println!(
        "DigestQr value in memory                     {:>7}",
        std::mem::size_of::<DigestQr>()
    );

    // The same 64 cells as one element each, the alternative to one path.
    let rects: usize = (0..64)
        .map(|i| {
            let (x, y) = (16 + 8 * (i % 8), 16 + 8 * (i / 8));
            format!("<rect x=\"{x}\" y=\"{y}\" width=\"8\" height=\"8\"/>").len()
        })
        .sum();
    let path = full - empty;
    println!("64 solid cells as one path / as 64 rects     {path:>7} / {rects}");
}
