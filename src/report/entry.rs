use crate::style::{RenderConfig, Style, write_padded};
use std::cmp::Ordering;
use std::fmt::{Display, Formatter};
use std::hash::{Hash, Hasher};
use unicode_width::UnicodeWidthStr;

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
struct Span {
    len: usize,
    style: Style,
}

/// A styled report entry.
///
/// Comparisons and hashing use the plain text content and ignore styling.
#[must_use]
#[derive(Clone, Default, Debug)]
pub struct Entry {
    text: String,
    spans: Vec<Span>,
}

impl Entry {
    //! Construction

    /// Creates an empty entry.
    pub const fn new() -> Self {
        Self {
            text: String::new(),
            spans: Vec::new(),
        }
    }

    /// Creates an entry with plain text.
    pub fn plain<S>(text: S) -> Self
    where
        S: Into<String>,
    {
        Self::styled(Style::plain(), text)
    }

    /// Creates an entry with styled text.
    pub fn styled<S>(style: Style, text: S) -> Self
    where
        S: Into<String>,
    {
        let text: String = text.into();
        let spans: Vec<Span> = if text.is_empty() {
            Vec::new()
        } else {
            vec![Span {
                len: text.len(),
                style,
            }]
        };
        Self { text, spans }
    }

    pub(crate) fn with_capacity(text_capacity: usize, span_capacity: usize) -> Self {
        Self {
            text: String::with_capacity(text_capacity),
            spans: Vec::with_capacity(span_capacity),
        }
    }
}

impl Entry {
    //! Properties

    /// Gets the plain text content without styling.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.text.as_str()
    }

    /// Returns whether the entry has no text.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// Gets the byte length of the plain text.
    #[must_use]
    pub fn len(&self) -> usize {
        self.text.len()
    }

    pub(crate) fn plain_width(&self) -> usize {
        self.text.width()
    }
}

impl Entry {
    //! Content

    /// Appends styled text to the entry.
    pub fn push<S>(&mut self, style: Style, text: S)
    where
        S: AsRef<str>,
    {
        let text: &str = text.as_ref();
        if text.is_empty() {
            return;
        }
        self.text.push_str(text);
        match self.spans.last_mut() {
            Some(last) if last.style == style => last.len += text.len(),
            _ => self.spans.push(Span {
                len: text.len(),
                style,
            }),
        }
    }

    /// Appends styled text to the entry.
    pub fn with<S>(mut self, style: Style, text: S) -> Self
    where
        S: AsRef<str>,
    {
        self.push(style, text);
        self
    }

    /// Appends plain text to the entry.
    pub fn push_plain<S>(&mut self, text: S)
    where
        S: AsRef<str>,
    {
        self.push(Style::plain(), text);
    }

    /// Appends plain text to the entry.
    pub fn with_plain<S>(mut self, text: S) -> Self
    where
        S: AsRef<str>,
    {
        self.push_plain(text);
        self
    }

    pub(crate) fn write_unpadded(
        &self,
        f: &mut Formatter<'_>,
        config: RenderConfig,
    ) -> std::fmt::Result {
        if !config.color {
            return f.write_str(&self.text);
        }
        let mut offset: usize = 0;
        for span in &self.spans {
            let end: usize = offset + span.len;
            config.write_styled(f, span.style, &self.text[offset..end])?;
            offset = end;
        }
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn span_count(&self) -> usize {
        self.spans.len()
    }
}

#[cfg(test)]
impl crate::style::Render for Entry {
    fn fmt_with(&self, f: &mut Formatter<'_>, config: RenderConfig) -> std::fmt::Result {
        write_padded(f, || self.plain_width(), |f| self.write_unpadded(f, config))
    }
}

impl From<&str> for Entry {
    fn from(text: &str) -> Self {
        Self::plain(text)
    }
}

impl From<String> for Entry {
    fn from(text: String) -> Self {
        Self::plain(text)
    }
}

impl From<&String> for Entry {
    fn from(text: &String) -> Self {
        Self::plain(text.as_str())
    }
}

impl AsRef<str> for Entry {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl Eq for Entry {}

impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
    }
}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> Ordering {
        self.text.cmp(&other.text)
    }
}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Hash for Entry {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.text.hash(state);
    }
}

impl Display for Entry {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write_padded(
            f,
            || self.plain_width(),
            |f| self.write_unpadded(f, RenderConfig::current()),
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::style::RenderConfig;
    use crate::{Entry, Severity, Style};
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    fn hash_of<T: Hash>(value: &T) -> u64 {
        let mut hasher: DefaultHasher = DefaultHasher::new();
        value.hash(&mut hasher);
        hasher.finish()
    }

    #[test]
    fn coalesces_adjacent_spans() {
        let entry: Entry = Entry::new()
            .with(Style::severity(Severity::Error), "a")
            .with(Style::severity(Severity::Error), "b")
            .with(Style::severity(Severity::Error), "")
            .with_plain("c")
            .with_plain("d");
        assert_eq!(entry.as_str(), "abcd");
        assert_eq!(entry.len(), 4);
        assert_eq!(entry.span_count(), 2);

        let rendered: String = format!("{}", RenderConfig::DARK.render(&entry));
        assert_eq!(rendered, "\x1b[91mab\x1b[0mcd");
    }

    #[test]
    fn equality_ordering_and_hashing_use_plain_text() {
        let a: Entry = Entry::from("ab");
        let b: Entry = Entry::new()
            .with(Style::severity(Severity::Error), "a")
            .with(Style::severity(Severity::Info), "b");
        let c: Entry = Entry::from("ac");

        assert_eq!(a, b);
        assert_eq!(hash_of(&a), hash_of(&b));
        assert!(b < c);
    }

    #[test]
    fn display_padding() {
        let entry: Entry = Entry::styled(Style::severity(Severity::Info), "hi");
        let left: String = format!("{:<5}", RenderConfig::DARK.render(&entry));
        let right: String = format!("{:.>5}", RenderConfig::DARK.render(&entry));
        let center: String = format!("{:^5}", RenderConfig::DARK.render(&entry));
        assert_eq!(left, "\x1b[94mhi\x1b[0m   ");
        assert_eq!(right, "...\x1b[94mhi\x1b[0m");
        assert_eq!(center, " \x1b[94mhi\x1b[0m  ");
    }
}
