// Tests d'intégration

use std::ffi::CStr;

use api_c::{Status, rust_add, rust_hello};

#[test]
fn addition_ok() {
    let mut r = 0;
    // SAFETY: `&mut r` est un pointeur valide et modifiable vers un i32.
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
fn addition_overflow() {
    let mut r = 0;
    // SAFETY: `&mut r` est un pointeur valide et modifiable vers un i32.
    let s = unsafe { rust_add(1, i32::MAX, &mut r) };
    assert!(matches!(s, Status::Err));
}

#[test]
fn addition_null_ptr() {
    // SAFETY: le contrat de rust_add autorise un pointeur null
    let s = unsafe { rust_add(1, 5, std::ptr::null_mut()) };
    assert!(matches!(s, Status::Err));
}
