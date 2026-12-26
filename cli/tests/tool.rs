// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! The built `visual-hash` binary against the frozen vectors of the library,
//! and the exit statuses it promises.

#[path = "../../tests/support/vectors.rs"]
mod vectors;

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use vectors::{read_vector, unhex};
use visual_hashing::EmojiHash;

/// What one run of the tool gave.
#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    status: i32,
    stdout: String,
}

/// Run the tool with `args`, with `stdin` as its standard input.
fn run_with(args: &[&str], stdin: &[u8]) -> Outcome {
    let mut child = Command::new(env!("CARGO_BIN_EXE_visual-hash"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the tool starts");
    child
        .stdin
        .take()
        .expect("a piped standard input")
        .write_all(stdin)
        .expect("the tool reads its input");
    let output = child.wait_with_output().expect("the tool exits");
    Outcome {
        status: output.status.code().expect("an exit status"),
        stdout: String::from_utf8(output.stdout).expect("UTF-8 output"),
    }
}

fn run(args: &[&str]) -> Outcome {
    run_with(args, b"")
}

/// The text the tool prints on success.
fn printed(args: &[&str]) -> String {
    let outcome = run(args);
    assert_eq!(outcome.status, 0, "{args:?}");
    outcome.stdout
}

fn vector_files(kind: &str) -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the tool's package lies in the repository root");
    vectors::vector_files(root, kind)
}

/// WIRE LAW: for the data of every emojihash vector, each format prints the
/// vector, and the JSON object holds it.
#[test]
fn prints_every_emojihash_vector() {
    let paths = vector_files("emojihash");
    assert!(paths.len() >= 10, "expected emojihash vectors");
    for path in &paths {
        let v = read_vector(path, &["data", "emoji", "indices", "labels", "length"]);
        let hex = v["data"].str();
        let length = v["length"].uint().to_string();
        let args = |format: &'static str| {
            [
                "--format",
                format,
                "--length",
                length.as_str(),
                "--hex",
                hex,
            ]
        };
        let line = |text: &str| format!("{text}\n");

        assert_eq!(printed(&args("emoji")), line(v["emoji"].str()), "{path:?}");
        assert_eq!(
            printed(&args("labels")),
            line(v["labels"].str()),
            "{path:?}"
        );

        let pairs = printed(&args("pairs"));
        let data = unhex(hex);
        if let Ok(hash) = EmojiHash::new(&data, v["length"].uint() as usize) {
            assert_eq!(pairs, line(&hash.paired().to_string()), "{path:?}");
        }

        let json = printed(&args("json"));
        let object = vectors::parse(json.as_bytes(), "the JSON output");
        let keys: Vec<&str> = object.keys().map(String::as_str).collect();
        assert_eq!(
            keys,
            [
                "bits",
                "emoji",
                "indices",
                "input_bytes",
                "labels",
                "length",
                "pairs"
            ],
            "{path:?}"
        );
        let symbols = v["indices"].uints();
        assert_eq!(object["indices"].uints(), symbols, "{path:?}");
        assert_eq!(object["emoji"].str(), v["emoji"].str(), "{path:?}");
        assert_eq!(object["labels"].str(), v["labels"].str(), "{path:?}");
        assert_eq!(line(object["pairs"].str()), pairs, "{path:?}");
        assert_eq!(object["length"].uint(), symbols.len() as u64, "{path:?}");
        assert_eq!(object["bits"].uint(), symbols.len() as u64 * 6, "{path:?}");
        assert_eq!(object["input_bytes"].uint(), data.len() as u64, "{path:?}");
    }
}

/// WIRE LAW: for the data and the label of every randomart vector, the tool
/// prints the vector.
#[test]
fn prints_every_randomart_vector() {
    let paths = vector_files("randomart");
    assert!(paths.len() >= 9, "expected randomart vectors");
    for path in &paths {
        let v = read_vector(path, &["art", "data", "label"]);
        let mut args = vec!["--format", "randomart", "--hex", v["data"].str()];
        if !v["label"].str().is_empty() {
            args.extend(["--label", v["label"].str()]);
        }
        assert_eq!(printed(&args), format!("{}\n", v["art"].str()), "{path:?}");
    }
}

