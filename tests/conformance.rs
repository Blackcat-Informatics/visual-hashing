// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Conformance against the frozen vectors (the Python reference is the oracle).
//! The standalone repository keeps the reference vectors under `vectors/`.
//!
//! The vectors are read by the small strict parser below rather than by a JSON
//! crate. They have a fixed, generated shape — flat objects of strings,
//! non-negative integers and integer arrays — so the parser stays short, and
//! every departure from that shape is a hard error rather than a shrug. A
//! lenient reader is the real hazard here: a vector that silently parses to
//! the wrong thing would weaken exactly the check this file exists to make.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use std::fmt::Write as _;

use visual_hashing::{
    emoji_indices, emojihash, emojihash_labels, randomart, DigestQr, EmojiHash, Glyph, LabelField,
    Mosaic, ParseError, PayloadError, Randomart, SshRandomart, EMOJI, LABELS,
};

fn vectors_dir(kind: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("vectors")
        .join(kind);
    assert!(dir.is_dir(), "missing required vector corpus: {dir:?}");
    dir
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).expect("hex"))
        .collect()
}

// --- the strict vector reader -------------------------------------------------

#[derive(Debug)]
enum Value {
    Str(String),
    Uint(u64),
    Uints(Vec<u64>),
}

impl Value {
    fn str(&self) -> &str {
        match self {
            Value::Str(s) => s,
            other => panic!("expected a string, found {other:?}"),
        }
    }

    fn uint(&self) -> u64 {
        match self {
            Value::Uint(n) => *n,
            other => panic!("expected an integer, found {other:?}"),
        }
    }

    fn uints(&self) -> &[u64] {
        match self {
            Value::Uints(v) => v,
            other => panic!("expected an integer array, found {other:?}"),
        }
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Reader { bytes, pos: 0 }
    }

    fn fail(&self, what: &str) -> ! {
        panic!("malformed vector at byte {}: {what}", self.pos);
    }

    fn skip_ws(&mut self) {
        while matches!(self.bytes.get(self.pos), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.pos += 1;
        }
    }

    fn eat(&mut self, byte: u8) {
        self.skip_ws();
        if self.bytes.get(self.pos) != Some(&byte) {
            self.fail(&format!("expected {:?}", byte as char));
        }
        self.pos += 1;
    }

    fn peek(&mut self) -> u8 {
        self.skip_ws();
        match self.bytes.get(self.pos) {
            Some(&b) => b,
            None => self.fail("unexpected end of input"),
        }
    }

    /// Multi-byte UTF-8 needs no special handling: its continuation bytes are
    /// never `"` or `\`, so accumulating raw bytes and validating once at the
    /// close quote is both simpler and stricter than decoding as we go.
    fn string(&mut self) -> String {
        self.eat(b'"');
        let mut out: Vec<u8> = Vec::new();
        loop {
            let byte = match self.bytes.get(self.pos) {
                Some(&b) => b,
                None => self.fail("unterminated string"),
            };
            self.pos += 1;
            match byte {
                b'"' => {
                    return String::from_utf8(out)
                        .unwrap_or_else(|_| panic!("invalid UTF-8 in vector string"))
                }
                b'\\' => {
                    let escape = match self.bytes.get(self.pos) {
                        Some(&b) => b,
                        None => self.fail("unterminated escape"),
                    };
                    self.pos += 1;
                    out.push(match escape {
                        b'"' => b'"',
                        b'\\' => b'\\',
                        b'/' => b'/',
                        b'b' => 0x08,
                        b'f' => 0x0c,
                        b'n' => b'\n',
                        b'r' => b'\r',
                        b't' => b'\t',
                        // The generators write UTF-8 directly (`ensure_ascii=False`),
                        // so a `\u` escape means the corpus format changed and this
                        // reader must be revisited rather than guessed at.
                        _ => self.fail("unsupported escape; extend the reader"),
                    });
                }
                _ => out.push(byte),
            }
        }
    }

    fn uint(&mut self) -> u64 {
        self.skip_ws();
        let start = self.pos;
        while matches!(self.bytes.get(self.pos), Some(b'0'..=b'9')) {
            self.pos += 1;
        }
        if start == self.pos {
            self.fail("expected a non-negative integer");
        }
        std::str::from_utf8(&self.bytes[start..self.pos])
            .expect("ascii digits")
            .parse()
            .unwrap_or_else(|_| panic!("integer out of range in vector"))
    }

