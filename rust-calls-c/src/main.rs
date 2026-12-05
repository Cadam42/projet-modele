//! Demo: computes the checksum of a frame with the C library.

fn main() {
    let frame = [0x01u8, 0x02, 0x03, 0xFF];
    println!("sum of {frame:?} = {}", rust_calls_c::sum(&frame));
}
