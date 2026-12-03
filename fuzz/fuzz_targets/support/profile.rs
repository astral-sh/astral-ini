use astral_ini::{Delimiters, ErrorKind, Ini, Newlines, OptionNames, ParseOptions};
use serde_json::{Value, json};

pub(crate) fn all() -> impl Iterator<Item = ParseOptions> {
    [OptionNames::Lowercase, OptionNames::Preserve]
        .into_iter()
        .flat_map(|option_names| {
            [Delimiters::Equals, Delimiters::EqualsAndColon]
                .into_iter()
                .flat_map(move |delimiters| {
                    [Newlines::LfOrCrLf, Newlines::Universal].map(|newlines| ParseOptions {
                        option_names,
                        delimiters,
                        newlines,
                    })
                })
        })
}

pub(crate) fn snapshot(input: &str, options: ParseOptions, lookups: &[(&str, &str)]) -> Value {
    match Ini::parse_with(input, options) {
        Ok(ini) => {
            let defaults: Vec<_> = ini.defaults().iter().collect();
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
