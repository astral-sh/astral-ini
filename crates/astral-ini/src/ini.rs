use std::borrow::Cow;

use indexmap::IndexMap;
use indexmap::map::Entry;
use rustc_hash::FxBuildHasher;

use crate::lines::Lines;
use crate::{Error, ErrorKind, OptionNames, ParseOptions};

type Properties<'input> = IndexMap<Cow<'input, str>, Cow<'input, str>, FxBuildHasher>;

/// An immutable INI document whose strings borrow the input where possible.
#[derive(Debug, Clone)]
pub struct Ini<'input> {
    sections: IndexMap<&'input str, Properties<'input>, FxBuildHasher>,
    defaults: Properties<'input>,
    option_names: OptionNames,
}

impl<'input> Ini<'input> {
    /// Parse with Python's default delimiters, case-insensitive option names, and
    /// LF or CRLF line endings.
    ///
    /// # Errors
    ///
    /// See [`Self::parse_with`] for error conditions and precedence.
    pub fn parse(input: &'input str) -> Result<Self, Error> {
        Self::parse_with(input, ParseOptions::default())
    }

    /// Parse UTF-8 text with the given settings.
    ///
    /// Single-line values and names that require no normalization borrow the
    /// input. Continuations are joined with `\n`. Only full-line `#` and `;`
    /// comments are removed. Inline comment markers and interpolation syntax
    /// remain literal. Valueless options and unnamed sections are rejected.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] with a one-based line number for the conditions
    /// listed in [`ErrorKind`]. As in Python, a duplicate section or option
    /// takes precedence over an earlier [`ErrorKind::InvalidLine`].
    pub fn parse_with(input: &'input str, options: ParseOptions) -> Result<Self, Error> {
        let mut ini = Self {
            sections: IndexMap::default(),
            defaults: Properties::default(),
            option_names: options.option_names,
        };
        let mut lines = Lines::new(input, options.newlines);
        let Some(first) = lines.next() else {
            return Ok(ini);
        };
        let Some(name) = first.section_name() else {
            return Err(Error::new(ErrorKind::MissingSection, first.number));
        };
        let mut section = ini.start_section(name, first.number)?;
        let mut current_value: Option<&mut Cow<'input, str>> = None;
        let mut indent = 0;
        let mut first_invalid_line = None;

        for line in lines {
            if let Some(value) = &mut current_value
                && line.indent > indent
            {
                line.append_to(value.to_mut());
                continue;
            }
            indent = line.indent;
            if let Some(name) = line.section_name() {
                section = ini.start_section(name, line.number)?;
                current_value = None;
                continue;
            }
            let Some((name, value)) = line.split_option(options.delimiters) else {
                // Python keeps the preceding option active at the new indentation.
                first_invalid_line.get_or_insert(line.number);
                continue;
            };
            let has_name = !name.is_empty();
            if !has_name {
                // Python still records the empty name for duplicate detection.
                first_invalid_line.get_or_insert(line.number);
            }
            let name = options.option_names.normalize(name);
            let Entry::Vacant(entry) = section.entry(name) else {
                return Err(Error::new(ErrorKind::DuplicateOption, line.number));
            };
            let value = entry.insert(Cow::Borrowed(value));
            current_value = has_name.then_some(value);
        }
        if let Some(line) = first_invalid_line {
            return Err(Error::new(ErrorKind::InvalidLine, line));
        }
        Ok(ini)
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
            option_names: self.option_names,
        }
    }

    fn start_section(
        &mut self,
        name: &'input str,
        line: usize,
    ) -> Result<&mut Properties<'input>, Error> {
        if name == "DEFAULT" {
            return Ok(&mut self.defaults);
        }
        let Entry::Vacant(entry) = self.sections.entry(name) else {
            return Err(Error::new(ErrorKind::DuplicateSection, line));
        };
        Ok(entry.insert(Properties::default()))
    }
}

/// A section with read-only access to its own and inherited options.
#[derive(Debug, Clone, Copy)]
pub struct Section<'ini, 'input> {
    properties: &'ini Properties<'input>,
    defaults: &'ini Properties<'input>,
    option_names: OptionNames,
}

impl<'ini> Section<'ini, '_> {
    /// Look up an option using the document's case sensitivity, including defaults.
    ///
    /// Lookup preserves surrounding whitespace. Case-insensitive lookups use
    /// Python's lowercase transform, which keeps `ß` and `ss` distinct.
    #[must_use]
    pub fn get(self, name: &str) -> Option<&'ini str> {
        let name = self.option_names.normalize(name);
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
