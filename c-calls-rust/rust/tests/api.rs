//! Integration tests: the exported functions called as the C application calls them.

use std::ffi::CStr;

use api_c::{Status, rust_add, rust_hello};

#[test]
fn add_ok() {
    let mut r = 0;
    // SAFETY: `&mut r` is a valid, writable pointer to an i32.
    let s = unsafe { rust_add(5, 2, &mut r) };
    assert!(matches!(s, Status::Ok));
    assert_eq!(r, 7);
}

#[test]
fn rust_hello_test() {
    let ptr = rust_hello();
    // SAFETY: return is a valid ascii c string
    let hello = unsafe { CStr::from_ptr(ptr) };
    assert_eq!(hello, c"Hello, World!");
}

#[test]
fn add_overflow() {
    let mut r = 0;
    // SAFETY: `&mut r` is a valid, writable pointer to an i32.
    let s = unsafe { rust_add(1, i32::MAX, &mut r) };
    assert!(matches!(s, Status::Err));
}

#[test]
fn add_null_ptr() {
    // SAFETY: the contract of rust_add allows a null pointer
    let s = unsafe { rust_add(1, 5, std::ptr::null_mut()) };
    assert!(matches!(s, Status::Err));
}
