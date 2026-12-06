//! Two bugs that `cargo test` does not see, for the nightly tools demo (see `DEMO.md`).
//!
//! - [`read_word`]: undefined behavior in `unsafe` code, found by Miri.
//! - [`parse_frame`]: a panic on a malformed frame, found by cargo-fuzz.

/// Reads the little-endian 32-bit word that starts at `offset` in `frame`.
///
/// Returns `None` if the frame is too short.
pub fn read_word(frame: &[u8], offset: usize) -> Option<u32> {
    let end = offset.checked_add(4)?;
    if end > frame.len() {
        return None;
    }
    let ptr = frame.as_ptr().wrapping_add(offset).cast::<u32>();
    // SAFETY: `offset..offset + 4` is inside `frame` (checked above).
    Some(u32::from_le(unsafe { ptr.read() }))
    // Fix (Miri): `read` needs a 4-byte aligned pointer. Without `unsafe`, after `let end`:
    //     let bytes = frame.get(offset..end)?;
    //     Some(u32::from_le_bytes(bytes.try_into().ok()?))
    // Or keep the `unsafe` block and call `ptr.read_unaligned()`.
}

/// A decoded frame.
#[derive(Debug, PartialEq, Eq)]
pub struct Frame<'a> {
    /// Identifies the data carried by the frame.
    pub label: u8,
    /// The bytes that follow the header.
    pub payload: &'a [u8],
}

/// Decodes a frame `[label, length, payload of length bytes]`.
///
/// Returns `None` if the frame is too short for its header.
pub fn parse_frame(data: &[u8]) -> Option<Frame<'_>> {
    let (&label, rest) = data.split_first()?;
    let (&length, rest) = rest.split_first()?;
    Some(Frame {
        label,
        payload: &rest[..usize::from(length)],
        // Fix (fuzz): `payload: rest.get(..usize::from(length))?,` returns `None` instead of panicking.
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_word_at_every_offset() {
        let frame = [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07];
        assert_eq!(read_word(&frame, 0), Some(0x0403_0201));
        assert_eq!(read_word(&frame, 1), Some(0x0504_0302));
        assert_eq!(read_word(&frame, 2), Some(0x0605_0403));
        assert_eq!(read_word(&frame, 3), Some(0x0706_0504));
    }

    #[test]
    fn read_word_too_short() {
        assert_eq!(read_word(&[1, 2, 3], 0), None);
        assert_eq!(read_word(&[1, 2, 3, 4], 1), None);
        assert_eq!(read_word(&[1, 2, 3, 4], usize::MAX), None);
    }

    #[test]
    fn parse_valid_frame() {
        let frame = parse_frame(&[0x2A, 2, 0xAB, 0xCD]);
        assert_eq!(
            frame,
            Some(Frame {
                label: 0x2A,
                payload: &[0xAB, 0xCD]
            })
        );
    }

    #[test]
    fn parse_too_short() {
        assert_eq!(parse_frame(&[]), None);
        assert_eq!(parse_frame(&[0x2A]), None);
    }
}