    fn value(&mut self) -> Value {
        match self.peek() {
            b'"' => Value::Str(self.string()),
            b'[' => {
                self.eat(b'[');
                let mut items = Vec::new();
                if self.peek() == b']' {
                    self.eat(b']');
                    return Value::Uints(items);
                }
                loop {
                    items.push(self.uint());
                    match self.peek() {
                        b',' => self.eat(b','),
                        b']' => {
                            self.eat(b']');
                            return Value::Uints(items);
                        }
                        _ => self.fail("expected ',' or ']'"),
                    }
                }
            }
            b'0'..=b'9' => Value::Uint(self.uint()),
            _ => self.fail("vectors hold only strings, integers and integer arrays"),
        }
    }

    fn object(&mut self) -> BTreeMap<String, Value> {
        let mut fields = BTreeMap::new();
        self.eat(b'{');
        if self.peek() == b'}' {
            self.eat(b'}');
            return fields;
        }
        loop {
            let key = self.string();
            self.eat(b':');
            let value = self.value();
            if fields.insert(key.clone(), value).is_some() {
                panic!("duplicate key {key:?} in vector");
            }
            match self.peek() {
                b',' => self.eat(b','),
                b'}' => {
                    self.eat(b'}');
                    return fields;
                }
                _ => self.fail("expected ',' or '}'"),
            }
        }
    }
}

/// Read one vector, insisting on exactly `expected` keys.
///
/// The exact-key-set assertion is what makes a hand-written reader safe to
/// rely on: a renamed, dropped or added field fails loudly instead of leaving
/// an assertion silently unexercised.
fn read_vector(path: &Path, expected: &[&str]) -> BTreeMap<String, Value> {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("reading {path:?}: {e}"));
    let mut reader = Reader::new(&bytes);
    let fields = reader.object();
    reader.skip_ws();
    assert_eq!(reader.pos, bytes.len(), "trailing content in {path:?}");

    let found: Vec<&str> = fields.keys().map(String::as_str).collect();
    let mut want: Vec<&str> = expected.to_vec();
    want.sort_unstable();
    assert_eq!(found, want, "unexpected field set in {path:?}");

    fields
}

fn vector_files(kind: &str) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(vectors_dir(kind))
        .unwrap_or_else(|e| panic!("vectors/{kind} must exist: {e}"))
        .map(|entry| entry.expect("readable dir entry").path())
        .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("json"))
        .collect();
    paths.sort();
    paths
}

// --- the conformance checks ---------------------------------------------------

#[test]
fn emojihash_vectors() {
    let paths = vector_files("emojihash");
    let mut out_of_range = 0;
    for path in &paths {
        let v = read_vector(path, &["data", "emoji", "indices", "labels", "length"]);
        let data = unhex(v["data"].str());
        let length = v["length"].uint() as usize;
        let want_indices: Vec<usize> = v["indices"].uints().iter().map(|&i| i as usize).collect();

        assert_eq!(emoji_indices(&data, length), want_indices, "{path:?}");
        assert_eq!(emojihash(&data, length), v["emoji"].str(), "{path:?}");
        assert_eq!(
            emojihash_labels(&data, length),
            v["labels"].str(),
            "{path:?}"
        );

        // The typed value holds 1 to 64 symbols and refuses any other length.
        // The functions above treat 0 as 1 and have no upper limit.
        if !(1..=EmojiHash::MAX_LENGTH).contains(&length) {
            assert!(EmojiHash::new(&data, length).is_err(), "{path:?}");
            out_of_range += 1;
            continue;
        }

        // The typed value writes the frozen text, and both written forms
        // parse back to that value.
        let hash = EmojiHash::new(&data, length).expect("the length is in range");
        assert_eq!(hash.to_string(), v["emoji"].str(), "{path:?}");
        assert_eq!(hash.labels().to_string(), v["labels"].str(), "{path:?}");
        for form in ["emoji", "labels"] {
            let parsed: EmojiHash = v[form].str().parse().expect("a frozen fingerprint parses");
            assert_eq!(parsed, hash, "{path:?} {form}");
        }
    }
    assert!(
        paths.len() >= 10,
        "expected emojihash vectors, found {}",
        paths.len()
    );
    assert_eq!(out_of_range, 2, "a length of 0 and a length above 64");
}

