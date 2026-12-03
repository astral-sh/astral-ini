use std::borrow::Cow;
use std::{iter, mem};

use indexmap::IndexMap;
use rustc_hash::FxBuildHasher;

use crate::{Error, ErrorKind, unicode};

type Properties<'input> = IndexMap<Cow<'input, str>, Cow<'input, str>, FxBuildHasher>;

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

/// Parsing options for the supported Python INI dialects.
///
/// Section names are always case-sensitive. Only full-line `#` and `;` comments
/// are removed. Inline comment markers and interpolation syntax remain literal.
/// Valueless options and unnamed sections are rejected.
#[derive(Debug, Clone, Copy, Default)]
#[must_use]
pub struct Options {
    case_sensitive: bool,
    delimiters: Delimiters,
    universal_newlines: bool,
}

impl Options {
    /// Preserve option names instead of applying Python's Unicode lowercase transform.
    pub const fn case_sensitive(mut self, enabled: bool) -> Self {
        self.case_sensitive = enabled;
        self
    }

    /// Select the separators accepted between option names and values.
    pub const fn delimiters(mut self, delimiters: Delimiters) -> Self {
        self.delimiters = delimiters;
        self
    }

    /// Treat bare CR as a line ending in addition to LF and CRLF.
    pub const fn universal_newlines(mut self, enabled: bool) -> Self {
        self.universal_newlines = enabled;
        self
    }

    /// Parse UTF-8 text, splitting on LF and CRLF by default.
    ///
    /// Names and single-line values borrow the input when normalization is not
    /// required. Continuations are joined with `\n`.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] with a one-based line number for the conditions
    /// listed in [`ErrorKind`]. As in Python, a duplicate section or option
    /// takes precedence over an earlier [`ErrorKind::InvalidLine`].
    pub fn parse(self, input: &str) -> Result<Ini<'_>, Error> {
        if self.universal_newlines {
            self.parse_lines(UniversalLines { remaining: input })
        } else {
            self.parse_lines(input.lines())
        }
    }

    fn parse_lines<'input>(
        self,
        lines: impl Iterator<Item = &'input str>,
    ) -> Result<Ini<'input>, Error> {
        let mut ini = Ini {
            sections: IndexMap::default(),
            defaults: IndexMap::default(),
            case_sensitive: self.case_sensitive,
        };
        let mut section = None;
        let mut option = None;
        let mut indent = 0;
        let mut blanks = 0;
        let mut invalid = None;

        for (index, line) in lines.enumerate() {
            let line_number = index + 1;
            let value = line.trim_matches(whitespace);
            if value.starts_with(['#', ';']) {
                continue;
            }
            if value.is_empty() {
                if option.is_some() {
                    blanks += 1;
                }
                continue;
            }
            let current_indent = line.chars().take_while(|&c| whitespace(c)).count();
            if let (Some(section), Some(option)) = (section, option)
                && current_indent > indent
            {
                let properties = ini.properties_mut(section);
                let (_, previous) = properties
                    .get_index_mut(option)
                    .expect("the current option was inserted in this section");
                let previous = previous.to_mut();
                previous.reserve(blanks + 1 + value.len());
                previous.extend(iter::repeat_n('\n', blanks + 1));
                previous.push_str(value);
                blanks = 0;
                continue;
            }
            indent = current_indent;
            blanks = 0;
            if let Some(header) = value.strip_prefix('[')
                && let Some((name, _)) = header.rsplit_once(']')
                && !name.is_empty()
            {
                section = Some(if name == "DEFAULT" {
                    SectionIndex::Defaults
                } else {
                    let (index, replaced) = ini.sections.insert_full(name, IndexMap::default());
                    if replaced.is_some() {
                        return Err(Error::new(ErrorKind::DuplicateSection, line_number));
                    }
                    SectionIndex::Named(index)
                });
                option = None;
                continue;
            }
            let Some(section) = section else {
                return Err(Error::new(ErrorKind::MissingSection, line_number));
            };
            let delimiter = match self.delimiters {
                Delimiters::Equals => memchr::memchr(b'=', value.as_bytes()),
                Delimiters::EqualsAndColon => memchr::memchr2(b'=', b':', value.as_bytes()),
            };
            let Some(delimiter) = delimiter else {
                invalid.get_or_insert(Error::new(ErrorKind::InvalidLine, line_number));
                continue;
            };
            let name = value[..delimiter].trim_end_matches(whitespace);
            let has_name = !name.is_empty();
            if !has_name {
                // Python still records the empty name for duplicate detection.
                invalid.get_or_insert(Error::new(ErrorKind::InvalidLine, line_number));
            }
            let name = normalize(name, self.case_sensitive);
            let value = value[delimiter + 1..].trim_start_matches(whitespace);
            let properties = ini.properties_mut(section);
            let (index, replaced) = properties.insert_full(name, Cow::Borrowed(value));
            if replaced.is_some() {
                return Err(Error::new(ErrorKind::DuplicateOption, line_number));
            }
            option = has_name.then_some(index);
        }
        if let Some(error) = invalid {
            return Err(error);
        }
        Ok(ini)
    }
}

