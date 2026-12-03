#![no_main]

#[path = "support/profile.rs"]
#[expect(dead_code, reason = "Lookup checks do not use JSON snapshots.")]
mod profile;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let input = String::from_utf8_lossy(data);
    for profile in profile::all() {
        let Ok(ini) = profile.options().parse(&input) else {
            continue;
        };
        for (name, section) in ini.sections() {
            let found = ini.section(name).expect("enumerated section exists");
            assert_eq!(
                section.iter().collect::<Vec<_>>(),
                found.iter().collect::<Vec<_>>(),
                "{profile:?}, section {name:?}"
            );
            for (key, value) in section.iter() {
                assert_eq!(
                    section.get(key),
                    Some(value),
                    "{profile:?}, {name:?}/{key:?}"
                );
                assert_eq!(
                    ini.get(name, key),
                    Some(value),
                    "{profile:?}, {name:?}/{key:?}"
                );
                if !profile.case_sensitive {
                    let alternate = key.to_ascii_uppercase();
                    assert_eq!(
                        section.get(&alternate),
                        Some(value),
                        "{profile:?}, {name:?}/{alternate:?}"
                    );
                }
            }
        }
        for (key, value) in ini.defaults() {
            assert_eq!(ini.get("DEFAULT", key), Some(value), "{profile:?}, {key:?}");
        }
    }
});