#[test]
fn randomart_vectors() {
    let paths = vector_files("randomart");
    for path in &paths {
        let v = read_vector(path, &["art", "data", "label"]);
        let data = unhex(v["data"].str());
        let label = v["label"].str();
        assert_eq!(randomart(&data, label), v["art"].str(), "{path:?}");

        let art = Randomart::new(&data);
        assert_eq!(art.labelled(label).to_string(), v["art"].str(), "{path:?}");
        if label.is_empty() {
            assert_eq!(art.to_string(), v["art"].str(), "{path:?}");
        }
    }
    assert!(
        paths.len() >= 9,
        "expected randomart vectors, found {}",
        paths.len()
    );
}

/// WIRE LAW: the OpenSSH-exact rendering equals recorded `ssh-keygen -lv`
/// output for an Ed25519 key, an RSA key, a key whose walk ends on its start
/// square, two certificates and a key with a long type name, and the frozen
/// art for an empty digest and for border texts at their limits.
#[test]
fn ssh_randomart_vectors() {
    let paths = vector_files("ssh-randomart");
    let mut recorded = 0;
    let mut ends_on_start = 0;
    for path in &paths {
        let v = read_vector(
            path,
            &[
                "art",
                "command",
                "digest",
                "fingerprint",
                "hash_label",
                "key_bits",
                "key_type",
                "public_key",
            ],
        );
        let digest = unhex(v["digest"].str());
        let key_bits = u32::try_from(v["key_bits"].uint()).expect("a 32-bit key size");
        let art = SshRandomart::new(
            &digest,
            v["key_type"].str(),
            key_bits,
            v["hash_label"].str(),
        )
        .expect("vector labels are printable ASCII");
        let text = art.to_string();
        assert_eq!(text, v["art"].str(), "{path:?}");
        // The frame is 19 columns on every one of its 11 lines.
        assert_eq!(text.lines().count(), 11, "{path:?}");
        assert!(text.lines().all(|line| line.len() == 19), "{path:?}");

        if !v["command"].str().is_empty() {
            recorded += 1;
            assert!(!v["public_key"].str().is_empty(), "{path:?}");
            // The frozen rendering walks the same digest; the two differ only
            // in the frame and in the mark on a shared start and end square.
            let frozen = Randomart::new(&digest);
            if art.rows()[4][8] == b'E' {
                ends_on_start += 1;
                assert_eq!(frozen.rows()[4][8], b'S', "{path:?}");
            } else {
                assert_eq!(frozen.rows(), art.rows(), "{path:?}");
            }
        }
    }
    assert!(paths.len() >= 13, "expected ssh-randomart vectors");
    assert!(recorded >= 6, "expected recorded ssh-keygen output");
    assert_eq!(ends_on_start, 1, "one recorded walk ends on its start");
}

/// FAILURE PATH: a label that could break the frame is refused, with the
/// label and the offset of the first byte that is not printable ASCII.
#[test]
fn ssh_randomart_refuses_unprintable_labels() {
    let digest = [0u8; 32];
    for (key_type, hash_label, field, index) in [
        ("ED25519\n", "SHA256", LabelField::KeyType, 7),
        ("ED25519", "\u{1b}[31mSHA256", LabelField::Hash, 0),
        ("clé", "SHA256", LabelField::KeyType, 2),
        ("ED25519", "SHA\u{7f}", LabelField::Hash, 3),
        ("\r", "\n", LabelField::KeyType, 0),
    ] {
        let error = SshRandomart::new(&digest, key_type, 256, hash_label)
            .expect_err("an unprintable label is refused");
        assert_eq!(
            (error.field(), error.index()),
            (field, index),
            "{key_type:?} {hash_label:?}"
        );
    }
}

fn symbols_of(hex: &str) -> [u8; 16] {
    unhex(hex).try_into().expect("16 symbol bytes")
}

/// WIRE LAW: a digest maps to the frozen symbols, and the symbols to the
/// frozen SVG. The all-zero and all-one digests and three single-bit changes
/// of one digest are in the corpus.
#[test]
fn mosaic_vectors() {
    let paths = vector_files("mosaic");
    let mut seen = std::collections::BTreeSet::new();
    for path in &paths {
        let v = read_vector(path, &["data", "svg", "symbols"]);
        let digest: [u8; 32] = unhex(v["data"].str()).try_into().expect("32 digest bytes");
        let mosaic = Mosaic::from_digest(&digest);
        assert_eq!(
            mosaic.symbols(),
            &symbols_of(v["symbols"].str()),
            "{path:?}"
        );
        assert_eq!(mosaic.svg().to_string(), v["svg"].str(), "{path:?}");
        assert!(seen.insert(*mosaic.symbols()), "{path:?} repeats a mosaic");
    }
    assert!(
        paths.len() >= 6,
        "expected mosaic vectors, found {}",
        paths.len()
    );
}