/// An immutable INI document whose strings borrow the input where possible.
#[derive(Debug, Clone)]
pub struct Ini<'input> {
    sections: IndexMap<&'input str, Properties<'input>, FxBuildHasher>,
    defaults: Properties<'input>,
    case_sensitive: bool,
}

impl<'input> Ini<'input> {
    /// Parse with Python's default delimiters and case-insensitive option names.
    /// Lines end at LF or CRLF. See [`Options::parse`] for borrowing and
    /// [`Options::universal_newlines`] to also split at bare CR.
    ///
    /// # Errors
    ///
    /// See [`Options::parse`] for error conditions and precedence.
    pub fn parse(input: &'input str) -> Result<Self, Error> {
        Options::default().parse(input)
    }

    /// Return sections in input order, excluding `DEFAULT`.
    pub fn sections(&self) -> impl Iterator<Item = (&'input str, Section<'_, 'input>)> {
        self.sections
            .iter()
            .map(|(&name, properties)| (name, self.view(properties)))
    }

    /// Return explicitly defined defaults in input order.
    pub fn defaults(&self) -> impl Iterator<Item = (&str, &str)> {
        self.defaults
            .iter()
            .map(|(name, value)| (name.as_ref(), value.as_ref()))
    }

    /// Return a section, including its inherited defaults. `DEFAULT` is always present.
    #[must_use]
    pub fn section(&self, name: &str) -> Option<Section<'_, 'input>> {
        let properties = if name == "DEFAULT" {
            &self.defaults
        } else {
            self.sections.get(name)?
        };
        Some(self.view(properties))
    }

    /// Look up a value, falling back to `DEFAULT` only when the section exists.
    #[must_use]
    pub fn get(&self, section: &str, name: &str) -> Option<&str> {
        self.section(section)?.get(name)
    }

    fn view<'ini>(&'ini self, properties: &'ini Properties<'input>) -> Section<'ini, 'input> {
        Section {
            properties,
            defaults: &self.defaults,
            case_sensitive: self.case_sensitive,
        }
    }

    fn properties_mut(&mut self, section: SectionIndex) -> &mut Properties<'input> {
        match section {
            SectionIndex::Defaults => &mut self.defaults,
            SectionIndex::Named(index) => {
                let (_, properties) = self
                    .sections
                    .get_index_mut(index)
                    .expect("sections are never removed during parsing");
                properties
            }
        }
    }
}

/// A section with read-only access to its own and inherited options.
#[derive(Debug, Clone, Copy)]
pub struct Section<'ini, 'input> {
    properties: &'ini Properties<'input>,
    defaults: &'ini Properties<'input>,
    case_sensitive: bool,
}

impl<'ini> Section<'ini, '_> {
    /// Look up an option using the document's case sensitivity, including defaults.
    ///
    /// Lookup preserves surrounding whitespace. Case-insensitive lookups use
    /// Python's lowercase transform, which keeps `ß` and `ss` distinct.
    #[must_use]
    pub fn get(self, name: &str) -> Option<&'ini str> {
        let name = normalize(name, self.case_sensitive);
        self.properties
            .get(name.as_ref())
            .or_else(|| self.defaults.get(name.as_ref()))
            .map(Cow::as_ref)
    }

    /// Iterate local options first, then inherited defaults not overridden locally.
    /// Each group retains input order, matching Python's section proxy.
    pub fn iter(self) -> impl Iterator<Item = (&'ini str, &'ini str)> {
        let inherited = self
            .defaults
            .iter()
            .filter(move |(name, _)| !self.properties.contains_key(name.as_ref()));
        self.properties
            .iter()
            .chain(inherited)
            .map(|(name, value)| (name.as_ref(), value.as_ref()))
    }
}

#[derive(Clone, Copy)]
enum SectionIndex {
    Defaults,
    Named(usize),
}

/// Python's `str.isspace()` also includes the ASCII information separators.
fn whitespace(c: char) -> bool {
    c.is_whitespace() || matches!(c, '\u{1c}'..='\u{1f}')
}

/// Apply Python's option-name transform, borrowing names that remain unchanged.
fn normalize(name: &str, case_sensitive: bool) -> Cow<'_, str> {
    if case_sensitive || (name.is_ascii() && !name.bytes().any(|b| b.is_ascii_uppercase())) {
        return Cow::Borrowed(name);
    }
    let lower = unicode::lowercase(name);
    if lower == name {
        Cow::Borrowed(name)
    } else {
        Cow::Owned(lower)
    }
}

/// File-style universal newlines without treating other Unicode whitespace as a line break.
struct UniversalLines<'input> {
    remaining: &'input str,
}

impl<'input> Iterator for UniversalLines<'input> {
    type Item = &'input str;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining.is_empty() {
            return None;
        }
        let bytes = self.remaining.as_bytes();
        let Some(end) = memchr::memchr2(b'\r', b'\n', bytes) else {
            return Some(mem::take(&mut self.remaining));
        };
        let line = &self.remaining[..end];
        let crlf = bytes[end] == b'\r' && bytes.get(end + 1) == Some(&b'\n');
        self.remaining = &self.remaining[end + 1 + usize::from(crlf)..];
        Some(line)
    }
}
