use crate::code::Code;
use crate::report::entry::Entry;
use crate::style::{RenderConfig, write_padded};
use std::fmt::{Debug, Display, Formatter};

/// A command-line report.
///
/// Comparisons and hashing ignore entry styling and use only the code and plain entry text.
///
/// `Debug` delegates to `Display`, and `Error` is a leaf error with no source.
///
/// # Display
///
/// ```text
/// severity[id]: message
/// entries
/// ```
#[must_use]
#[derive(Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
pub struct Report {
    code: Code,
    entries: Vec<Entry>,
}

impl From<Code> for Report {
    fn from(code: Code) -> Self {
        Self::new(code)
    }
}

impl Report {
    //! Construction

    /// Creates a report with no entries.
    pub const fn new(code: Code) -> Self {
        Self {
            code,
            entries: Vec::new(),
        }
    }
}

impl Report {
    //! Properties

    /// Gets the code.
    #[must_use]
    pub const fn code(&self) -> &Code {
        &self.code
    }

    /// Gets the entries.
    #[must_use]
    pub fn entries(&self) -> &[Entry] {
        self.entries.as_slice()
    }
}

impl Report {
    //! Entries

    /// Adds a non-empty `entry`.
    pub fn add_entry<E>(&mut self, entry: E)
    where
        E: Into<Entry>,
    {
        let entry: Entry = entry.into();
        if !entry.is_empty() {
            self.entries.push(entry);
        }
    }

    /// Adds a non-empty `entry`.
    pub fn with_entry<E>(mut self, entry: E) -> Self
    where
        E: Into<Entry>,
    {
        self.add_entry(entry);
        self
    }

    fn plain_width(&self) -> usize {
        let mut width: usize = self.code.plain_width();
        for entry in &self.entries {
            width += entry.plain_width();
        }
        width
    }

    fn write_unpadded(&self, f: &mut Formatter<'_>, config: RenderConfig) -> std::fmt::Result {
        self.code.write_unpadded(f, config)?;
        for entry in &self.entries {
            f.write_str("\n")?;
            entry.write_unpadded(f, config)?;
        }
        Ok(())
    }
}

#[cfg(test)]
impl crate::style::Render for Report {
    fn fmt_with(&self, f: &mut Formatter<'_>, config: RenderConfig) -> std::fmt::Result {
        write_padded(f, || self.plain_width(), |f| self.write_unpadded(f, config))
    }
}

impl Display for Report {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write_padded(
            f,
            || self.plain_width(),
            |f| self.write_unpadded(f, RenderConfig::current()),
        )
    }
}

impl Debug for Report {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(self, f)
    }
}

impl std::error::Error for Report {}

#[cfg(test)]
mod tests {
    use crate::style::RenderConfig;
    use crate::{Code, Entry, Properties, Report, Severity, Style};
    use std::error::Error;

    #[test]
    fn display_and_debug() {
        let code: Code = Code::error("E123", "the error message");
        let report: Report = Report::from(code).with_entry("entry");

        let dark: String = format!("{}", RenderConfig::DARK.render(&report));
        assert_eq!(
            dark,
            "\x1b[91merror[E123]: \x1b[0m\x1b[1mthe error message\x1b[0m\nentry"
        );
        assert_eq!(format!("{report:?}"), format!("{report}"));
        assert!(report.source().is_none());
    }

    #[test]
    fn skips_empty_entries() {
        let code: Code = Code::error("E001", "boom");
        let report: Report = Report::new(code.clone())
            .with_entry("")
            .with_entry(Properties::new())
            .with_entry(Entry::new());
        assert!(report.entries().is_empty());
        assert_eq!(report, Report::from(code));
        assert_eq!(
            format!("{}", RenderConfig::PLAIN.render(&report)),
            "error[E001]: boom"
        );
    }

    #[test]
    fn accessors_and_multi_entry() {
        let code: Code = Code::warning("W010", "deprecated");
        let mut report: Report = Report::new(code.clone());
        report.add_entry("first note");
        report.add_entry(Properties::new().with_property("use", "new_api"));
        assert_eq!(report.code(), &code);
        assert_eq!(report.entries().len(), 2);

        let plain: String = format!("{}", RenderConfig::PLAIN.render(&report));
        assert_eq!(
            plain,
            "warning[W010]: deprecated\nfirst note\n    use:  new_api"
        );
    }

    #[test]
    fn equality_ignores_entry_style() {
        let code: Code = Code::error("E001", "fail");
        let a: Report = Report::new(code.clone()).with_entry("note");
        let b: Report =
            Report::new(code).with_entry(Entry::styled(Style::severity(Severity::Info), "note"));
        assert_eq!(a, b);
    }

    #[test]
    fn display_padding() {
        let report: Report = Report::new(Code::info("I1", "ok"));
        let padded: String = format!("{:<15}", RenderConfig::DARK.render(&report));
        assert_eq!(padded, "\x1b[94minfo[I1]: \x1b[0m\x1b[1mok\x1b[0m   ");
    }
}
