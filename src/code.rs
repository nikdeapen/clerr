use crate::Severity;
use crate::Severity::{Error, Info, Warning};
use crate::style::{RenderConfig, Style, write_padded};
use std::fmt::{Display, Formatter};
use unicode_width::UnicodeWidthStr;

/// A command-line report code with a severity, identifier, and message.
///
/// An empty identifier omits `[id]`, and an empty message omits `: `.
///
/// # Display
///
/// ```text
/// severity[id]: message
/// ```
#[must_use]
#[derive(Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub struct Code {
    severity: Severity,
    id: String,
    message: String,
}

impl Code {
    //! Construction

    /// Creates a new command-line report code.
    pub fn new<S0, S1>(severity: Severity, id: S0, message: S1) -> Self
    where
        S0: Into<String>,
        S1: Into<String>,
    {
        Self {
            severity,
            id: id.into(),
            message: message.into(),
        }
    }

    /// Creates a new error code.
    pub fn error<S0, S1>(id: S0, message: S1) -> Self
    where
        S0: Into<String>,
        S1: Into<String>,
    {
        Self::new(Error, id, message)
    }

    /// Creates a new warning code.
    pub fn warning<S0, S1>(id: S0, message: S1) -> Self
    where
        S0: Into<String>,
        S1: Into<String>,
    {
        Self::new(Warning, id, message)
    }

    /// Creates a new info code.
    pub fn info<S0, S1>(id: S0, message: S1) -> Self
    where
        S0: Into<String>,
        S1: Into<String>,
    {
        Self::new(Info, id, message)
    }
}

impl Code {
    //! Properties

    /// Gets the severity.
    pub const fn severity(&self) -> Severity {
        self.severity
    }

    /// Gets the identifier.
    #[must_use]
    pub fn id(&self) -> &str {
        self.id.as_str()
    }

    /// Gets the message.
    #[must_use]
    pub fn message(&self) -> &str {
        self.message.as_str()
    }

    pub(crate) fn plain_width(&self) -> usize {
        let mut width: usize = self.severity.label().len();
        if !self.id.is_empty() {
            width += 2 + self.id.width();
        }
        if !self.message.is_empty() {
            width += 2 + self.message.width();
        }
        width
    }

    pub(crate) fn write_unpadded(
        &self,
        f: &mut Formatter<'_>,
        config: RenderConfig,
    ) -> std::fmt::Result {
        config.write_styled_with(f, Style::severity(self.severity), |f| {
            f.write_str(self.severity.label())?;
            if !self.id.is_empty() {
                f.write_str("[")?;
                f.write_str(&self.id)?;
                f.write_str("]")?;
            }
            if !self.message.is_empty() {
                f.write_str(": ")?;
            }
            Ok(())
        })?;
        config.write_styled(f, Style::bold(), &self.message)
    }
}

#[cfg(test)]
impl crate::style::Render for Code {
    fn fmt_with(&self, f: &mut Formatter<'_>, config: RenderConfig) -> std::fmt::Result {
        write_padded(f, || self.plain_width(), |f| self.write_unpadded(f, config))
    }
}

impl Display for Code {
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
    use crate::{Code, Severity};

    #[test]
    fn constructors_and_getters() {
        let err: Code = Code::error("E001", "not found");
        assert_eq!(err.severity(), Severity::Error);
        assert_eq!(err.id(), "E001");
        assert_eq!(err.message(), "not found");

        let warn: Code = Code::warning("W002", "unused");
        assert_eq!(warn.severity(), Severity::Warning);

        let info: Code = Code::info("I003", "note");
        assert_eq!(info.severity(), Severity::Info);
    }

    #[test]
    fn display_dark_and_light() {
        let code: Code = Code::error("E123", "the error message");
        assert_eq!(
            format!("{}", RenderConfig::DARK.render(&code)),
            "\x1b[91merror[E123]: \x1b[0m\x1b[1mthe error message\x1b[0m"
        );
        assert_eq!(
            format!("{}", RenderConfig::LIGHT.render(&code)),
            "\x1b[31merror[E123]: \x1b[0m\x1b[1mthe error message\x1b[0m"
        );
        assert_eq!(
            format!("{}", RenderConfig::PLAIN.render(&code)),
            "error[E123]: the error message"
        );
    }

    #[test]
    fn display_empty_fields() {
        let no_id: Code = Code::warning("", "missing id");
        assert_eq!(
            format!("{}", RenderConfig::DARK.render(&no_id)),
            "\x1b[93mwarning: \x1b[0m\x1b[1mmissing id\x1b[0m"
        );

        let no_msg: Code = Code::info("I001", "");
        assert_eq!(
            format!("{}", RenderConfig::DARK.render(&no_msg)),
            "\x1b[94minfo[I001]\x1b[0m"
        );

        let neither: Code = Code::error("", "");
        assert_eq!(
            format!("{}", RenderConfig::DARK.render(&neither)),
            "\x1b[91merror\x1b[0m"
        );
    }

    #[test]
    fn display_padding() {
        let code: Code = Code::info("I1", "ok");
        // Plain text is "info[I1]: ok" (width 12).
        let padded: String = format!("{:>14}", RenderConfig::DARK.render(&code));
        assert_eq!(padded, "  \x1b[94minfo[I1]: \x1b[0m\x1b[1mok\x1b[0m");
    }
}
