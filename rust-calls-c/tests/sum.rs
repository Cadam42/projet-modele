//! Integration tests: the crate seen from outside, through its public API only.

#[test]
fn reference_frame() {
    assert_eq!(rust_calls_c::sum(&[0x01, 0x02, 0x03, 0xFF]), 261);
}
