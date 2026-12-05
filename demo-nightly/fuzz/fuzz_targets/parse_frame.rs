//! Feeds random bytes to `parse_frame`: any panic is a bug.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = demo_nightly::parse_frame(data);
});
