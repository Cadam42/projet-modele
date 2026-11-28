//! Fonctions Rust exportées pour l'application C. Header : `include/api_c.h`.

use std::ffi::c_char;

/// Code de retour des fonctions exportées.
#[repr(C)]
pub enum Status {
    Ok = 0,
    Err = -1,
}

/// # Safety
/// Si `res` n'est pas nul, il doit pointer sur un `int32_t` valide et modifiable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_add(a: i32, b: i32, res: *mut i32) -> Status {
    if res.is_null() {
        return Status::Err;
    }
    match a.checked_add(b) {
        Some(r) => {
            // SAFETY: `res` est non nul (vérifié plus haut) ; valide, aligné et
            // modifiable d'après le contrat `# Safety` de la fonction.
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
