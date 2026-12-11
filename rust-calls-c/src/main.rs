//! Demo: computes the checksum of a frame with the C library.

// Kept minimal: `main` is not run by the tests, so its lines count as uncovered.
fn main() {
    println!("{}", rust_calls_c::report(&[0x01, 0x02, 0x03, 0xFF]));
}
