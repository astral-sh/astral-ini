#![no_main]

mod support;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let input = String::from_utf8_lossy(data);
    let string = input.replace("\r\n", "\n");
    let universal = string.replace('\r', "\n");
    for (_, _, universal_newlines, options) in support::profiles() {
        let normalized = if universal_newlines {
            &universal
        } else {
            &string
        };
        let parsed = support::snapshot(&input, options, &[]);
        assert_eq!(parsed, support::snapshot(normalized, options, &[]));
        if let Some(error) = parsed.get("error") {
            let line = error["line"].as_u64().unwrap() as usize;
            assert!((1..=normalized.lines().count()).contains(&line));
        }
    }
});