/// WIRE LAW: supplied symbols map to the frozen SVG without hashing, with and
/// without a description, and the description is escaped.
#[test]
fn mosaic_symbol_vectors() {
    let paths = vector_files("mosaic-symbols");
    for path in &paths {
        let v = read_vector(path, &["description", "svg", "symbols"]);
        let mosaic = Mosaic::from_symbols(symbols_of(v["symbols"].str()));
        let svg = match v["description"].str() {
            "" => mosaic.svg().to_string(),
            description => mosaic.svg().described(description).to_string(),
        };
        assert_eq!(svg, v["svg"].str(), "{path:?}");
    }
    assert!(
        paths.len() >= 6,
        "expected symbol vectors, found {}",
        paths.len()
    );
}

/// The part of the SVG that draws shapes: the `d` attribute of its one path.
fn drawn(svg: &str) -> &str {
    // The description precedes the path, so the last match is the path.
    let start = svg.rfind(" d=\"").expect("the path data") + 4;
    &svg[start..start + svg[start..].find('"').expect("the end of the path data")]
}

/// INVARIANT: each of the 128 symbol bits changes exactly one cell's glyph
/// and the drawn shapes, and a description changes no drawn shape.
#[test]
fn every_mosaic_bit_is_drawn() {
    let base = Mosaic::from_symbols([0x1b; 16]);
    let base_svg = base.svg().to_string();
    for bit in 0..128 {
        let mut symbols = *base.symbols();
        symbols[bit / 8] ^= 0x80 >> (bit % 8);
        let changed = Mosaic::from_symbols(symbols);

        let cell = bit / 2;
        for index in 0..64 {
            let (row, column) = (index / 8, index % 8);
            assert_eq!(
                changed.glyph(row, column) != base.glyph(row, column),
                index == cell,
                "bit {bit}, cell {index}"
            );
        }
        assert_ne!(
            drawn(&changed.svg().to_string()),
            drawn(&base_svg),
            "bit {bit}"
        );
    }

    let described = base
        .svg()
        .described("</desc><path d=\"M0 0h96v96h-96z\"/>")
        .to_string();
    assert_eq!(drawn(&described), drawn(&base_svg));
    assert_eq!(described.matches("<path").count(), 1);

    let glyphs = [Glyph::Empty, Glyph::Solid, Glyph::LeftHalf, Glyph::TopHalf];
    for (column, glyph) in glyphs.into_iter().enumerate() {
        assert_eq!(base.glyph(0, column), Some(glyph));
        assert_eq!(usize::from(glyph.symbol()), column);
    }
}

/// A sink that accepts a fixed number of bytes and then refuses.
struct Limited {
    text: String,
    room: usize,
}

impl std::fmt::Write for Limited {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        if s.len() > self.room {
            return Err(std::fmt::Error);
        }
        self.room -= s.len();
        self.text.push_str(s);
        Ok(())
    }
}

/// FAILURE PATH: a caller's sink that runs out of room ends the rendering
/// with an error and holds a prefix of the document; a large enough sink
/// holds the whole document.
#[test]
fn mosaic_svg_reports_a_full_sink() {
    let mosaic = Mosaic::from_symbols([0x55; 16]);
    let whole = mosaic.svg().to_string();

    let mut exact = Limited {
        text: String::new(),
        room: whole.len(),
    };
    write!(exact, "{}", mosaic.svg()).expect("a sink with room for the document");
    assert_eq!(exact.text, whole);

    let mut short = Limited {
        text: String::new(),
        room: whole.len() - 1,
    };
    assert!(write!(short, "{}", mosaic.svg()).is_err());
    assert!(whole.starts_with(&short.text));
    assert!(short.text.len() < whole.len());
}

fn digest_of(hex: &str) -> [u8; 32] {
    unhex(hex).try_into().expect("32 digest bytes")
}

/// The modules of a symbol as 33 lines of `0` and `1`.
fn modules_of(qr: &DigestQr) -> String {
    let rows: Vec<String> = (0..DigestQr::SIZE)
        .map(|row| {
            (0..DigestQr::SIZE)
                .map(|column| match qr.module(row, column) {
                    Some(true) => '1',
                    Some(false) => '0',
                    None => panic!("module ({row}, {column}) lies inside the symbol"),
                })
                .collect()
        })
        .collect();
    rows.join("\n")
}

