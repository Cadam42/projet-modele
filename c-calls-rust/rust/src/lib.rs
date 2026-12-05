//! Rust functions exported to the C application. Header: `include/api_c.h`.

use std::ffi::c_char;

/// Return code of the exported functions.
#[repr(C)]
pub enum Status {
    /// Success: the result was written.
    Ok = 0,
    /// Failure: nothing was written.
    Err = -1,
}

/// Adds `a` and `b` and writes the sum into `*res`.
///
/// Returns [`Status::Err`] if `res` is null or if the sum overflows an `i32`.
///
/// # Safety
/// If `res` is not null, it must point to a valid, writable `int32_t`.
///
/// # Examples
///
/// ```
/// use api_c::{Status, rust_add};
///
/// let mut r = 0;
/// // SAFETY: `&mut r` is a valid, writable pointer to an i32.
/// let status = unsafe { rust_add(5, 2, &mut r) };
/// assert!(matches!(status, Status::Ok));
/// assert_eq!(r, 7);
///
/// // SAFETY: same pointer; the overflow is detected before anything is written.
/// let status = unsafe { rust_add(i32::MAX, 1, &mut r) };
/// assert!(matches!(status, Status::Err));
/// assert_eq!(r, 7);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_add(a: i32, b: i32, res: *mut i32) -> Status {
    if res.is_null() {
        return Status::Err;
    }
    match a.checked_add(b) {
        Some(r) => {
            // SAFETY: `res` is non-null (checked above); valid, aligned and
            // writable according to the `# Safety` contract of the function.
            unsafe { *res = r };
            Status::Ok
        }
        None => Status::Err,
    }
}

/// Returns a static, NUL-terminated greeting.
///
/// The string lives as long as the program: the C side must not free it.
///
/// # Examples
///
/// ```
/// use std::ffi::CStr;
///
/// // SAFETY: rust_hello returns a valid NUL-terminated string that is never freed.
/// let hello = unsafe { CStr::from_ptr(api_c::rust_hello()) };
/// assert_eq!(hello, c"Hello, World!");
/// ```
#[unsafe(no_mangle)]
pub extern "C" fn rust_hello() -> *const c_char {
    c"Hello, World!".as_ptr()
}
