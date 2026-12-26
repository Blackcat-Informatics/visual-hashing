// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! `visual-hash`: print the visual fingerprint of some bytes, or check a
//! fingerprint that a person typed or read back.
//!
//! The contract of the tool, its options, its JSON shape and its exit
//! statuses, is the text of [`USAGE`] and the command-line section of the
//! repository's `README.md`.

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::fmt::Write as _;
use std::io::{self, Read, Write};
use std::process::ExitCode;

use visual_hashing::{
    emoji_indices, emojihash, emojihash_labels, randomart, EmojiHash, DEFAULT_LENGTH, EMOJI, LABELS,
};

/// The text of `--help`.
const USAGE: &str = "\
visual-hash: print or check the visual fingerprint of some bytes

USAGE
    visual-hash [--format FORMAT] [--length N] [--label TEXT] [INPUT]
    visual-hash verify [--length N] [INPUT] [--] FINGERPRINT
    visual-hash --help | -h
    visual-hash --version

INPUT
    --file PATH   read the bytes of a file
    --hex HEX     take the bytes that the hexadecimal digits encode
    With neither, the bytes are read from standard input. The whole input is
    held in memory.

OPTIONS
    --format FORMAT   emoji (the default), labels, pairs, randomart or json
    --length N        the number of symbols, 11 by default. Printing accepts
                      0 to 1024, and 0 prints one symbol. verify accepts 1 to 64.
                      It does not apply to --format randomart.
    --label TEXT      the header label of --format randomart; refused with
                      another format and when it holds a control character
    --                end of the options; what follows is not read as one

    --help, -h and --version are whole invocations and take no other argument.

FORMATS
    emoji       the emoji of the fingerprint, separated by spaces
    labels      the names of the same symbols, separated by spaces
    pairs       each emoji with its name, separated by commas
    randomart   a randomart grid of the input bytes themselves, which are
                meant to be a digest of at most 32 bytes
    json        one object on one line, with the keys bits, emoji, indices,
                input_bytes, labels, length and pairs

VERIFY
    FINGERPRINT is emoji or names, as the emoji and labels formats print them.
    It matches when it equals the fingerprint of the input at the length of
    --length. A correct fingerprint of another length is a mismatch, and a
    text of more than 64 symbols does not parse. Text that begins with a
    hyphen is read as an option unless -- stands before it.

EXIT STATUS
    0   printed, or the fingerprint matches
    1   the fingerprint does not match
    2   the fingerprint text does not parse
    3   a wrong option or value, or input or output failed
";

/// The largest `--length` that printing accepts.
const MAX_PRINT_LENGTH: usize = 1024;

/// The exit status of a fingerprint that does not match.
const EXIT_MISMATCH: u8 = 1;
/// The exit status of a fingerprint text that does not parse.
const EXIT_UNPARSED: u8 = 2;
/// The exit status of a wrong option or value and of failed input or output.
const EXIT_FAILED: u8 = 3;

/// A failure that ends the run, with the exit status it gives.
struct Failure {
    status: u8,
    message: String,
}

