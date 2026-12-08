use std::borrow::Cow;

use crate::unicode;

/// How option names are stored, compared for duplicates, and looked up.
///
/// Section names are always case-sensitive.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[expect(
    clippy::exhaustive_enums,
    reason = "Names are either lowercased or preserved."
)]
pub enum OptionNames {
    /// Apply CPython 3.12's Unicode lowercase transform. This keeps `ß` and `ss` distinct.
    #[default]
    Lowercase,
    /// Keep the original spelling and require an exact match.
    Preserve,
}

impl OptionNames {
    pub(crate) fn normalize(self, name: &str) -> Cow<'_, str> {
        match self {
            Self::Lowercase => unicode::lowercase(name),
            Self::Preserve => Cow::Borrowed(name),
        }
    }
}

/// Delimiters accepted between an option name and its value.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[expect(
    clippy::exhaustive_enums,
    reason = "Only the colon delimiter is optional."
)]
pub enum Delimiters {
    /// Accept `=` only, as required by `entry_points.txt`.
    Equals,
    /// Split at the first `=` or `:`.
    #[default]
    EqualsAndColon,
}

/// Line endings accepted in the input.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[expect(clippy::exhaustive_enums, reason = "Only bare CR is optional.")]
pub enum Newlines {
    /// Split at LF and CRLF, as in Python's `ConfigParser.read_string`.
    #[default]
    LfOrCrLf,
    /// Also split at bare CR, as when Python opens a text file with universal newlines.
    Universal,
}

/// How to handle an explicit `[DEFAULT]` section.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[expect(
    clippy::exhaustive_enums,
    reason = "The parser either inherits defaults or rejects the header."
)]
pub enum DefaultSection {
    /// Inherit options from `[DEFAULT]` in every named section.
    #[default]
    Inherit,
    /// Reject the `[DEFAULT]` header, even if the section is empty.
    Reject,
}

/// Settings for [`Ini::parse_with`](crate::Ini::parse_with).
///
/// The defaults match [`Ini::parse`](crate::Ini::parse). All combinations are valid.
///
/// ```
/// use astral_ini::{Ini, Newlines, ParseOptions};
///
/// let options = ParseOptions {
///     newlines: Newlines::Universal,
///     ..ParseOptions::default()
/// };
/// let ini = Ini::parse_with("[metadata]\rname = example\r", options)?;
/// assert_eq!(ini.get("metadata", "name"), Some("example"));
/// # Ok::<(), astral_ini::Error>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[must_use]
#[expect(
    clippy::exhaustive_structs,
    reason = "Callers override individual settings with struct update syntax."
)]
pub struct ParseOptions {
    /// How to normalize option names when parsing and looking up values.
    pub option_names: OptionNames,
    /// Which characters separate an option name from its value.
    pub delimiters: Delimiters,
    /// Which characters end a line.
    pub newlines: Newlines,
    /// Whether to inherit options from `[DEFAULT]` or reject the header.
    pub default_section: DefaultSection,
}

impl ParseOptions {
    /// Preserve entry point names, split options only at `=`, and reject
    /// `[DEFAULT]` in `entry_points.txt`.
    pub const ENTRY_POINTS: Self = Self {
        option_names: OptionNames::Preserve,
        delimiters: Delimiters::Equals,
        newlines: Newlines::LfOrCrLf,
        default_section: DefaultSection::Reject,
    };
}
