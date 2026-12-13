use crate::Entry;
use crate::Severity::Info;
use crate::report::util;
use crate::style::{RenderConfig, Style, write_padded};
use std::borrow::Cow;
use std::fmt::{Display, Formatter};
use unicode_width::UnicodeWidthStr;

/// An entry with aligned key-value pairs.
///
/// # Display
///
/// ```text
///     file:      /etc/config.yml
///     expected:  utf-8
///     found:     binary
/// ```
#[must_use]
#[derive(Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug, Default)]
pub struct Properties {
    properties: Vec<(String, String)>,
}

impl Properties {
    //! Construction

    /// Creates an empty properties entry.
    pub const fn new() -> Self {
        Self {
            properties: Vec::new(),
        }
    }
}

impl Properties {
    //! Properties

    /// Gets the properties.
    #[must_use]
    pub fn properties(&self) -> &[(String, String)] {
        self.properties.as_slice()
    }

    /// Gets the number of properties.
    #[must_use]
    pub fn len(&self) -> usize {
        self.properties.len()
    }

    /// Returns whether there are no properties.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.properties.is_empty()
    }

    /// Adds a property.
    pub fn add_property<S0, S1>(&mut self, name: S0, value: S1)
    where
        S0: Into<String>,
        S1: Into<String>,
    {
        self.properties.push((name.into(), value.into()));
    }

    /// Adds a property.
    pub fn with_property<S0, S1>(mut self, name: S0, value: S1) -> Self
    where
        S0: Into<String>,
        S1: Into<String>,
    {
        self.add_property(name, value);
        self
    }

    fn max_name_width(&self) -> usize {
        self.properties
            .iter()
            .map(|(name, _)| util::sanitize_single_line(name).width())
            .max()
            .unwrap_or(0)
    }

    fn plain_width(&self) -> usize {
        if self.properties.is_empty() {
            return 0;
        }
        let max_width: usize = self.max_name_width();
        let value_indent: usize = 4 + max_width + 3;
        let mut total: usize = 0;
        for (_, value) in &self.properties {
            for line in util::split_lines(value) {
                total += value_indent + util::expand_line(line).width();
            }
        }
        total
    }

    fn write_unpadded(&self, f: &mut Formatter<'_>, config: RenderConfig) -> std::fmt::Result {
        if self.properties.is_empty() {
            return Ok(());
        }
        let max_width: usize = self.max_name_width();
        let value_indent: usize = 4 + max_width + 3;
        let key_style: Style = Style::severity(Info);
        let count: usize = self.properties.len();
        for (i, (name, value)) in self.properties.iter().enumerate() {
            let clean_name: Cow<'_, str> = util::sanitize_single_line(name);
            let padding: usize = max_width - clean_name.width() + 2;
            f.write_str("    ")?;
            config.write_styled_with(f, key_style, |f| {
                f.write_str(&clean_name)?;
                f.write_str(":")
            })?;
            util::write_repeat(f, ' ', padding)?;
            for (line_idx, line) in util::split_lines(value).enumerate() {
                if line_idx > 0 {
                    f.write_str("\n")?;
                    util::write_repeat(f, ' ', value_indent)?;
                }
                let expanded: Cow<'_, str> = util::expand_line(line);
                f.write_str(&expanded)?;
            }
            if i + 1 < count {
                f.write_str("\n")?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
impl crate::style::Render for Properties {
    fn fmt_with(&self, f: &mut Formatter<'_>, config: RenderConfig) -> std::fmt::Result {
        write_padded(f, || self.plain_width(), |f| self.write_unpadded(f, config))
    }
}

impl<S0, S1> Extend<(S0, S1)> for Properties
where
    S0: Into<String>,
    S1: Into<String>,
{
    fn extend<T: IntoIterator<Item = (S0, S1)>>(&mut self, iter: T) {
        for (name, value) in iter {
            self.add_property(name, value);
        }
    }
}

impl<S0, S1> FromIterator<(S0, S1)> for Properties
where
    S0: Into<String>,
    S1: Into<String>,
{
    fn from_iter<T: IntoIterator<Item = (S0, S1)>>(iter: T) -> Self {
        let mut props: Self = Self::new();
        props.extend(iter);
        props
    }
}

impl From<&Properties> for Entry {
    fn from(properties: &Properties) -> Entry {
        let items: &[(String, String)] = properties.properties.as_slice();
        if items.is_empty() {
            return Entry::new();
        }
        let max_width: usize = properties.max_name_width();
        let value_indent: usize = 4 + max_width + 3;
        let spaces: String = util::char_count(' ', value_indent);
        let key_style: Style = Style::severity(Info);
        let count: usize = items.len();
        let mut entry: Entry = Entry::with_capacity(count * (value_indent + 16), count * 2 + 1);
        for (i, (name, value)) in items.iter().enumerate() {
            let clean_name: Cow<'_, str> = util::sanitize_single_line(name);
            let padding: usize = max_width - clean_name.width() + 2;
            entry.push_plain("    ");
            entry.push(key_style, clean_name.as_ref());
            entry.push(key_style, ":");
            entry.push_plain(&spaces[..padding]);
            for (line_idx, line) in util::split_lines(value).enumerate() {
                if line_idx > 0 {
                    entry.push_plain("\n");
                    entry.push_plain(&spaces);
                }
                let expanded: Cow<'_, str> = util::expand_line(line);
                entry.push_plain(expanded.as_ref());
            }
            if i + 1 < count {
                entry.push_plain("\n");
            }
        }
        entry
    }
}

impl From<Properties> for Entry {
    fn from(props: Properties) -> Entry {
        Entry::from(&props)
    }
}

impl Display for Properties {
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
    use crate::{Entry, Properties};

    #[test]
    fn collection_helpers() {
        let mut props: Properties = [("a", "1"), ("b", "2")].into_iter().collect();
        assert_eq!(props.len(), 2);
        assert!(!props.is_empty());
        props.extend([("c", "3")]);
        assert_eq!(
            props.properties(),
            &[
                ("a".to_string(), "1".to_string()),
                ("b".to_string(), "2".to_string()),
                ("c".to_string(), "3".to_string()),
            ]
        );
        assert!(Properties::new().is_empty());
    }

    #[test]
    fn display_dark_and_plain() {
        let properties: Properties = Properties::new()
            .with_property("one", "two")
            .with_property("three", "four")
            .with_property("five", "six");

        let dark: String = format!("{}", RenderConfig::DARK.render(&properties));
        let expected_dark: &str = concat!(
            "    \x1b[94mone:\x1b[0m    two\n",
            "    \x1b[94mthree:\x1b[0m  four\n",
            "    \x1b[94mfive:\x1b[0m   six",
        );
        assert_eq!(dark, expected_dark);

        let entry: Entry = Entry::from(&properties);
        assert_eq!(
            format!("{}", RenderConfig::DARK.render(&entry)),
            expected_dark
        );
    }

    #[test]
    fn display_light_and_padded() {
        let properties: Properties = Properties::new().with_property("key", "value");
        let light: String = format!("{}", RenderConfig::LIGHT.render(&properties));
        assert_eq!(light, "    \x1b[34mkey:\x1b[0m  value");

        // Plain width is 4 + 3 + 1 + 2 + 5 = 15.
        let padded: String = format!("{:>17}", RenderConfig::LIGHT.render(&properties));
        assert_eq!(padded, "      \x1b[34mkey:\x1b[0m  value");
    }

    #[test]
    fn display_unicode() {
        let properties: Properties = Properties::new()
            .with_property("one", "two")
            .with_property("你好", "hello");
        let dark: String = format!("{}", RenderConfig::DARK.render(&properties));
        let expected: &str = concat!(
            "    \x1b[94mone:\x1b[0m   two\n",
            "    \x1b[94m你好:\x1b[0m  hello",
        );
        assert_eq!(dark, expected);
    }

    #[test]
    fn display_multiline_value_and_empty() {
        let empty: Properties = Properties::new();
        assert_eq!(format!("{}", RenderConfig::DARK.render(&empty)), "");
        assert!(Entry::from(&empty).is_empty());

        let props: Properties = Properties::new()
            .with_property("file", "/etc/config.yml")
            .with_property("cause", "first line\r\nsecond line");
        let plain: String = format!("{}", RenderConfig::PLAIN.render(&props));
        let expected: &str = concat!(
            "    file:   /etc/config.yml\n",
            "    cause:  first line\n",
            "            second line",
        );
        assert_eq!(plain, expected);
        assert_eq!(Entry::from(&props).as_str(), expected);
    }
}
