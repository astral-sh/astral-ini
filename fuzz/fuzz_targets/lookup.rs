#![no_main]

#[path = "support/profile.rs"]
#[expect(dead_code, reason = "Lookup checks do not use JSON snapshots.")]
mod profile;

use astral_ini::{Ini, OptionNames};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let input = String::from_utf8_lossy(data);
    for options in profile::all() {
        let Ok(ini) = Ini::parse_with(&input, options) else {
            continue;
        };
        for (name, section) in ini.sections() {
            let found = ini.section(name).expect("enumerated section exists");
            assert_eq!(
                section.iter().collect::<Vec<_>>(),
                found.iter().collect::<Vec<_>>(),
                "{options:?}, section {name:?}"
            );
            for (key, value) in section.iter() {
                assert_eq!(
                    section.get(key),
                    Some(value),
                    "{options:?}, {name:?}/{key:?}"
                );
                assert_eq!(
                    ini.get(name, key),
                    Some(value),
                    "{options:?}, {name:?}/{key:?}"
                );
                if options.option_names == OptionNames::Lowercase {
                    let alternate = key.to_ascii_uppercase();
                    assert_eq!(
                        section.get(&alternate),
                        Some(value),
                        "{options:?}, {name:?}/{alternate:?}"
                    );
                }
            }
        }
        for (key, value) in ini.defaults() {
            assert_eq!(ini.get("DEFAULT", key), Some(value), "{options:?}, {key:?}");
        }
    }
});
