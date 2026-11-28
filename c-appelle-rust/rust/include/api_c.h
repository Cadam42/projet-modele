/* Interface C du module Rust (rust/src/lib.rs). Écrit à la main :
   toute modification d'une signature côté Rust doit être reportée ici. */
#pragma once
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Code de retour (enum Status côté Rust). */
typedef enum Status {
    Status_Ok = 0,
    Status_Err = -1,
} Status;

/* Additionne a et b dans *res. Renvoie Status_Err si res est NULL ou en cas de dépassement.
   res doit pointer sur un int32_t valide et modifiable (ou être NULL). */
Status rust_add(int32_t a, int32_t b, int32_t *res);

/* Chaîne statique terminée par NUL ; ne pas la libérer. */
const char *rust_hello(void);

#ifdef __cplusplus
}
#endif
