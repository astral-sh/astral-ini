#![no_main]

#[path = "support/profile.rs"]
mod profile;

use astral_ini::Newlines;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let input = String::from_utf8_lossy(data);
    let string = input.replace("\r\n", "\n");
    let universal = string.replace('\r', "\n");
    for options in profile::all() {
        let normalized = match options.newlines {
            Newlines::LfOrCrLf => &string,
            Newlines::Universal => &universal,
        };
        let parsed = profile::snapshot(&input, options, &[]);
        assert_eq!(
            parsed,
            profile::snapshot(normalized, options, &[]),
            "{options:?}"
        );
        if let Some(error) = parsed.get("error") {
            let line = error["line"].as_u64().expect("error lines are unsigned") as usize;
            let lines = normalized.lines().count();
            assert!(
                (1..=lines).contains(&line),
                "{options:?}, line {line} of {lines}"
            );
        }
    }
});
