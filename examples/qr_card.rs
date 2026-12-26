// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Draw the QR code of a digest, and check what a scanner read from one.
//!
//! Draw a card, turn it into an image, scan it with a decoder that returns the
//! raw payload bytes, and compare the result with the expected digest:
//!
//! ```text
//! digest=000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f
//! cargo run --example qr_card -- svg $digest > card.svg
//! rsvg-convert card.svg -o card.png
//! zbarimg --quiet --raw --oneshot -Sbinary card.png \
//!     | cargo run --example qr_card -- check $digest
//! ```
//!
//! `svg` writes the card at four pixels for each module, with the digest as
//! its caption. `check` reads the payload from standard input and exits with
//! status 0 if it carries the expected digest, 1 if it carries another, and 2
//! if it is not a payload or the arguments are wrong. `modules` writes the
//! mask index and the 33 rows of the symbol as `0` and `1`.

use std::io::Read as _;
use std::process::ExitCode;

use visual_hashing::DigestQr;

fn digest_of(hex: &str) -> Option<[u8; 32]> {
    if hex.len() != 64 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let mut digest = [0u8; 32];
    for (byte, pair) in digest.iter_mut().zip(hex.as_bytes().chunks(2)) {
        *byte = u8::from_str_radix(core::str::from_utf8(pair).ok()?, 16).ok()?;
    }
    Some(digest)
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [command, hex] = arguments.as_slice() else {
        eprintln!("usage: qr_card svg|modules|check <64 hexadecimal digits>");
        return ExitCode::from(2);
    };
    let Some(expected) = digest_of(hex) else {
        eprintln!("the digest must be exactly 64 hexadecimal digits");
        return ExitCode::from(2);
    };

    match command.as_str() {
        "svg" => {
            let qr = DigestQr::new(&expected);
            // Two lines of 32 digits fit across the card.
            let (upper, lower) = hex.split_at(32);
            println!("{}", qr.svg().scaled(4).captioned(&[upper, lower]));
            ExitCode::SUCCESS
        }
        "modules" => {
            let qr = DigestQr::new(&expected);
            println!("{}", qr.mask());
            for row in 0..DigestQr::SIZE {
                let line: String = (0..DigestQr::SIZE)
                    .map(|column| match qr.module(row, column) {
                        Some(true) => '1',
                        _ => '0',
                    })
                    .collect();
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        "check" => {
            let mut scanned = Vec::new();
            if let Err(error) = std::io::stdin().read_to_end(&mut scanned) {
                eprintln!("cannot read the scanned payload: {error}");
                return ExitCode::from(2);
            }
            match DigestQr::parse_payload(&scanned) {
                Ok(found) if found == expected => {
                    println!("match");
                    ExitCode::SUCCESS
                }
                Ok(_) => {
                    println!("mismatch: the symbol carries another digest");
                    ExitCode::from(1)
                }
                Err(error) => {
                    eprintln!("not an identity payload: {error}");
                    ExitCode::from(2)
                }
            }
        }
        other => {
            eprintln!("unknown command `{other}`; use svg, modules or check");
            ExitCode::from(2)
        }
    }
}
