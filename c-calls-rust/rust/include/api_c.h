/* C interface of the Rust module (rust/src/lib.rs). Written by hand:
   any change to a signature on the Rust side must be reflected here. */
#pragma once
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Return code (enum Status on the Rust side). */
typedef enum Status {
    Status_Ok = 0,
    Status_Err = -1,
} Status;

/* Adds a and b into *res. Returns Status_Err if res is NULL or on overflow.
   res must point to a valid, writable int32_t (or be NULL). */
Status rust_add(int32_t a, int32_t b, int32_t *res);

/* Static NUL-terminated string; do not free it. */
const char *rust_hello(void);

#ifdef __cplusplus
}
#endif
