use std::borrow::Cow;
use std::fmt::{Formatter, Write};
use unicode_width::UnicodeWidthChar;

pub(crate) const TAB_WIDTH: usize = 4;

/// Generates `c` `count` times.
pub fn char_count(c: char, count: usize) -> String {
    std::iter::repeat_n(c, count).collect()
}

/// Writes `c` `count` times directly to the formatter.
pub fn write_repeat(f: &mut Formatter<'_>, c: char, count: usize) -> std::fmt::Result {
    for _ in 0..count {
        f.write_char(c)?;
    }
    Ok(())
}

/// Splits text into lines while stripping trailing carriage returns.
pub fn split_lines(text: &str) -> impl Iterator<Item = &str> {
    text.split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
}

/// Expands tabs to tab stops and replaces bare carriage returns with spaces.
pub fn expand_line(text: &str) -> Cow<'_, str> {
    if !text.contains(['\t', '\r']) {
        return Cow::Borrowed(text);
    }
    let mut out: String = String::with_capacity(text.len());
    let mut col: usize = 0;
    for ch in text.chars() {
        match ch {
            '\t' => {
                let spaces: usize = TAB_WIDTH - (col % TAB_WIDTH);
                for _ in 0..spaces {
                    out.push(' ');
                }
                col += spaces;
            }
            '\r' => {
                out.push(' ');
                col += 1;
            }
            _ => {
                out.push(ch);
                col += ch.width().unwrap_or(0);
            }
        }
    }
    Cow::Owned(out)
}

/// Sanitizes a single-line label by expanding tabs and replacing line breaks with spaces.
pub fn sanitize_single_line(text: &str) -> Cow<'_, str> {
    if !text.contains(['\t', '\r', '\n']) {
        return Cow::Borrowed(text);
    }
    let mut out: String = String::with_capacity(text.len());
    let mut col: usize = 0;
    for ch in text.chars() {
        match ch {
            '\t' => {
                let spaces: usize = TAB_WIDTH - (col % TAB_WIDTH);
                for _ in 0..spaces {
                    out.push(' ');
                }
                col += spaces;
            }
            '\r' | '\n' => {
                out.push(' ');
                col += 1;
            }
            _ => {
                out.push(ch);
                col += ch.width().unwrap_or(0);
            }
        }
    }
    Cow::Owned(out)
}
