// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! XML character data for the SVG renderings.

use core::fmt;

/// Write `text` as XML character data.
///
/// `&`, `<` and `>` become entities, and a carriage return becomes a character
/// reference so that an XML parser keeps it. A control character other than
/// tab, line feed and carriage return is written as U+FFFD, as are U+FFFE and
/// U+FFFF: XML cannot carry them.
pub(crate) fn write_text(f: &mut fmt::Formatter<'_>, text: &str) -> fmt::Result {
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
