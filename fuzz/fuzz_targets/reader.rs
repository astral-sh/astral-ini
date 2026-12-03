#![no_main]

#[path = "support/profile.rs"]
mod profile;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let input = String::from_utf8_lossy(data);
    let string = input.replace("\r\n", "\n");
    let universal = string.replace('\r', "\n");
    for profile in profile::all() {
        let normalized = if profile.universal_newlines {
            &universal
        } else {
            &string
        };
        let parsed = profile.snapshot(&input, &[]);
        assert_eq!(parsed, profile.snapshot(normalized, &[]), "{profile:?}");
        if let Some(error) = parsed.get("error") {
            let line = error["line"].as_u64().expect("error lines are unsigned") as usize;
            let lines = normalized.lines().count();
            assert!(
                (1..=lines).contains(&line),
                "{profile:?}, line {line} of {lines}"
            );
        }
    }
});
