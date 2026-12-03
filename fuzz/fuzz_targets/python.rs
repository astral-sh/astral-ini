#![no_main]

#[path = "support/oracle.rs"]
mod oracle;
#[path = "support/profile.rs"]
mod profile;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    oracle::compare(&String::from_utf8_lossy(data), &[]);
});
