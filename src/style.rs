use crate::Severity;
use std::env;
use std::fmt::{Alignment, Formatter, Write};
use std::io::IsTerminal;
use std::sync::LazyLock;

/// Text styling for report entries.
#[must_use]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug, Default)]
pub struct Style {
    severity: Option<Severity>,
    bold: bool,
}

impl Style {
    //! Construction

    /// Creates a plain style with no color or weight.
    pub const fn plain() -> Self {
        Self {
            severity: None,
            bold: false,
        }
    }

    /// Creates a bold style using the default foreground color.
    pub const fn bold() -> Self {
        Self {
            severity: None,
            bold: true,
        }
    }

    /// Creates a style colored for the given severity.
    pub const fn severity(severity: Severity) -> Self {
        Self {
            severity: Some(severity),
            bold: false,
        }
    }

    /// Returns this style with bold enabled.
    pub const fn with_bold(mut self) -> Self {
        self.bold = true;
        self
    }
}

impl Style {
    //! Properties

    /// Gets the severity level, if any.
    #[must_use]
    pub const fn severity_level(self) -> Option<Severity> {
        self.severity
    }

    /// Returns whether bold is enabled.
    #[must_use]
    pub const fn is_bold(self) -> bool {
        self.bold
    }

    /// Returns whether this style has no color or weight.
    #[must_use]
    pub const fn is_plain(self) -> bool {
        self.severity.is_none() && !self.bold
    }

    pub(crate) fn write_open(self, f: &mut Formatter<'_>, theme: Theme) -> std::fmt::Result {
        match (self.severity, self.bold) {
            (None, false) => Ok(()),
            (None, true) => f.write_str("\x1b[1m"),
            (Some(severity), false) => write!(f, "\x1b[{}m", theme.color_code(severity)),
            (Some(severity), true) => write!(f, "\x1b[1;{}m", theme.color_code(severity)),
        }
    }
}

/// Terminal background theme for ANSI color selection.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Theme {
    Dark,
    Light,
}

impl Theme {
    const fn color_code(self, severity: Severity) -> &'static str {
        match (self, severity) {
            (Self::Dark, Severity::Error) => "91",
            (Self::Dark, Severity::Warning) => "93",
            (Self::Dark, Severity::Info) => "94",
            (Self::Light, Severity::Error) => "31",
            (Self::Light, Severity::Warning) => "33",
            (Self::Light, Severity::Info) => "34",
        }
    }
}

/// Resolved color and theme settings for rendering.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct RenderConfig {
    pub color: bool,
    pub theme: Theme,
}

impl RenderConfig {
    #[cfg(test)]
    pub const PLAIN: Self = Self {
        color: false,
        theme: Theme::Dark,
    };

    #[cfg(test)]
    pub const DARK: Self = Self {
        color: true,
        theme: Theme::Dark,
    };

    #[cfg(test)]
    pub const LIGHT: Self = Self {
        color: true,
        theme: Theme::Light,
    };

    #[cfg(test)]
    pub fn render<T: Render + ?Sized>(self, value: &T) -> Rendered<'_, T> {
        Rendered(value, self)
    }

    pub fn current() -> Self {
        static CURRENT: LazyLock<RenderConfig> = LazyLock::new(RenderConfig::from_env);
        *CURRENT
    }

    fn from_env() -> Self {
        let clicolor_force: Option<String> = env::var("CLICOLOR_FORCE").ok();
        let no_color: Option<String> = env::var("NO_COLOR").ok();
        let clicolor: Option<String> = env::var("CLICOLOR").ok();
        let term: Option<String> = env::var("TERM").ok();
        let clerr_theme: Option<String> = env::var("CLERR_THEME").ok();
        let is_terminal: bool = std::io::stderr().is_terminal();

        Self::resolve(
            clicolor_force.as_deref(),
            no_color.as_deref(),
            clicolor.as_deref(),
            term.as_deref(),
            clerr_theme.as_deref(),
            is_terminal,
        )
    }

    pub(crate) fn resolve(
        clicolor_force: Option<&str>,
        no_color: Option<&str>,
        clicolor: Option<&str>,
        term: Option<&str>,
        clerr_theme: Option<&str>,
        is_terminal: bool,
    ) -> Self {
        let color: bool = if clicolor_force.is_some_and(|v| !v.is_empty() && v != "0") {
            true
        } else if no_color.is_some_and(|v| !v.is_empty())
            || clicolor == Some("0")
            || term.is_some_and(|v| v.eq_ignore_ascii_case("dumb"))
        {
            false
        } else {
            is_terminal
        };

        let theme: Theme = if clerr_theme.is_some_and(|v| v.eq_ignore_ascii_case("light")) {
            Theme::Light
        } else {
            Theme::Dark
        };

        Self { color, theme }
    }

    pub fn write_styled(self, f: &mut Formatter<'_>, style: Style, text: &str) -> std::fmt::Result {
        if text.is_empty() {
            return Ok(());
        }
        self.write_styled_with(f, style, |f| f.write_str(text))
    }

    pub fn write_styled_with<F>(
        self,
        f: &mut Formatter<'_>,
        style: Style,
        write_content: F,
    ) -> std::fmt::Result
    where
        F: FnOnce(&mut Formatter<'_>) -> std::fmt::Result,
    {
        if !self.color || style.is_plain() {
            return write_content(f);
        }
        style.write_open(f, self.theme)?;
        write_content(f)?;
        f.write_str("\x1b[0m")
    }
}