/// WIRE LAW: a digest maps to the frozen payload, mask, module matrix and SVG,
/// and the payload parses back to the digest. The all-zero and all-one
/// digests, a digest of alternating zero and high bytes, and a digest for each
/// of the eight masks are in the corpus.
#[test]
fn qr_vectors() {
    let paths = vector_files("qr");
    let mut masks = std::collections::BTreeSet::new();
    for path in &paths {
        let v = read_vector(path, &["digest", "mask", "modules", "payload", "svg"]);
        let digest = digest_of(v["digest"].str());
        let qr = DigestQr::new(&digest);
        assert_eq!(qr.payload()[..], unhex(v["payload"].str()), "{path:?}");
        assert_eq!(u64::from(qr.mask()), v["mask"].uint(), "{path:?}");
        assert_eq!(modules_of(&qr), v["modules"].str(), "{path:?}");
        assert_eq!(qr.svg().to_string(), v["svg"].str(), "{path:?}");
        assert_eq!(
            DigestQr::parse_payload(qr.payload()),
            Ok(digest),
            "{path:?}"
        );
        masks.insert(qr.mask());
    }
    assert_eq!(
        masks.into_iter().collect::<Vec<_>>(),
        [0, 1, 2, 3, 4, 5, 6, 7],
        "the corpus must draw every mask"
    );
}

/// WIRE LAW: the scale sets the size attributes and the captions are escaped
/// and drawn below the symbol; neither changes a module.
#[test]
fn qr_svg_vectors() {
    let paths = vector_files("qr-svg");
    for path in &paths {
        let v = read_vector(
            path,
            &[
                "caption0", "caption1", "caption2", "captions", "digest", "scale", "svg",
            ],
        );
        let qr = DigestQr::new(&digest_of(v["digest"].str()));
        let lines = [
            v["caption0"].str(),
            v["caption1"].str(),
            v["caption2"].str(),
        ];
        let count = usize::try_from(v["captions"].uint()).expect("a caption count");
        let scale = u16::try_from(v["scale"].uint()).expect("a scale");
        let svg = qr.svg().scaled(scale).captioned(&lines[..count]);
        assert_eq!(svg.to_string(), v["svg"].str(), "{path:?}");
    }
    assert!(paths.len() >= 3, "expected QR SVG vectors");
}

/// WIRE LAW: the payload parser returns the digest of an exact version 1
/// payload and names why it refuses anything else, including what a
/// text-oriented scanner makes of a payload.
#[test]
fn qr_payload_vectors() {
    let paths = vector_files("qr-payload");
    let mut results = std::collections::BTreeSet::new();
    for path in &paths {
        let v = read_vector(path, &["digest", "payload", "result"]);
        let payload = unhex(v["payload"].str());
        let expected = match v["result"].str() {
            "digest" => Ok(digest_of(v["digest"].str())),
            "wrong-magic" => Err(PayloadError::WrongMagic),
            "unsupported-version" => Err(PayloadError::UnsupportedVersion { found: payload[4] }),
            "wrong-length" => Err(PayloadError::WrongLength {
                found: payload.len(),
            }),
            other => panic!("unknown result {other:?} in {path:?}"),
        };
        assert_eq!(DigestQr::parse_payload(&payload), expected, "{path:?}");
        results.insert(v["result"].str().to_owned());
    }
    assert_eq!(results.len(), 4, "the corpus must cover every result");
}

/// FAILURE PATH: a caller's sink that runs out of room ends the rendering of
/// a captioned symbol with an error and holds a prefix of the document.
#[test]
fn qr_svg_reports_a_full_sink() {
    let qr = DigestQr::new(&[0x5a; 32]);
    let svg = qr.svg().scaled(4).captioned(&["a <label>"]);
    let whole = svg.to_string();

    let mut short = Limited {
        text: String::new(),
        room: whole.len() - 1,
    };
    assert!(write!(short, "{svg}").is_err());
    assert!(whole.starts_with(&short.text));
    assert!(short.text.len() < whole.len());
}

