use std::borrow::Cow;

use indexmap::IndexMap;
use indexmap::map::Entry;
use rustc_hash::FxBuildHasher;

use crate::lines::Lines;
use crate::section::Properties;
use crate::{DefaultSection, Error, ErrorKind, OptionNames, ParseOptions, Section};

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
    /// listed in [`ErrorKind`]. Duplicate sections, duplicate options, and
    /// forbidden `[DEFAULT]` headers take precedence over an earlier
    /// [`ErrorKind::InvalidLine`].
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
        let mut section = ini.start_section(name, first.number, options.default_section)?;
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
                section = ini.start_section(name, line.number, options.default_section)?;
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
    #[must_use]
    pub fn sections(
        &self,
    ) -> impl ExactSizeIterator<Item = (&'input str, Section<'_>)> + DoubleEndedIterator {
        self.sections
            .iter()
            .map(|(&name, properties)| (name, self.view(properties)))
    }

    /// Return the `DEFAULT` section. It is empty if the input defines no defaults.
    pub fn defaults(&self) -> Section<'_> {
        Section::new(&self.defaults, None, self.option_names)
    }

    /// Return a section, including inherited defaults. `DEFAULT` is always present.
    #[must_use]
    pub fn section(&self, name: &str) -> Option<Section<'_>> {
        if name == "DEFAULT" {
            Some(self.defaults())
        } else {
            self.sections
                .get(name)
                .map(|properties| self.view(properties))
        }
    }

    /// Look up a value, falling back to `DEFAULT` only when the section exists.
    #[must_use]
    pub fn get(&self, section: &str, name: &str) -> Option<&str> {
        self.section(section)?.get(name)
    }

    fn view<'ini>(&'ini self, properties: &'ini Properties<'input>) -> Section<'ini> {
        Section::new(properties, Some(&self.defaults), self.option_names)
    }

    fn start_section(
        &mut self,
        name: &'input str,
        line: usize,
        default_section: DefaultSection,
    ) -> Result<&mut Properties<'input>, Error> {
        if name == "DEFAULT" {
            return match default_section {
                DefaultSection::Inherit => Ok(&mut self.defaults),
                DefaultSection::Reject => Err(Error::new(ErrorKind::ForbiddenDefaultSection, line)),
            };
        }
        let Entry::Vacant(entry) = self.sections.entry(name) else {
            return Err(Error::new(ErrorKind::DuplicateSection, line));
        };
        Ok(entry.insert(Properties::default()))
    }
}
