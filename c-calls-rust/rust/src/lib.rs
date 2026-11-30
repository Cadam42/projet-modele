//! Rust functions exported to the C application. Header: `include/api_c.h`.

use std::ffi::c_char;

/// Return code of the exported functions.
#[repr(C)]
pub enum Status {
    Ok = 0,
    Err = -1,
}

/// # Safety
/// If `res` is not null, it must point to a valid, writable `int32_t`.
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

#[unsafe(no_mangle)]
pub extern "C" fn rust_hello() -> *const c_char {
    c"Hello, World!".as_ptr()
}
