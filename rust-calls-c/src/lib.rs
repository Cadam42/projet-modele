//! Safe wrapper around the existing C library (`c/`).

unsafe extern "C" {
    /// See `c/sum.h`.
    fn hc_sum(data: *const u8, len: usize) -> u32;
}

/// Checksum of a frame: sum of the bytes, modulo 2^32.
///
/// # Examples
///
/// The example below is a doctest: `cargo test` compiles and runs it.
///
/// ```
/// assert_eq!(rust_calls_c::sum(&[0x01, 0x02, 0x03, 0xFF]), 261);
/// assert_eq!(rust_calls_c::sum(&[]), 0);
/// ```
pub fn sum(data: &[u8]) -> u32 {
    // SAFETY: `data.as_ptr()` is readable for `data.len()` bytes, and hc_sum only reads.
    unsafe { hc_sum(data.as_ptr(), data.len()) }
}

/// One-line report printed by the demo: the frame and its checksum.
pub fn report(frame: &[u8]) -> String {
    format!("sum of {frame:?} = {}", sum(frame))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sum_empty() {
        assert_eq!(sum(&[]), 0);
    }

    #[test]
    fn sum_simple() {
        assert_eq!(sum(&[1, 2, 3, 255]), 261);
    }

    #[test]
    fn sum_large() {
        assert_eq!(sum(&[255; 300]), 76_500);
    }

    #[test]
    fn report_shows_frame_and_sum() {
        assert_eq!(report(&[1, 2, 3, 255]), "sum of [1, 2, 3, 255] = 261");
    }
}