impl Failure {
    fn failed(message: impl Into<String>) -> Self {
        Self {
            status: EXIT_FAILED,
            message: message.into(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Emoji,
    Labels,
    Pairs,
    Randomart,
    Json,
}

/// Where the bytes come from.
enum Source {
    Stdin,
    File(OsString),
    Hex(Vec<u8>),
}

/// What the arguments ask for.
enum Command {
    Help,
    Version,
    Print {
        format: Format,
        length: usize,
        label: String,
        source: Source,
    },
    Verify {
        length: usize,
        source: Source,
        fingerprint: OsString,
    },
}

fn main() -> ExitCode {
    let stdout = io::stdout();
    match run(std::env::args_os().skip(1), &mut stdout.lock()) {
        Ok(status) => ExitCode::from(status),
        Err(failure) => {
            // Nothing more can be done if standard error is closed too.
            let _ = writeln!(io::stderr(), "visual-hash: {}", failure.message);
            ExitCode::from(failure.status)
        }
    }
}

/// Run the tool on `args`, the arguments after the program name, writing its
/// result to `out`, and return the exit status.
fn run(args: impl Iterator<Item = OsString>, out: &mut dyn Write) -> Result<u8, Failure> {
    let text = match parse(args)? {
        Command::Help => return emit(out, USAGE, 0),
        Command::Version => {
            return emit(
                out,
                concat!("visual-hash ", env!("CARGO_PKG_VERSION"), "\n"),
                0,
            )
        }
        Command::Print {
            format,
            length,
            label,
            source,
        } => {
            let data = read(source)?;
            let mut text = print(&data, format, length, &label);
            text.push('\n');
            text
        }
        Command::Verify {
            length,
            source,
            fingerprint,
        } => {
            // The text is parsed before the input is read, so that text which
            // does not parse is reported whatever the input holds.
            let candidate: EmojiHash = fingerprint
                .to_str()
                .ok_or_else(|| "the fingerprint is not UTF-8".to_owned())
                .and_then(|text| text.parse().map_err(|error| format!("{error}")))
                .map_err(|message| Failure {
                    status: EXIT_UNPARSED,
                    message: format!("the fingerprint does not parse: {message}"),
                })?;
            let expected = EmojiHash::new(&read(source)?, length)
                .map_err(|error| Failure::failed(format!("{error}")))?;
            return if candidate == expected {
                emit(out, "match\n", 0)
            } else {
                emit(out, "mismatch\n", EXIT_MISMATCH)
            };
        }
    };
    emit(out, &text, 0)
}

/// Write `text` and return `status`.
fn emit(out: &mut dyn Write, text: &str, status: u8) -> Result<u8, Failure> {
    out.write_all(text.as_bytes())
        .and_then(|()| out.flush())
        .map_err(|error| Failure::failed(format!("writing the result: {error}")))?;
    Ok(status)
}

/// The text of one format, without its final newline.
fn print(data: &[u8], format: Format, length: usize, label: &str) -> String {
    match format {
        Format::Emoji => emojihash(data, length),
        Format::Labels => emojihash_labels(data, length),
        Format::Pairs => pairs(&emoji_indices(data, length)),
        Format::Randomart => randomart(data, label),
        Format::Json => {
            let indices = emoji_indices(data, length);
            let mut list = String::new();
            for (n, index) in indices.iter().enumerate() {
                let comma = if n > 0 { "," } else { "" };
                write!(list, "{comma}{index}").expect("writing to a string");
            }
            // No value needs an escape: the emoji and the names hold no quote,
            // backslash or control character.
            format!(
                "{{\"bits\":{},\"emoji\":\"{}\",\"indices\":[{list}],\"input_bytes\":{},\
                 \"labels\":\"{}\",\"length\":{},\"pairs\":\"{}\"}}",
                indices.len() * 6,
                emojihash(data, length),
                data.len(),
                emojihash_labels(data, length),
                indices.len(),
                pairs(&indices),
            )
        }
    }
}

/// Each emoji with its name, as `EmojiHash::paired` writes them.
fn pairs(indices: &[usize]) -> String {
    let mut text = String::new();
    for (n, &index) in indices.iter().enumerate() {
        let comma = if n > 0 { ", " } else { "" };
        write!(text, "{comma}{} {}", EMOJI[index], LABELS[index]).expect("writing to a string");
    }
    text
}

/// Read the whole input into memory.
fn read(source: Source) -> Result<Vec<u8>, Failure> {
    match source {
        Source::Hex(bytes) => Ok(bytes),
        Source::File(path) => std::fs::read(&path).map_err(|error| {
            Failure::failed(format!("reading {}: {error}", path.to_string_lossy()))
        }),
        Source::Stdin => {
            let mut bytes = Vec::new();
            io::stdin()
                .lock()
                .read_to_end(&mut bytes)
                .map_err(|error| Failure::failed(format!("reading standard input: {error}")))?;
            Ok(bytes)
        }
    }
}

/// Read the arguments into a command, or say what is wrong with them.
fn parse(args: impl Iterator<Item = OsString>) -> Result<Command, Failure> {
    let args: Vec<OsString> = args.collect();
    // Help and the version are whole invocations. Inside any other invocation
    // the same text is an unknown option, so that no fingerprint text can make
    // `verify` exit 0 without a match.
    if let [only] = args.as_slice() {
        match only.to_str() {
            Some("--help" | "-h") => return Ok(Command::Help),
            Some("--version") => return Ok(Command::Version),
            _ => {}
        }
    }
    let mut args = args.into_iter().peekable();
    let verify = args.next_if(|arg| arg == "verify").is_some();

    let mut format = None;
    let mut length = None;
    let mut label = None;
    let mut source = None;
    let mut positional = Vec::new();
    let mut options = true;
    while let Some(arg) = args.next() {
        let name = arg.to_str().filter(|name| options && name.starts_with('-'));
        let Some(name) = name else {
            positional.push(arg);
            continue;
        };
        let mut value = |name: &str| {
            args.next()
                .ok_or_else(|| Failure::failed(format!("{name} needs a value")))
        };
        match name {
            "--" => options = false,
            "--format" => set(&mut format, name, parse_format(&text(value(name)?, name)?)?)?,
            "--length" => set(&mut length, name, parse_length(&text(value(name)?, name)?)?)?,
            "--label" => set(&mut label, name, parse_label(text(value(name)?, name)?)?)?,
            "--file" => set(&mut source, "the input", Source::File(value(name)?))?,
            "--hex" => {
                let bytes = parse_hex(&text(value(name)?, name)?)?;
                set(&mut source, "the input", Source::Hex(bytes))?;
            }
            other => {
                return Err(Failure::failed(format!(
                    "unknown option {other}; see --help"
                )))
            }
        }
    }

    let length_given = length.is_some();
    let length = length.unwrap_or(DEFAULT_LENGTH);
    let source = source.unwrap_or(Source::Stdin);
    let mut positional = positional.into_iter();
    if verify {
        if format.is_some() || label.is_some() {
            return Err(Failure::failed("verify takes no --format and no --label"));
        }
        if !(1..=EmojiHash::MAX_LENGTH).contains(&length) {
            return Err(Failure::failed(format!(
                "verify needs a --length from 1 to {}, found {length}",
                EmojiHash::MAX_LENGTH
            )));
        }
        let (Some(fingerprint), None) = (positional.next(), positional.next()) else {
            return Err(Failure::failed(
                "verify takes exactly one fingerprint; quote it as one argument",
            ));
        };
        return Ok(Command::Verify {
            length,
            source,
            fingerprint,
        });
    }
    if let Some(extra) = positional.next() {
        return Err(Failure::failed(format!(
            "unexpected argument {}; name a file with --file",
            extra.to_string_lossy()
        )));
    }
    let format = format.unwrap_or(Format::Emoji);
    if label.is_some() && format != Format::Randomart {
        return Err(Failure::failed(
            "--label applies only to --format randomart",
        ));
    }
    if length_given && format == Format::Randomart {
        return Err(Failure::failed(
            "--length does not apply to --format randomart",
        ));
    }
    if length > MAX_PRINT_LENGTH {
        return Err(Failure::failed(format!(
            "--length is at most {MAX_PRINT_LENGTH}, found {length}"
        )));
    }
    Ok(Command::Print {
        format,
        length,
        label: label.unwrap_or_default(),
        source,
    })
}

/// Store an option's value, refusing a second one.
fn set<T>(slot: &mut Option<T>, name: &str, value: T) -> Result<(), Failure> {
    if slot.replace(value).is_some() {
        return Err(Failure::failed(format!("{name} is given more than once")));
    }
    Ok(())
}

/// The value of an option as text.
fn text(value: OsString, name: &str) -> Result<String, Failure> {
    value
        .into_string()
        .map_err(|_| Failure::failed(format!("the value of {name} is not UTF-8")))
}

fn parse_format(value: &str) -> Result<Format, Failure> {
    match value {
        "emoji" => Ok(Format::Emoji),
        "labels" => Ok(Format::Labels),
        "pairs" => Ok(Format::Pairs),
        "randomart" => Ok(Format::Randomart),
        "json" => Ok(Format::Json),
        other => Err(Failure::failed(format!(
            "unknown format {other}; use emoji, labels, pairs, randomart or json"
        ))),
    }
}

fn parse_length(value: &str) -> Result<usize, Failure> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(Failure::failed(format!(
            "--length takes a whole number, found {value}"
        )));
    }
    value
        .parse()
        .map_err(|_| Failure::failed(format!("--length {value} is too large")))
}

/// A randomart label must stay on its line.
fn parse_label(value: String) -> Result<String, Failure> {
    if value.chars().any(char::is_control) {
        return Err(Failure::failed("--label holds a control character"));
    }
    Ok(value)
}

fn parse_hex(value: &str) -> Result<Vec<u8>, Failure> {
    let digits = value.as_bytes();
    if digits.len() % 2 != 0 {
        return Err(Failure::failed(
            "--hex takes an even number of hexadecimal digits",
        ));
    }
    digits
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&[high, low]| {
            let digit = |byte: u8| char::from(byte).to_digit(16);
            match (digit(high), digit(low)) {
                (Some(high), Some(low)) => Ok((high * 16 + low) as u8),
                _ => Err(Failure::failed(
                    "--hex takes only the digits 0 to 9 and a to f",
                )),
            }
        })
        .collect()
}
