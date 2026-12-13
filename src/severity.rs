use crate::style::{RenderConfig, Style, write_padded};
use std::fmt::{Display, Formatter};

/// The severity of a command-line report.
///
/// Variants are ordered from lowest to highest severity.
#[must_use]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub enum Severity {
    /// Information.
    Info,
    /// A warning.
    Warning,
    /// An error.
    Error,
}

impl Severity {
    //! Display

    /// Gets the label string.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }

    pub(crate) fn write_unpadded(
        self,
        f: &mut Formatter<'_>,
        config: RenderConfig,
    ) -> std::fmt::Result {
        config.write_styled(f, Style::severity(self), self.label())
    }
}

#[cfg(test)]
impl crate::style::Render for Severity {
    fn fmt_with(&self, f: &mut Formatter<'_>, config: RenderConfig) -> std::fmt::Result {
        write_padded(f, || self.label().len(), |f| self.write_unpadded(f, config))
    }
}

impl Display for Severity {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write_padded(
            f,
            || self.label().len(),
            |f| self.write_unpadded(f, RenderConfig::current()),
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::Severity;
    use crate::style::RenderConfig;

    #[test]
    fn ordering() {
        assert!(Severity::Info < Severity::Warning);
        assert!(Severity::Warning < Severity::Error);
        let mut levels: [Severity; 3] = [Severity::Error, Severity::Info, Severity::Warning];
        levels.sort();
        assert_eq!(levels, [Severity::Info, Severity::Warning, Severity::Error]);
    }

    #[test]
    fn display_dark() {
        let test_cases: &[(Severity, &str)] = &[
            (Severity::Error, "\x1b[91merror\x1b[0m"),
            (Severity::Warning, "\x1b[93mwarning\x1b[0m"),
            (Severity::Info, "\x1b[94minfo\x1b[0m"),
        ];
        for (severity, expected) in test_cases {
            let result: String = format!("{}", RenderConfig::DARK.render(severity));
            assert_eq!(result, *expected);
        }
    }

    #[test]
    fn display_light() {
        let test_cases: &[(Severity, &str)] = &[
            (Severity::Error, "\x1b[31merror\x1b[0m"),
            (Severity::Warning, "\x1b[33mwarning\x1b[0m"),
            (Severity::Info, "\x1b[34minfo\x1b[0m"),
        ];
        for (severity, expected) in test_cases {
            let result: String = format!("{}", RenderConfig::LIGHT.render(severity));
            assert_eq!(result, *expected);
        }
    }

    #[test]
    fn display_plain_and_padded() {
        let plain: String = format!("{}", RenderConfig::PLAIN.render(&Severity::Warning));
        assert_eq!(plain, "warning");

        let right: String = format!("{:>8}", RenderConfig::DARK.render(&Severity::Info));
        assert_eq!(right, "    \x1b[94minfo\x1b[0m");

        let left: String = format!("{:.<8}", RenderConfig::DARK.render(&Severity::Info));
        assert_eq!(left, "\x1b[94minfo\x1b[0m....");

        let center: String = format!("{:^8}", RenderConfig::DARK.render(&Severity::Info));
        assert_eq!(center, "  \x1b[94minfo\x1b[0m  ");
    }
}
