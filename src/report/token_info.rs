use crate::Entry;
use crate::Severity::{self, Info};
use crate::report::util;
use crate::style::{RenderConfig, Style, write_padded};
use std::borrow::Cow;
use std::fmt::{Display, Formatter};
use std::ops::Range;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// A token info entry.
///
/// # Display
///
/// ```text
///  --> the/file/name.ext:8:5
///   |
/// 8 | the line text
///   |     ^^^^ --- the message text
///   |
/// ```
///
/// An empty message shows only the carets.
/// A zero-length token with a message shows a single caret.
#[must_use]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub struct TokenInfo<'a> {
    severity: Severity,
    file_name: &'a str,
    line: usize,
    column: usize,
    line_text: &'a str,
    token_len: usize,
    message: &'a str,
}

impl<'a> TokenInfo<'a> {
    //! Construction

    /// Creates a new token info entry.
    ///
    /// - `line` and `column` are 1-indexed and clamped to at least 1.
    /// - Only the first line of `line_text` is kept.
    /// - `token_len` is clamped to the remaining characters on the line.
    pub fn new(
        severity: Severity,
        file_name: &'a str,
        line: usize,
        column: usize,
        line_text: &'a str,
        token_len: usize,
        message: &'a str,
    ) -> Self {
        let line: usize = line.max(1);
        let column: usize = column.max(1);
        let line_text: &str = util::split_lines(line_text).next().unwrap_or("");
        let max_len: usize = line_text
            .chars()
            .count()
            .saturating_sub(column.saturating_sub(1));
        Self {
            severity,
            file_name,
            line,
            column,
            line_text,
            token_len: token_len.min(max_len),
            message,
        }
    }

    /// Creates a new token info for the token at the byte `range` of the `source`.
    ///
    /// The line, column, line text, and token length are computed from the `source`.
    /// The line text excludes the line ending.
    /// A token that spans multiple lines is cut off at the end of its first line.
    ///
    /// # Panics
    ///
    /// - Panics if `range.start > range.end`.
    /// - Panics if `range` is out of bounds of `source`.
    /// - Panics if `range` does not lie on char boundaries of `source`.
    pub fn from_source(
        severity: Severity,
        file_name: &'a str,
        source: &'a str,
        range: Range<usize>,
        message: &'a str,
    ) -> Self {
        assert!(
            range.start <= range.end,
            "range start must not exceed range end"
        );
        let before: &str = &source[..range.start];
        let line_start: usize = before.rfind('\n').map_or(0, |i| i + 1);
        let line_text: &str = source[line_start..].lines().next().unwrap_or("");
        let line_char_count: usize = line_text.chars().count();
        let col_chars: usize = before[line_start..].chars().count().min(line_char_count);
        let token_len: usize = source[range]
            .chars()
            .count()
            .min(line_char_count.saturating_sub(col_chars));
        Self {
            severity,
            file_name,
            line: before.matches('\n').count() + 1,
            column: col_chars + 1,
            line_text,
            token_len,
            message,
        }
    }
}

impl<'a> TokenInfo<'a> {
    //! Properties

    /// Gets the severity.
    pub const fn severity(&self) -> Severity {
        self.severity
    }

