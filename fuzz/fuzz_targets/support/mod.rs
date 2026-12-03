use astral_ini::{Delimiters, ErrorKind, Options};
use serde_json::{Value, json};

pub(crate) fn profiles() -> impl Iterator<Item = (bool, &'static str, bool, Options)> {
    [false, true].into_iter().flat_map(|case_sensitive| {
        [
            ("=", Delimiters::Equals),
            ("=:", Delimiters::EqualsAndColon),
        ]
        .into_iter()
        .flat_map(move |(name, delimiters)| {
            let options = Options::default()
                .case_sensitive(case_sensitive)
                .delimiters(delimiters);
            [false, true].map(|universal_newlines| {
                (
                    case_sensitive,
                    name,
                    universal_newlines,
                    options.universal_newlines(universal_newlines),
                )
            })
        })
    })
}

pub(crate) fn snapshot(input: &str, options: Options, lookups: &[(&str, &str)]) -> Value {
    match options.parse(input) {
        Ok(ini) => json!({
            "defaults": ini.defaults().collect::<Vec<_>>(),
            "sections": ini.sections().map(|(name, section)| {
                (name, section.iter().collect::<Vec<_>>())
            }).collect::<Vec<_>>(),
            "lookups": lookups.iter().map(|&(section, name)| ini.get(section, name)).collect::<Vec<_>>(),
        }),
        Err(error) => json!({
            "error": {
                "kind": match error.kind() {
                    ErrorKind::MissingSection => "MissingSection",
                    ErrorKind::DuplicateSection => "DuplicateSection",
                    ErrorKind::DuplicateOption => "DuplicateOption",
                    ErrorKind::InvalidLine => "InvalidLine",
                    kind => panic!("no Python error category for {kind:?}"),
                },
                "line": error.line(),
            }
        }),
    }
}