/// Writes content padded by plain display width.
pub(crate) fn write_padded<W, F>(
    f: &mut Formatter<'_>,
    plain_width: W,
    write_content: F,
) -> std::fmt::Result
where
    W: FnOnce() -> usize,
    F: FnOnce(&mut Formatter<'_>) -> std::fmt::Result,
{
    let Some(min_width) = f.width() else {
        return write_content(f);
    };
    let width: usize = plain_width();
    if width >= min_width {
        return write_content(f);
    }
    let padding: usize = min_width - width;
    let fill: char = f.fill();
    let (left, right): (usize, usize) = match f.align() {
        Some(Alignment::Right) => (padding, 0),
        Some(Alignment::Center) => (padding / 2, padding - padding / 2),
        Some(Alignment::Left) | None => (0, padding),
    };
    for _ in 0..left {
        f.write_char(fill)?;
    }
    write_content(f)?;
    for _ in 0..right {
        f.write_char(fill)?;
    }
    Ok(())
}

#[cfg(test)]
pub(crate) trait Render {
    fn fmt_with(&self, f: &mut Formatter<'_>, config: RenderConfig) -> std::fmt::Result;
}

#[cfg(test)]
pub(crate) struct Rendered<'a, T: ?Sized>(&'a T, RenderConfig);

#[cfg(test)]
impl<T: Render + ?Sized> std::fmt::Display for Rendered<'_, T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        self.0.fmt_with(f, self.1)
    }
}

#[cfg(test)]
mod tests {
    use crate::Severity;
    use crate::style::{RenderConfig, Style, Theme};

    #[test]
    fn resolve_tty_defaults() {
        assert_eq!(
            RenderConfig::resolve(None, None, None, None, None, true),
            RenderConfig::DARK
        );
        assert_eq!(
            RenderConfig::resolve(None, None, None, None, None, false),
            RenderConfig::PLAIN
        );
    }

    #[test]
    fn resolve_env_precedence() {
        // CLICOLOR_FORCE overrides NO_COLOR, CLICOLOR, TERM, and tty.
        assert!(
            RenderConfig::resolve(Some("1"), Some("1"), Some("0"), Some("dumb"), None, false).color
        );
        // CLICOLOR_FORCE=0 does not force color.
        assert!(!RenderConfig::resolve(Some("0"), None, None, None, None, false).color);
        // NO_COLOR disables color on a tty when non-empty.
        assert!(!RenderConfig::resolve(None, Some("1"), None, None, None, true).color);
        // Empty NO_COLOR does not disable color.
        assert!(RenderConfig::resolve(None, Some(""), None, None, None, true).color);
        // CLICOLOR=0 disables color on a tty.
        assert!(!RenderConfig::resolve(None, None, Some("0"), None, None, true).color);
        // TERM=dumb disables color on a tty.
        assert!(!RenderConfig::resolve(None, None, None, Some("dumb"), None, true).color);
    }

    #[test]
    fn resolve_theme() {
        assert_eq!(
            RenderConfig::resolve(None, None, None, None, Some("light"), true).theme,
            Theme::Light
        );
        assert_eq!(
            RenderConfig::resolve(None, None, None, None, Some("LIGHT"), true).theme,
            Theme::Light
        );
        assert_eq!(
            RenderConfig::resolve(None, None, None, None, Some("dark"), true).theme,
            Theme::Dark
        );
        assert_eq!(
            RenderConfig::resolve(None, None, None, None, Some("unknown"), true).theme,
            Theme::Dark
        );
    }

    #[test]
    fn style_properties() {
        let plain: Style = Style::plain();
        assert!(plain.is_plain());
        assert!(!plain.is_bold());
        assert_eq!(plain.severity_level(), None);

        let bold: Style = Style::bold();
        assert!(!bold.is_plain());
        assert!(bold.is_bold());
        assert_eq!(bold.severity_level(), None);

        let warn: Style = Style::severity(Severity::Warning).with_bold();
        assert!(!warn.is_plain());
        assert!(warn.is_bold());
        assert_eq!(warn.severity_level(), Some(Severity::Warning));
    }
}