    /// Gets the file name.
    #[must_use]
    pub const fn file_name(&self) -> &'a str {
        self.file_name
    }

    /// Gets the 1-indexed line number.
    #[must_use]
    pub const fn line(&self) -> usize {
        self.line
    }

    /// Gets the 1-indexed column number.
    #[must_use]
    pub const fn column(&self) -> usize {
        self.column
    }

    /// Gets the text content of the line.
    #[must_use]
    pub const fn line_text(&self) -> &'a str {
        self.line_text
    }

    /// Gets the length of the token in characters.
    #[must_use]
    pub const fn token_len(&self) -> usize {
        self.token_len
    }

    /// Gets the message displayed under the token.
    #[must_use]
    pub const fn message(&self) -> &'a str {
        self.message
    }

    fn layout(&self) -> TokenLayout<'a> {
        let gutter_width: usize = count_digits(self.line);
        let file_name: Cow<'a, str> = util::sanitize_single_line(self.file_name);
        let col_index: usize = self.column.saturating_sub(1);
        let token_end: usize = col_index.saturating_add(self.token_len);
        let needs_expand: bool = self.line_text.contains(['\t', '\r']);

        let mut expanded: String = if needs_expand {
            String::with_capacity(self.line_text.len())
        } else {
            String::new()
        };
        let mut col: usize = 0;
        let mut indent_width: Option<usize> = None;
        let mut caret_end_col: usize = 0;

        for (idx, ch) in self.line_text.chars().enumerate() {
            if idx == col_index {
                indent_width = Some(col);
            }
            match ch {
                '\t' => {
                    let spaces: usize = util::TAB_WIDTH - (col % util::TAB_WIDTH);
                    for _ in 0..spaces {
                        expanded.push(' ');
                    }
                    col += spaces;
                }
                '\r' => {
                    expanded.push(' ');
                    col += 1;
                }
                _ => {
                    if needs_expand {
                        expanded.push(ch);
                    }
                    col += ch.width().unwrap_or(0);
                }
            }
            if idx < token_end {
                caret_end_col = col;
            }
        }

        let indent_width: usize = indent_width.unwrap_or(col);
        let token_width: usize = if self.token_len == 0 {
            0
        } else {
            caret_end_col.saturating_sub(indent_width)
        };
        let caret_count: usize = if self.message.is_empty() {
            token_width
        } else {
            token_width.max(1)
        };
        let line_text: Cow<'a, str> = if needs_expand {
            Cow::Owned(expanded)
        } else {
            Cow::Borrowed(self.line_text)
        };

        TokenLayout {
            gutter_width,
            file_name,
            line_text,
            indent_width,
            caret_count,
        }
    }

    fn write_unpadded(
        &self,
        f: &mut Formatter<'_>,
        config: RenderConfig,
        layout: &TokenLayout<'_>,
    ) -> std::fmt::Result {
        let info_style: Style = Style::severity(Info);
        let token_style: Style = Style::severity(self.severity);

        // File location.
        util::write_repeat(f, ' ', layout.gutter_width)?;
        config.write_styled(f, info_style, "-->")?;
        write!(f, " {}:{}:{}", layout.file_name, self.line, self.column)?;

        // Blank separator.
        f.write_str("\n")?;
        util::write_repeat(f, ' ', layout.gutter_width)?;
        config.write_styled(f, info_style, " |")?;

        // Source line.
        f.write_str("\n")?;
        if layout.line_text.is_empty() {
            config.write_styled_with(f, info_style, |f| write!(f, "{} |", self.line))?;
        } else {
            config.write_styled_with(f, info_style, |f| write!(f, "{} | ", self.line))?;
            f.write_str(&layout.line_text)?;
        }

        // Carets and message.
        if layout.caret_count > 0 {
            f.write_str("\n")?;
            util::write_repeat(f, ' ', layout.gutter_width)?;
            config.write_styled(f, info_style, " | ")?;
            util::write_repeat(f, ' ', layout.indent_width)?;
            if self.message.is_empty() {
                config.write_styled_with(f, token_style, |f| {
                    util::write_repeat(f, '^', layout.caret_count)
                })?;
            } else {
                let continuation_indent: usize = layout.indent_width + layout.caret_count + 5;
                for (line_idx, msg_line) in util::split_lines(self.message).enumerate() {
                    let expanded_msg: Cow<'_, str> = util::expand_line(msg_line);
                    if line_idx == 0 {
                        config.write_styled_with(f, token_style, |f| {
                            util::write_repeat(f, '^', layout.caret_count)?;
                            if expanded_msg.is_empty() {
                                f.write_str(" ---")
                            } else {
                                f.write_str(" --- ")?;
                                f.write_str(&expanded_msg)
                            }
                        })?;
                    } else {
                        f.write_str("\n")?;
                        util::write_repeat(f, ' ', layout.gutter_width)?;
                        if expanded_msg.is_empty() {
                            config.write_styled(f, info_style, " |")?;
                        } else {
                            config.write_styled(f, info_style, " | ")?;
                            util::write_repeat(f, ' ', continuation_indent)?;
                            config.write_styled(f, token_style, &expanded_msg)?;
                        }
                    }
                }
            }
        }

        // Closing separator.
        f.write_str("\n")?;
        util::write_repeat(f, ' ', layout.gutter_width)?;
        config.write_styled(f, info_style, " |")
    }
}

#[cfg(test)]
impl crate::style::Render for TokenInfo<'_> {
    fn fmt_with(&self, f: &mut Formatter<'_>, config: RenderConfig) -> std::fmt::Result {
        let layout: TokenLayout<'_> = self.layout();
        write_padded(
            f,
            || layout.plain_width(self.line, self.column, self.message),
            |f| self.write_unpadded(f, config, &layout),
        )
    }
}

struct TokenLayout<'a> {
    gutter_width: usize,
    file_name: Cow<'a, str>,
    line_text: Cow<'a, str>,
    indent_width: usize,
    caret_count: usize,
}

