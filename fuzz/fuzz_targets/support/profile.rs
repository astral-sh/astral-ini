use astral_ini::{Delimiters, ErrorKind, Options};
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy)]
pub(crate) struct Profile {
    pub(crate) case_sensitive: bool,
    pub(crate) delimiters: Delimiters,
    pub(crate) universal_newlines: bool,
}

pub(crate) fn all() -> impl Iterator<Item = Profile> {
    [false, true].into_iter().flat_map(|case_sensitive| {
        [Delimiters::Equals, Delimiters::EqualsAndColon]
            .into_iter()
            .flat_map(move |delimiters| {
                [false, true].map(|universal_newlines| Profile {
                    case_sensitive,
                    delimiters,
                    universal_newlines,
                })
            })
    })
}

impl Profile {
    pub(crate) fn options(self) -> Options {
        Options::default()
            .case_sensitive(self.case_sensitive)
            .delimiters(self.delimiters)
            .universal_newlines(self.universal_newlines)
    }

    pub(crate) fn snapshot(self, input: &str, lookups: &[(&str, &str)]) -> Value {
        match self.options().parse(input) {
            Ok(ini) => {
                let defaults: Vec<_> = ini.defaults().collect();
                let sections: Vec<_> = ini
                    .sections()
                    .map(|(name, section)| (name, section.iter().collect::<Vec<_>>()))
                    .collect();
                let lookups: Vec<_> = lookups
                    .iter()
                    .map(|&(section, name)| ini.get(section, name))
                    .collect();
                json!({"defaults": defaults, "sections": sections, "lookups": lookups})
            }
            Err(error) => {
                let kind = match error.kind() {
                    ErrorKind::MissingSection => "MissingSection",
                    ErrorKind::DuplicateSection => "DuplicateSection",
                    ErrorKind::DuplicateOption => "DuplicateOption",
                    ErrorKind::InvalidLine => "InvalidLine",
                    kind => panic!("no Python error category for {kind:?}"),
                };
                json!({"error": {"kind": kind, "line": error.line()}})
            }
        }
    }
}