/// INVARIANT: the three sources of input give the same bytes, and the default
/// format and length are the emoji fingerprint of 11 symbols.
#[test]
fn reads_a_file_and_standard_input_as_it_reads_hex() {
    let data = b"\x00\x01\x02\x03";
    let expected = "🍑 🦂 🥥 🦉 🐌 🦀 🌽 🐳 🐻 🍒 🐶\n";
    assert_eq!(printed(&["--hex", "00010203"]), expected);
    assert_eq!(
        run_with(&[], data),
        Outcome {
            status: 0,
            stdout: expected.to_owned()
        }
    );

    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("tool-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a temporary directory");
    let file = dir.join("key.bin");
    std::fs::write(&file, data).expect("a temporary file");
    let from_file = run(&["--file", file.to_str().expect("a UTF-8 path")]);
    std::fs::remove_dir_all(&dir).expect("the temporary directory is removed");
    assert_eq!(
        from_file,
        Outcome {
            status: 0,
            stdout: expected.to_owned()
        }
    );
}

/// CONTRACT: `verify` exits 0 on a match, 1 on a mismatch and 2 on text that
/// does not parse. A correct fingerprint shorter than the required length is a
/// mismatch.
#[test]
fn verify_returns_its_three_exit_statuses() {
    let hex = "00010203";
    let names = "Peach, scorpion, coconut, owl, snail, crab, corn, whale, bear, cherries, dog";
    let cases: &[(&[&str], i32, &str)] = &[
        (&["verify", "--hex", hex, names], 0, "match\n"),
        (
            &["verify", "--hex", hex, "🍑🦂🥥🦉🐌🦀🌽🐳🐻🍒🐶"],
            0,
            "match\n",
        ),
        (
            &["verify", "--length", "2", "--hex", hex, "peach scorpion"],
            0,
            "match\n",
        ),
        // Another key.
        (&["verify", "--hex", "00010204", names], 1, "mismatch\n"),
        // A correct prefix, shorter than the required length.
        (&["verify", "--hex", hex, "peach scorpion"], 1, "mismatch\n"),
        // Not a fingerprint.
        (&["verify", "--hex", hex, "peach griffin"], 2, ""),
        (&["verify", "--hex", hex, ""], 2, ""),
        (&["verify", "--hex", hex, "🍑 peach"], 2, ""),
        // More symbols than a fingerprint holds, whatever the length.
        (&["verify", "--hex", hex, "--", &"🍑".repeat(65)], 2, ""),
        // Text that is also the name of an option is never a match.
        (&["verify", "--hex", hex, "--", "--help"], 2, ""),
        (&["verify", "--hex", hex, "--", "--version"], 2, ""),
        (&["verify", "--hex", hex, "--help"], 3, ""),
        (&["verify", "--hex", hex, "-h"], 3, ""),
        (&["verify", "--hex", hex, "--version"], 3, ""),
    ];
    for (args, status, stdout) in cases {
        assert_eq!(
            run(args),
            Outcome {
                status: *status,
                stdout: (*stdout).to_owned()
            },
            "{args:?}"
        );
    }
}

/// FAILURE PATH: a wrong option or value and an unreadable input exit 3 and
/// print nothing on standard output, so 2 means only an unparsed fingerprint.
#[test]
fn wrong_arguments_and_unreadable_input_exit_3() {
    let cases: &[&[&str]] = &[
        &["--format", "svg"],
        &["--length", "many"],
        &["--length", "1025", "--hex", "00"],
        &["--hex", "0"],
        &["--hex", "zz"],
        &["--hex", "00", "--file", "key.bin"],
        &["--label", "ED25519", "--hex", "00"],
        &[
            "--format",
            "randomart",
            "--label",
            "two\nlines",
            "--hex",
            "00",
        ],
        &["--file", "no-such-directory/no-such-file"],
        &["--length"],
        &["--unknown"],
        &["key.bin"],
        &["verify", "--hex", "00"],
        &["verify", "--hex", "00", "peach", "scorpion"],
        &["verify", "--length", "0", "--hex", "00", "peach"],
        &["verify", "--length", "65", "--hex", "00", "peach"],
        // The length is judged before the text and before the input is read.
        &["verify", "--length", "65", "peach griffin"],
        &["--format", "randomart", "--length", "5", "--hex", "00"],
        &["--help", "--hex", "00"],
        &["verify", "--format", "json", "--hex", "00", "peach"],
    ];
    for args in cases {
        assert_eq!(
            run(args),
            Outcome {
                status: 3,
                stdout: String::new()
            },
            "{args:?}"
        );
    }
}