impl TokenLayout<'_> {
    fn plain_width(&self, line: usize, column: usize, message: &str) -> usize {
        let mut width: usize = 0;
        width += self.gutter_width
            + 3
            + 1
            + self.file_name.width()
            + 1
            + count_digits(line)
            + 1
            + count_digits(column);
        width += self.gutter_width + 2;
        width += self.gutter_width + 2;
        if !self.line_text.is_empty() {
            width += 1 + self.line_text.width();
        }
        if self.caret_count > 0 {
            width += self.gutter_width + 3 + self.indent_width + self.caret_count;
            if !message.is_empty() {
                let continuation_indent: usize = self.indent_width + self.caret_count + 5;
                for (line_idx, msg_line) in util::split_lines(message).enumerate() {
                    let expanded_msg: Cow<'_, str> = util::expand_line(msg_line);
                    if line_idx == 0 {
                        if expanded_msg.is_empty() {
                            width += 4;
                        } else {
                            width += 5 + expanded_msg.width();
                        }
                    } else if expanded_msg.is_empty() {
                        width += self.gutter_width + 2;
                    } else {
                        width += self.gutter_width + 3 + continuation_indent + expanded_msg.width();
                    }
                }
            }
        }
        width += self.gutter_width + 2;
        width
    }
}

fn count_digits(mut n: usize) -> usize {
    let mut digits: usize = 1;
    while n >= 10 {
        n /= 10;
        digits += 1;
    }
    digits
}

impl From<&TokenInfo<'_>> for Entry {
    fn from(info: &TokenInfo<'_>) -> Entry {
        let layout: TokenLayout<'_> = info.layout();
        let spaces: String = util::char_count(' ', layout.gutter_width);
        let line_number: String = info.line.to_string();
        let info_style: Style = Style::severity(Info);
        let token_style: Style = Style::severity(info.severity);
        let mut entry: Entry = Entry::with_capacity(
            layout.file_name.len() + layout.line_text.len() + info.message.len() + 64,
            16,
        );

        // File location.
        entry.push_plain(&spaces);
        entry.push(info_style, "-->");
        entry.push_plain(format!(
            " {}:{}:{}",
            layout.file_name, info.line, info.column
        ));

        // Blank separator.
        entry.push_plain("\n");
        entry.push_plain(&spaces);
        entry.push(info_style, " |");

        // Source line.
        entry.push_plain("\n");
        entry.push(info_style, &line_number);
        if layout.line_text.is_empty() {
            entry.push(info_style, " |");
        } else {
            entry.push(info_style, " | ");
            entry.push_plain(layout.line_text.as_ref());
        }

        // Carets and message.
        if layout.caret_count > 0 {
            let indent: String = util::char_count(' ', layout.indent_width);
            let carets: String = util::char_count('^', layout.caret_count);
            entry.push_plain("\n");
            entry.push_plain(&spaces);
            entry.push(info_style, " | ");
            entry.push_plain(&indent);
            if info.message.is_empty() {
                entry.push(token_style, &carets);
            } else {
                let continuation_indent: String =
                    util::char_count(' ', layout.indent_width + layout.caret_count + 5);
                for (line_idx, msg_line) in util::split_lines(info.message).enumerate() {
                    let expanded_msg: Cow<'_, str> = util::expand_line(msg_line);
                    if line_idx == 0 {
                        entry.push(token_style, &carets);
                        if expanded_msg.is_empty() {
                            entry.push(token_style, " ---");
                        } else {
                            entry.push(token_style, " --- ");
                            entry.push(token_style, expanded_msg.as_ref());
                        }
                    } else {
                        entry.push_plain("\n");
                        entry.push_plain(&spaces);
                        if expanded_msg.is_empty() {
                            entry.push(info_style, " |");
                        } else {
                            entry.push(info_style, " | ");
                            entry.push_plain(&continuation_indent);
                            entry.push(token_style, expanded_msg.as_ref());
                        }
                    }
                }
            }
        }

        // Closing separator.
        entry.push_plain("\n");
        entry.push_plain(&spaces);
        entry.push(info_style, " |");
        entry
    }
}

impl From<TokenInfo<'_>> for Entry {
    fn from(info: TokenInfo<'_>) -> Entry {
        Entry::from(&info)
    }
}