/// BEHAVIOR: a fingerprint as a person writes or speaks it parses to the same
/// value as the canonical text, and it equals neither the fingerprint of a
/// different key nor a shorter fingerprint of the same key.
#[test]
fn a_fingerprint_read_back_by_a_person_is_checked() {
    let key = b"\x00\x01\x02\x03";
    let shown = EmojiHash::new(key, 6).expect("six symbols are in range");
    assert_eq!(shown.to_string(), "🍑 🦂 🥥 🦉 🐌 🦀");
    assert_eq!(
        shown.paired().to_string(),
        "🍑 peach, 🦂 scorpion, 🥥 coconut, 🦉 owl, 🐌 snail, 🦀 crab"
    );

    for written in [
        "🍑🦂🥥🦉🐌🦀",
        "🍑\u{fe0f} 🦂,🥥\t🦉\n🐌  🦀",
        "  Peach, SCORPION, coconut, owl, snail, crab ",
    ] {
        assert_eq!(written.parse(), Ok(shown), "{written:?}");
    }
    assert_ne!(Ok(shown), EmojiHash::new(b"\x00\x01\x02\x04", 6));

    // A correct prefix is a shorter fingerprint and is not equal to the full one.
    let prefix: EmojiHash = "peach scorpion".parse().expect("a valid prefix parses");
    assert_eq!(prefix.indices(), &shown.indices()[..2]);
    assert_ne!(prefix, shown);

    // A hyphenated name is accepted as two spoken words.
    let spoken: EmojiHash = "tropical fish lady beetle"
        .parse()
        .expect("two-word names parse");
    assert_eq!(spoken.labels().to_string(), "tropical-fish lady-beetle");
}

/// FAILURE PATH: text that is not a fingerprint is refused with the reason and,
/// for an unknown symbol, the byte offset where it starts.
#[test]
fn malformed_fingerprints_are_rejected() {
    let cases: &[(&str, ParseError)] = &[
        ("", ParseError::Empty),
        (" , \n", ParseError::Empty),
        ("peach walrus", ParseError::UnknownSymbol { at: 6 }),
        ("tropical", ParseError::UnknownSymbol { at: 0 }),
        ("tropical owl", ParseError::UnknownSymbol { at: 0 }),
        ("🍑 🚀", ParseError::UnknownSymbol { at: 5 }),
        // Unknown text is unknown whatever form the rest has.
        ("peach 7", ParseError::UnknownSymbol { at: 6 }),
        ("peach 🚀", ParseError::UnknownSymbol { at: 6 }),
        ("🍑 walrus", ParseError::UnknownSymbol { at: 5 }),
        ("🍑peach", ParseError::MixedForms),
        ("🍑 peach", ParseError::MixedForms),
        ("peach 🍑", ParseError::MixedForms),
    ];
    for (text, want) in cases {
        assert_eq!(text.parse::<EmojiHash>(), Err(*want), "{text:?}");
    }
}

#[test]
fn reader_rejects_malformed_vectors() {
    let cases: &[(&str, &str)] = &[
        ("{\"a\": 1,}", "trailing comma"),
        ("{\"a\": 1} junk", "trailing content"),
        ("{\"a\": -1}", "negative number"),
        ("{\"a\": 1.5}", "float"),
        ("{\"a\": true}", "boolean"),
        ("{\"a\": [1, \"x\"]}", "mixed array"),
        ("{\"a\": 1, \"a\": 2}", "duplicate key"),
        ("{\"a\": \"\\u0041\"}", "unicode escape"),
        ("{\"a\": \"unterminated}", "unterminated string"),
    ];

    // These cases panic by design; keep the expected noise out of the output.
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));

    for (input, what) in cases {
        let result = std::panic::catch_unwind(|| {
            let bytes = input.as_bytes();
            let mut reader = Reader::new(bytes);
            let fields = reader.object();
            reader.skip_ws();
            assert_eq!(reader.pos, bytes.len());
            fields
        });
        assert!(result.is_err(), "reader accepted {what}: {input}");
    }

    std::panic::set_hook(hook);
}

/// WIRE LAW: the alphabet table of `SPEC.md` equals `EMOJI` and `LABELS`, row
/// for row, with the code point of each emoji.
#[test]
fn specification_alphabet_equals_the_tables() {
    let spec = include_str!("../SPEC.md");
    let rows: Vec<&str> = spec.lines().filter(|line| line.contains("| U+")).collect();
    assert_eq!(rows.len(), EMOJI.len(), "one table row for each symbol");
    for (index, row) in rows.iter().enumerate() {
        let emoji = EMOJI[index];
        let mut chars = emoji.chars();
        let code = u32::from(chars.next().expect("an emoji"));
        assert_eq!(chars.next(), None, "{emoji} is one scalar value");
        assert_eq!(
            *row,
            format!("| {index} | U+{code:04X} | {emoji} | `{}` |", LABELS[index])
        );
    }
}