impl Display for TokenInfo<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let layout: TokenLayout<'_> = self.layout();
        write_padded(
            f,
            || layout.plain_width(self.line, self.column, self.message),
            |f| self.write_unpadded(f, RenderConfig::current(), &layout),
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::Severity::{Error, Warning};
    use crate::style::RenderConfig;
    use crate::{Entry, TokenInfo};

    fn from_source(source: &str, start: usize, end: usize) -> (usize, usize, &str, usize) {
        let info: TokenInfo = TokenInfo::from_source(Error, "f", source, start..end, "m");
        (
            info.line(),
            info.column(),
            info.line_text(),
            info.token_len(),
        )
    }

    #[test]
    fn from_source_first_line() {
        assert_eq!(from_source("let x = 42;", 4, 5), (1, 5, "let x = 42;", 1));
    }

    #[test]
    fn from_source_later_line() {
        assert_eq!(from_source("a\nbc\n  def\n", 7, 10), (3, 3, "  def", 3));
    }

    #[test]
    fn from_source_crlf() {
        assert_eq!(from_source("a\r\nbc\r\n", 3, 5), (2, 1, "bc", 2));
    }

    #[test]
    fn from_source_crlf_on_lf() {
        // Range landing on '\n' or between '\r' and '\n' must stay within line bounds.
        assert_eq!(from_source("a\r\nb", 2, 3), (1, 2, "a", 0));
        assert_eq!(from_source("a\r\nb", 2, 2), (1, 2, "a", 0));
        let info: TokenInfo = TokenInfo::from_source(Error, "f", "a\r\nb", 2..3, "eol");
        let rendered: String = format!("{}", RenderConfig::PLAIN.render(&info));
        assert_eq!(rendered, " --> f:1:2\n  |\n1 | a\n  |  ^ --- eol\n  |");
    }

    #[test]
    fn from_source_counts_chars() {
        assert_eq!(
            from_source("// 你好\nstruct 你 {}", 17, 20),
            (2, 8, "struct 你 {}", 1)
        );
    }

    #[test]
    fn from_source_end_of_input() {
        assert_eq!(from_source("a {\n", 4, 4), (2, 1, "", 0));
    }

    #[test]
    fn from_source_cuts_multi_line_token() {
        assert_eq!(from_source("x // note\ny", 2, 10), (1, 3, "x // note", 7));
    }

    #[test]
    #[should_panic(expected = "range start must not exceed range end")]
    #[allow(clippy::reversed_empty_ranges)]
    fn from_source_inverted_range_panics() {
        let _ = TokenInfo::from_source(Error, "f", "abc", 2..1, "m");
    }

    #[test]
    fn new_clamps_out_of_contract_inputs() {
        let info: TokenInfo = TokenInfo::new(Error, "f", 0, 0, "abc\ndef", 99, "bad");
        assert_eq!(info.severity(), Error);
        assert_eq!(info.file_name(), "f");
        assert_eq!(info.line(), 1);
        assert_eq!(info.column(), 1);
        assert_eq!(info.line_text(), "abc");
        assert_eq!(info.token_len(), 3);
        assert_eq!(info.message(), "bad");

        let huge: TokenInfo = TokenInfo::new(Error, "f", 1, usize::MAX, "abc", usize::MAX, "");
        assert_eq!(huge.token_len(), 0);
        let _ = format!("{}", RenderConfig::PLAIN.render(&huge));
    }

    #[test]
    fn display_dark_and_entry_match() {
        let info: TokenInfo = TokenInfo::new(
            Warning,
            "the/file/name.ext",
            12,
            5,
            "the line text",
            4,
            "the 'line' token",
        );

        let expected: &str = concat!(
            "  \x1b[94m-->\x1b[0m the/file/name.ext:12:5\n",
            "  \x1b[94m |\x1b[0m\n",
            "\x1b[94m12 | \x1b[0mthe line text\n",
            "  \x1b[94m | \x1b[0m    \x1b[93m^^^^ --- the 'line' token\x1b[0m\n",
            "  \x1b[94m |\x1b[0m",
        );
        let direct: String = format!("{}", RenderConfig::DARK.render(&info));
        assert_eq!(direct, expected);

        let entry: Entry = Entry::from(&info);
        let via_entry: String = format!("{}", RenderConfig::DARK.render(&entry));
        assert_eq!(via_entry, expected);
    }

    #[test]
    fn display_light() {
        let info: TokenInfo = TokenInfo::new(Warning, "f", 1, 1, "x", 1, "warn");
        let light: String = format!("{}", RenderConfig::LIGHT.render(&info));
        let expected: &str = concat!(
            " \x1b[34m-->\x1b[0m f:1:1\n",
            " \x1b[34m |\x1b[0m\n",
            "\x1b[34m1 | \x1b[0mx\n",
            " \x1b[34m | \x1b[0m\x1b[33m^ --- warn\x1b[0m\n",
            " \x1b[34m |\x1b[0m",
        );
        assert_eq!(light, expected);
    }

    #[test]
    fn display_without_message() {
        let info: TokenInfo = TokenInfo::new(Error, "f", 1, 3, "a bc", 2, "");
        let dark: String = format!("{}", RenderConfig::DARK.render(&info));
        let expected: &str = concat!(
            " \x1b[94m-->\x1b[0m f:1:3\n",
            " \x1b[94m |\x1b[0m\n",
            "\x1b[94m1 | \x1b[0ma bc\n",
            " \x1b[94m | \x1b[0m  \x1b[91m^^\x1b[0m\n",
            " \x1b[94m |\x1b[0m",
        );
        assert_eq!(dark, expected);
        assert_eq!(
            format!("{}", RenderConfig::DARK.render(&Entry::from(info))),
            expected
        );
    }

    #[test]
    fn display_zero_len_with_and_without_message() {
        let with_msg: TokenInfo =
            TokenInfo::from_source(Error, "f", "a {\n", 4..4, "unexpected EOF");
        let expected_msg: &str = concat!(
            " --> f:2:1\n",
            "  |\n",
            "2 |\n",
            "  | ^ --- unexpected EOF\n",
            "  |",
        );
        assert_eq!(
            format!("{}", RenderConfig::PLAIN.render(&with_msg)),
            expected_msg
        );
        assert_eq!(Entry::from(with_msg).as_str(), expected_msg);

        let no_msg: TokenInfo = TokenInfo::from_source(Error, "f", "a {\n", 4..4, "");
        let expected_no_msg: &str = " --> f:2:1\n  |\n2 |\n  |";
        assert_eq!(
            format!("{}", RenderConfig::PLAIN.render(&no_msg)),
            expected_no_msg
        );
        assert_eq!(Entry::from(no_msg).as_str(), expected_no_msg);
    }

    #[test]
    fn display_tabs_unicode_and_multiline_message() {
        let tabbed: TokenInfo = TokenInfo::new(Error, "f", 1, 6, "\tlet x = 42;", 1, "here");
        let expected_tab: &str = concat!(
            " --> f:1:6\n",
            "  |\n",
            "1 |     let x = 42;\n",
            "  |         ^ --- here\n",
            "  |",
        );
        assert_eq!(
            format!("{}", RenderConfig::PLAIN.render(&tabbed)),
            expected_tab
        );
        assert_eq!(Entry::from(tabbed).as_str(), expected_tab);

        let unicode: TokenInfo =
            TokenInfo::from_source(Error, "f", "// 你好\nstruct 你 {}", 17..20, "wide");
        let expected_unicode: &str = concat!(
            " --> f:2:8\n",
            "  |\n",
            "2 | struct 你 {}\n",
            "  |        ^^ --- wide\n",
            "  |",
        );
        assert_eq!(
            format!("{}", RenderConfig::PLAIN.render(&unicode)),
            expected_unicode
        );
        assert_eq!(Entry::from(unicode).as_str(), expected_unicode);

        let multi: TokenInfo = TokenInfo::new(
            Error,
            "f",
            100,
            5,
            "let x = \"hi\";",
            1,
            "expected `i32`\nfound `&str`",
        );
        let expected_multi: &str = concat!(
            "   --> f:100:5\n",
            "    |\n",
            "100 | let x = \"hi\";\n",
            "    |     ^ --- expected `i32`\n",
            "    |           found `&str`\n",
            "    |",
        );
        assert_eq!(
            format!("{}", RenderConfig::PLAIN.render(&multi)),
            expected_multi
        );
        assert_eq!(Entry::from(multi).as_str(), expected_multi);
    }

    #[test]
    fn display_bare_cr_and_padding() {
        let cr: TokenInfo = TokenInfo::new(Error, "f", 1, 3, "a\rb", 1, "b");
        assert_eq!(
            format!("{}", RenderConfig::PLAIN.render(&cr)),
            " --> f:1:3\n  |\n1 | a b\n  |   ^ --- b\n  |"
        );

        let simple: TokenInfo = TokenInfo::new(Error, "f", 1, 1, "x", 0, "");
        // Plain display width is 21.
        let padded: String = format!("{:<23}", RenderConfig::PLAIN.render(&simple));
        assert_eq!(padded, " --> f:1:1\n  |\n1 | x\n  |  ");
    }
}
